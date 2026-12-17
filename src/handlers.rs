//! The handlers, and the access control.
//!
//! The handlers are plain functions over the plugin's own seams: the
//! database, the user and the options. The tests drive them against
//! the map and the stub.

use std::sync::{Arc, RwLock};

use keepass_plugin_api::{Dialog, Field, FieldKind};
use sha2::Digest;
use uuid::Uuid;

use crate::crypto::{self, Secret};
use crate::database::{self, Database, NewEntry};
use crate::protocol::{Request, RequestType, Response, ResponseEntry, ResponseStringField};
use crate::settings::Options;
use crate::user::User;

/// The group the plugin keeps the entries it creates in.
pub const GROUP: &str = "KeePassHttp Passwords";

/// The field the access control of an entry is kept under.
///
/// It is the reference's own arrangement: the hosts an entry has been
/// allowed and denied for, and the realm it belongs to, are kept in
/// one field of the entry.
const ENTRY_CONFIG: &str = "KeePassHttp Settings";

/// The pattern an entry's title or URL must match to be listed by
/// `get-all-logins`.
const LOOKS_LIKE_A_URL: &str = r"^[A-Za-z0-9:/-]+\.[A-Za-z0-9:/-]+$";

/// The characters a generated password is drawn from.
const CHARACTERS: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!#$%&()*+,-./:;<=>?@[]^_{|}~";

/// The length of a generated password.
const PASSWORD_LENGTH: usize = 20;

/// What the handlers need.
pub struct Context {
    /// The database.
    pub database: Arc<dyn Database>,
    /// The user.
    pub user: Arc<dyn User>,
    /// The options the user chose.
    pub options: Arc<RwLock<Options>>,
}

impl Context {
    /// The options the user chose.
    pub fn options(&self) -> Options {
        self.options.read().expect("the options").clone()
    }
}

/// Answer a request.
pub fn answer(context: &Context, request: &Request) -> Response {
    let mut response = Response {
        kind: request.kind,
        version: env!("CARGO_PKG_VERSION").to_string(),
        hash: the_identity(context),
        ..Response::default()
    };

    // There is no database to serve. The reference answers 503, and
    // the clients that speak the protocol read that status as "the
    // database is not open" and tell the user so.
    if !context.database.is_open() {
        // The client asked for the database to be unlocked, or the
        // user has said the plugin should always ask: the host is
        // asked, and the answer goes on as it is — the database is not
        // open yet, and the client asks again.
        if context.options().unlock_database_request || asks_for_the_unlock(request) {
            context.database.ask_for_the_unlock();
        }
        response.status = 503;
        response.error = Some("the database is not open".into());
        return response;
    }

    let Some(kind) = request.kind else {
        response.error = Some("the request names no type".into());
        return response;
    };

    match kind {
        RequestType::TestAssociate => test_associate(context, request, &mut response),
        RequestType::Associate => associate(context, request, &mut response),
        RequestType::GetLogins => get_logins(context, request, &mut response),
        RequestType::GetLoginsCount => get_logins_count(context, request, &mut response),
        RequestType::GetAllLogins => get_all_logins(context, request, &mut response),
        RequestType::SetLogin => set_login(context, request, &mut response),
        RequestType::GeneratePassword => generate_password(context, request, &mut response),
    }
    response
}

/// Whether the request asks for the database to be unlocked.
///
/// The reference compares the member to "true" exactly. The plugin
/// reads the member the way it reads every member — exactly, then
/// ignoring the case, and whatever the client sent it as — and
/// compares it the same way.
fn asks_for_the_unlock(request: &Request) -> bool {
    request
        .trigger_unlock
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

/// The identity of the database, as the protocol carries it.
///
/// The protocol's field is a fixed-length string the client compares
/// between requests. The host's identity is a UUID, and hashing it
/// keeps the database's identity off the wire.
fn the_identity(context: &Context) -> String {
    let Some(identity) = context.database.identity() else {
        return String::new();
    };
    let digest = sha2::Sha256::digest(identity.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The key a request is made with, when the request verifies.
///
/// The request is verified against the key the plugin holds for the
/// identifier the request names: the verifier must decrypt to the
/// request's nonce.
fn the_key(context: &Context, request: &Request) -> Option<(Secret, String)> {
    let id = request.id.as_deref()?;
    let key = database::key(&*context.database, id)?;
    let nonce = request.nonce.clone()?;
    let verifier = request.verifier.as_deref()?;
    if !crypto::verifies(key.expose(), &nonce, verifier) {
        return None;
    }
    Some((key, nonce))
}

/// A field of the request, decrypted.
fn decrypted(key: &Secret, nonce: &str, value: &str) -> Option<String> {
    let iv = crypto::from_base64(nonce).ok()?;
    let bytes = crypto::from_base64(value).ok()?;
    let plain = crypto::decrypt(key.expose(), &iv, &bytes).ok()?;
    String::from_utf8(plain).ok()
}

/// A field of the answer, encrypted.
fn encrypted(key: &Secret, nonce: &str, value: &str) -> String {
    let iv = match crypto::from_base64(nonce) {
        Ok(iv) => iv,
        Err(_) => return String::new(),
    };
    match crypto::encrypt(key.expose(), &iv, value.as_bytes()) {
        Ok(bytes) => crypto::to_base64(&bytes),
        Err(_) => String::new(),
    }
}

/// The nonce the answer is encrypted under, and the verifier for it.
///
/// The answer has a nonce of its own: the client reads it from the
/// answer and decrypts the answer's fields with it. The nonce is made
/// before those fields are encrypted, so that the two agree.
///
/// The nonce is given back, because the fields the answer carries are
/// encrypted under it.
fn seal(key: &Secret, response: &mut Response) -> String {
    let nonce = crypto::new_nonce();
    response.verifier = crypto::make_verifier(key.expose(), &nonce).ok();
    response.nonce = Some(nonce.clone());
    nonce
}

/// The client asks whether the key it holds is one the plugin knows.
fn test_associate(context: &Context, request: &Request, response: &mut Response) {
    let Some((key, _)) = the_key(context, request) else {
        response.error = Some("the key is not one the plugin knows".into());
        return;
    };
    response.success = true;
    response.id = request.id.clone();
    seal(&key, response);
}

/// The client offers a key and asks to be given a name.
fn associate(context: &Context, request: &Request, response: &mut Response) {
    // The client proves that it holds the key it offers by
    // encrypting the nonce with it.
    let Some(key_text) = request.key.as_deref() else {
        response.error = Some("the request carries no key".into());
        return;
    };
    let Some(nonce) = request.nonce.as_deref() else {
        response.error = Some("the request carries no nonce".into());
        return;
    };
    let Some(verifier) = request.verifier.as_deref() else {
        response.error = Some("the request carries no verifier".into());
        return;
    };
    let Ok(bytes) = crypto::from_base64(key_text) else {
        response.error = Some("the key is not base64".into());
        return;
    };
    let key = Secret::from_bytes(bytes);
    if !crypto::verifies(key.expose(), nonce, verifier) {
        response.error = Some("the key does not verify".into());
        return;
    }

    // The user names the key.
    let Some(name) = ask_for_a_name(context) else {
        response.error = Some("the key was not named".into());
        return;
    };
    if !database::can_be_a_key_name(&name) {
        response.error = Some("the name cannot be the name of a field".into());
        return;
    }

    // A name that is taken: the user says whether it may be replaced.
    if database::key(&*context.database, &name).is_some() {
        let question = Dialog::new("KeePassHTTP")
            .with_text(&format!(
                "A key named \"{name}\" is already there. Replace it?"
            ))
            // The question carries "yes" by default: the reference
            // asks the same question with a box whose default button
            // is Yes, and the user who answers it with the button
            // that says OK replaces the key.
            .with_field(Field::new("Replace:", FieldKind::Check, "true"));
        let Some(answer) = context.user.ask(&question) else {
            response.error = Some("the key was not replaced".into());
            return;
        };
        if !answer.accepted || answer.value(0) != Some("true") {
            response.error = Some("the key was not replaced".into());
            return;
        }
    }

    if database::keep_key(&*context.database, &name, &key).is_err() {
        response.error = Some("the key could not be kept".into());
        return;
    }
    response.success = true;
    response.id = Some(name.clone());
    seal(&key, response);

    // The key is in the open database, and the file is the user's to
    // write: the client has to associate again if the database is not
    // saved, so the user is told.
    notify_of_a_key_to_save(context, &name);
}

/// Tell the user that the database has to be saved.
///
/// The key is in the open database, and the plugin cannot save it: the
/// file is written when the user saves. The reference relies on KeePass
/// asking to save when it closes; this application does not ask, so
/// the plugin says so itself.
fn notify_of_a_key_to_save(context: &Context, client: &str) {
    let _ = context.database.notify(
        "KeePassHTTP",
        &format!(
            "The key for \"{client}\" is in the open database. Save the database, or the client will have to associate again."
        ),
    );
}

/// Ask the user to name the key.
fn ask_for_a_name(context: &Context) -> Option<String> {
    let question = Dialog::new("KeePassHTTP")
        .with_text("Name the key the client offered:")
        .with_field(Field::new("Name:", FieldKind::Text, ""));
    let answer = context.user.ask(&question)?;
    if !answer.accepted {
        return None;
    }
    let name = answer.value(0)?.trim().to_string();
    if name.is_empty() {
        return None;
    }
    Some(name)
}

/// The prefix the fields of an entry are narrowed by.
///
/// The reference keeps the fields whose name begins with it, and
/// strips it from the name that is answered with.
const KPH_PREFIX: &str = "KPH: ";

/// The fields of an entry that the answer carries.
///
/// The fields are the ones the user added, and not the ones the
/// answer already carries under the names the protocol gives them:
/// the title, the user name and the password are in the answer
/// already, and the reference sends the password a second time under
/// the name "Password" when its narrowing rule is off.
///
/// The names are narrowed by the rule the reference has, and the
/// prefix is stripped from the name that is answered with. The
/// fields are ordered by their names, and both the name and the value
/// are encrypted under the nonce the answer names.
fn the_string_fields(
    context: &Context,
    uuid: &Uuid,
    options: &Options,
    key: &Secret,
    nonce: &str,
) -> Option<Vec<ResponseStringField>> {
    if !options.return_string_fields || !context.database.can_read_the_fields() {
        return None;
    }

    let mut fields: Vec<(String, String)> = Vec::new();
    for name in context.database.field_names(uuid) {
        // The fields the answer already carries are not carried
        // again.
        if database::STANDARD_FIELDS.contains(&name.as_str()) {
            continue;
        }
        // The rule the reference has: the fields whose name begins
        // with the prefix, and the prefix is stripped from the name
        // that is answered with.
        let answered_as = if options.return_string_fields_with_kph_only {
            let Some(rest) = name.strip_prefix(KPH_PREFIX) else {
                continue;
            };
            rest.to_string()
        } else {
            name.clone()
        };
        let value = context
            .database
            .field(uuid, &name)
            .map(|field| field.value)
            .unwrap_or_default();
        fields.push((answered_as, value));
    }

    if fields.is_empty() {
        return None;
    }
    fields.sort_by(|one, two| one.0.cmp(&two.0));
    Some(
        fields
            .into_iter()
            .map(|(name, value)| ResponseStringField {
                key: encrypted(key, nonce, &name),
                value: encrypted(key, nonce, &value),
            })
            .collect(),
    )
}

/// The client asks for the entries a URL matches.
fn get_logins(context: &Context, request: &Request, response: &mut Response) {
    let Some((key, request_nonce)) = the_key(context, request) else {
        response.error = Some("the request does not verify".into());
        return;
    };
    let Some(url) = request
        .url
        .as_deref()
        .and_then(|url| decrypted(&key, &request_nonce, url))
    else {
        response.error = Some("the request carries no URL".into());
        return;
    };

    let submit_url = the_submit_url(request, &key, &request_nonce);
    let options = context.options();
    let entries = the_entries(
        context,
        request,
        &key,
        &request_nonce,
        &url,
        submit_url.as_deref(),
    );
    if !entries.is_empty() {
        // The user is told that a credential has left the database.
        notify_of_handover(context, request, &database::host_of(&url), &entries);
    }

    // The nonce the answer is encrypted under is made before the
    // entries are encrypted: the client decrypts them with the nonce
    // the answer names.
    let nonce = seal(&key, response);

    let mut carried = Vec::with_capacity(entries.len());
    for uuid in &entries {
        let title = the_field(context, uuid, "Title");
        let login = the_field(context, uuid, "UserName");
        let password = the_field(context, uuid, "Password");
        carried.push(ResponseEntry {
            name: encrypted(&key, &nonce, &title),
            login: encrypted(&key, &nonce, &login),
            password: Some(encrypted(&key, &nonce, &password)),
            uuid: encrypted(&key, &nonce, &uuid.to_string()),
            string_fields: the_string_fields(context, uuid, &options, &key, &nonce),
        });
    }

    response.entries = Some(carried);
    response.count = Some(entries.len());
    response.success = true;
    response.id = request.id.clone();
}

/// The client asks how many entries a URL matches.
fn get_logins_count(context: &Context, request: &Request, response: &mut Response) {
    let Some((key, nonce)) = the_key(context, request) else {
        response.error = Some("the request does not verify".into());
        return;
    };
    let Some(url) = request
        .url
        .as_deref()
        .and_then(|url| decrypted(&key, &nonce, url))
    else {
        response.error = Some("the request carries no URL".into());
        return;
    };

    // The count is the number of the entries the request would be
    // given. The request hands nothing over, so the user is not asked
    // about them.
    let submit_url = the_submit_url(request, &key, &nonce);
    response.count = Some(the_count(
        context,
        request,
        &key,
        &nonce,
        &url,
        submit_url.as_deref(),
    ));
    response.success = true;
    response.id = request.id.clone();
    seal(&key, response);
}

/// The client asks for every entry that looks like a URL.
fn get_all_logins(context: &Context, request: &Request, response: &mut Response) {
    let Some((key, _)) = the_key(context, request) else {
        response.error = Some("the request does not verify".into());
        return;
    };

    let found = context.database.search(LOOKS_LIKE_A_URL, true);

    // The nonce the answer is encrypted under is made before the
    // entries are encrypted: the client decrypts them with the nonce
    // the answer names.
    let nonce = seal(&key, response);

    let mut carried = Vec::with_capacity(found.len());
    for uuid in &found {
        let title = the_field(context, uuid, "Title");
        let login = the_field(context, uuid, "UserName");
        carried.push(ResponseEntry {
            name: encrypted(&key, &nonce, &title),
            login: encrypted(&key, &nonce, &login),
            // The answer carries no password.
            password: None,
            uuid: encrypted(&key, &nonce, &uuid.to_string()),
            // The request asks for every entry, and the answer carries
            // no fields: the reference answers it with none.
            string_fields: None,
        });
    }

    response.entries = Some(carried);
    response.success = true;
    response.id = request.id.clone();
}

/// The client asks for a password to be written.
fn set_login(context: &Context, request: &Request, response: &mut Response) {
    let Some((key, nonce)) = the_key(context, request) else {
        response.error = Some("the request does not verify".into());
        return;
    };
    let Some(url) = request
        .url
        .as_deref()
        .and_then(|url| decrypted(&key, &nonce, url))
    else {
        response.error = Some("the request carries no URL".into());
        return;
    };
    let Some(login) = request
        .login
        .as_deref()
        .and_then(|login| decrypted(&key, &nonce, login))
    else {
        response.error = Some("the request carries no user name".into());
        return;
    };
    let Some(password) = request
        .password
        .as_deref()
        .and_then(|password| decrypted(&key, &nonce, password))
    else {
        response.error = Some("the request carries no password".into());
        return;
    };
    let realm = request
        .realm
        .as_deref()
        .and_then(|realm| decrypted(&key, &nonce, realm));

    let entry = request
        .uuid
        .as_deref()
        .and_then(|uuid| decrypted(&key, &nonce, uuid))
        .and_then(|uuid| Uuid::parse_str(&uuid).ok());

    match entry {
        Some(uuid) => update_an_entry(context, &url, &uuid, &login, &password, response),
        None => {
            // The host the form is submitted to, which the new entry
            // carries among the hosts it has allowed.
            let submit_host = the_submit_url(request, &key, &nonce)
                .as_deref()
                .map(database::host_of);
            create_an_entry(
                context,
                &url,
                &login,
                &password,
                realm,
                submit_host,
                response,
            )
        }
    }

    // The answer carries a verifier, so that the client can tell that
    // it came from the plugin that holds its key.
    if response.success {
        seal(&key, response);
    }
}

/// Write the user name and the password onto the entry.
fn update_an_entry(
    context: &Context,
    url: &str,
    uuid: &Uuid,
    login: &str,
    password: &str,
    response: &mut Response,
) {
    let current_login = the_field(context, uuid, "UserName");
    let current_password = the_field(context, uuid, "Password");
    if current_login == login && current_password == password {
        // The entry carries what the request carries: there is
        // nothing to write, and nothing to ask.
        response.success = true;
        return;
    }

    if !context.options().always_allow_updates {
        let host = database::host_of(url);
        let question = Dialog::new("KeePassHTTP")
            .with_text(&format!(
                "Do you want to update the information in {host} - {login}?"
            ))
            // The question carries "yes" by default: the reference
            // asks the same question with a box whose default button
            // is Yes, and the user who answers it with the button
            // that says OK writes the password.
            .with_field(Field::new("Update:", FieldKind::Check, "true"));
        let Some(answer) = context.user.ask(&question) else {
            response.error = Some("the password was not replaced".into());
            return;
        };
        if !answer.accepted || answer.value(0) != Some("true") {
            response.error = Some("the password was not replaced".into());
            return;
        }
    }

    if context.database.set_field(uuid, "UserName", login).is_err()
        || context
            .database
            .set_field(uuid, "Password", password)
            .is_err()
    {
        response.error = Some("the password could not be written".into());
        return;
    }
    response.success = true;
}

/// Create an entry for the client.
fn create_an_entry(
    context: &Context,
    url: &str,
    login: &str,
    password: &str,
    realm: Option<String>,
    submit_host: Option<String>,
    response: &mut Response,
) {
    let host = database::host_of(url);
    // The group of the plugin's own.
    let _ = context.database.create_group(GROUP);
    let created = context.database.create_entry(
        GROUP,
        NewEntry {
            title: host.clone(),
            user_name: login.to_string(),
            password: password.to_string(),
            url: url.to_string(),
            notes: String::new(),
        },
    );
    let Ok(uuid) = created else {
        response.error = Some("the entry could not be created".into());
        return;
    };

    // The realm the request carried, so that the entry is only given
    // to a request with the same realm, and the host the form is
    // submitted to, so that the entry is given to it without asking.
    let mut config = the_config(context, uuid);
    let mut changed = false;
    if let Some(realm) = realm {
        config.realm = Some(realm);
        changed = true;
    }
    if let Some(submit_host) = submit_host {
        if submit_host != host && !config.allow.iter().any(|allowed| allowed == &submit_host) {
            config.allow.push(submit_host);
            changed = true;
        }
    }
    if changed {
        // The list is the user's own record of their decisions, and
        // the reference writes it in the clear
        // (`KeePassHttp/Handlers.cs:690`), so that the user can read
        // it.
        let _ = crate::database::write_field(
            context.database.as_ref(),
            &uuid,
            ENTRY_CONFIG,
            &the_config_text(&config),
            false,
        );
    }

    response.success = true;
}

/// The client asks for a password to be generated.
fn generate_password(context: &Context, request: &Request, response: &mut Response) {
    let Some((key, _)) = the_key(context, request) else {
        response.error = Some("the request does not verify".into());
        return;
    };

    let (password, bits) = generate();
    let name = RequestType::GeneratePassword.name();

    // The nonce the answer is encrypted under is made before the
    // entry is encrypted: the client decrypts it with the nonce the
    // answer names.
    let nonce = seal(&key, response);

    let entry = ResponseEntry {
        name: encrypted(&key, &nonce, name),
        login: encrypted(&key, &nonce, &bits.to_string()),
        password: Some(encrypted(&key, &nonce, password.expose_text())),
        uuid: encrypted(&key, &nonce, name),
        // The answer carries no fields.
        string_fields: None,
    };

    response.entries = Some(vec![entry]);
    response.success = true;
    response.id = request.id.clone();
}

/// A password of the plugin's own, and the number of bits it is worth.
fn generate() -> (Secret, usize) {
    let mut bytes = [0u8; PASSWORD_LENGTH];
    rand::Rng::fill_bytes(&mut rand::rng(), &mut bytes);

    let mut text = zeroize::Zeroizing::new(String::with_capacity(PASSWORD_LENGTH));
    for byte in bytes {
        // A byte that would make a character more likely is thrown
        // away, so that every character is equally likely.
        let limit = (u8::MAX as usize + 1) - (u8::MAX as usize + 1) % CHARACTERS.len();
        let mut byte = byte as usize;
        while byte >= limit {
            let mut drawn = [0u8; 1];
            rand::Rng::fill_bytes(&mut rand::rng(), &mut drawn);
            byte = drawn[0] as usize;
        }
        text.push(CHARACTERS[byte % CHARACTERS.len()] as char);
    }

    let bits = (PASSWORD_LENGTH as f64 * (CHARACTERS.len() as f64).log2()).round() as usize;
    (Secret::from_text(&text), bits)
}

/// A field of an entry.
fn the_field(context: &Context, uuid: &Uuid, name: &str) -> String {
    context
        .database
        .field(uuid, name)
        .map(|field| field.value)
        .unwrap_or_default()
}

/// What the plugin decides about an entry before the user is asked.
///
/// The decision is taken for every entry first, and the entries that
/// the user is to decide about are asked about together, in one
/// question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// The entry may be handed over, and the user need not be asked.
    Allowed,
    /// The entry may not be handed over, and the user need not be
    /// asked.
    Refused,
    /// The user is to decide about the entry.
    Undecided,
}

/// An entry a request's URL matched.
#[derive(Debug)]
struct Found {
    /// The entry's identifier.
    uuid: Uuid,
    /// The entry's title.
    title: String,
    /// The distance between the URL of the request and the URL of the
    /// entry.
    ///
    /// The entries that match the URL best come first.
    distance: usize,
    /// The value the entries are ordered by.
    sort_key: String,
}

/// The entries a request's URL matched, and what is to be done with
/// them.
struct Matched {
    /// The host the request was about.
    host: String,
    /// The host the request's form is submitted to, when the request
    /// carries a second URL.
    submit_host: Option<String>,
    /// The entries that may be handed over, and that the user need
    /// not be asked about.
    allowed: Vec<Found>,
    /// The entries the user is to decide about.
    undecided: Vec<Found>,
}

/// The entries a request's URL matches, and that the plugin may hand
/// over.
///
/// The candidates come from a search; the rule decides which of them
/// match, and the access control decides which of them may be handed
/// over.
fn the_entries(
    context: &Context,
    request: &Request,
    key: &Secret,
    nonce: &str,
    url: &str,
    submit_url: Option<&str>,
) -> Vec<Uuid> {
    let Matched {
        host,
        submit_host,
        mut allowed,
        mut undecided,
    } = the_matched(context, request, key, nonce, url, submit_url);
    let options = context.options();

    // The question names the host the credentials are wanted for,
    // which is the host the form is submitted to where the request
    // carries one.
    let asked_for = submit_host.as_deref().unwrap_or(host.as_str());

    // The hosts the request names: the one it asked for, and the one
    // the form is submitted to. Both are remembered when the user
    // says to remember the decision.
    let mut hosts = vec![host.as_str()];
    if let Some(submit_host) = submit_host.as_deref() {
        hosts.push(submit_host);
    }

    // The entries that need a decision are decided by one question,
    // and the answer is the answer for all of them.
    let decision = if undecided.is_empty() {
        None
    } else {
        ask_for_access(context, request, asked_for, &undecided)
    };
    for entry in undecided.drain(..) {
        // The user did not answer: the entry is not handed over, and
        // nothing is remembered.
        let Some(decision) = decision else {
            continue;
        };
        if decision.remember {
            remember(context, &entry.uuid, &hosts, decision.allowed);
        }
        if decision.allowed {
            allowed.push(entry);
        }
    }

    // The entries that match the URL best come first, and the ones
    // that match it equally well are ordered by the user name or by
    // the title, as the user chose.
    allowed.sort_by(|one, two| {
        one.distance
            .cmp(&two.distance)
            .then_with(|| one.sort_key.cmp(&two.sort_key))
    });
    if options.best_matches_only {
        allowed = the_best_only(allowed);
    }
    allowed.into_iter().map(|entry| entry.uuid).collect()
}

/// The number of the entries a request would be given.
///
/// The request hands nothing over, so the user is not asked about the
/// entries: the count is what the request would be given if the user
/// allowed them all.
fn the_count(
    context: &Context,
    request: &Request,
    key: &Secret,
    nonce: &str,
    url: &str,
    submit_url: Option<&str>,
) -> usize {
    let Matched {
        mut allowed,
        undecided,
        ..
    } = the_matched(context, request, key, nonce, url, submit_url);
    allowed.extend(undecided);
    if context.options().best_matches_only {
        allowed = the_best_only(allowed);
    }
    allowed.len()
}

/// The entries a request's URL matches, and what is to be done with
/// them.
///
/// The entries that need a decision are set aside: the question is
/// asked about all of them at once, once the entries that need no
/// question are known.
fn the_matched(
    context: &Context,
    request: &Request,
    key: &Secret,
    nonce: &str,
    url: &str,
    submit_url: Option<&str>,
) -> Matched {
    let host = database::host_of(url);
    let submit_host = submit_url.map(database::host_of);
    let candidates = database::candidates(&*context.database, &host);
    let options = context.options();

    // The realm is the same for every entry, and it is read once.
    let realm = request
        .realm
        .as_deref()
        .and_then(|realm| decrypted(key, nonce, realm));
    // The entries are matched against the URL the form is submitted
    // to, where the request carries one: that is the URL the
    // credentials are wanted for.
    let lower = submit_url.unwrap_or(url).to_lowercase();

    let mut allowed = Vec::new();
    let mut undecided = Vec::new();
    for uuid in candidates {
        let title = the_field(context, &uuid, "Title");
        let entry_url = the_field(context, &uuid, "URL");
        if !database::entry_matches_host(&host, &title, &entry_url) {
            continue;
        }
        if options.match_schemes && !the_scheme_matches(url, &title, &entry_url) {
            continue;
        }
        // An entry that has expired is hidden before the verdict is
        // taken: it is never part of the question, and its access
        // control is never consulted.
        if options.hide_expired && context.database.has_expired(&uuid) {
            continue;
        }
        // The verdict is taken before the entry is built: the title is
        // one of the things the verdict looks at, and the entry takes
        // it.
        let verdict = the_verdict(
            context,
            &uuid,
            &title,
            &host,
            submit_host.as_deref(),
            realm.as_deref(),
        );
        let entry = Found {
            uuid,
            distance: distance(&lower, &entry_url.to_lowercase()),
            // The value the entries are ordered by, read once: the
            // comparator used to read it again on every comparison.
            sort_key: if options.sort_by_user_name {
                the_field(context, &uuid, "UserName")
            } else {
                title.clone()
            },
            title,
        };
        match verdict {
            Verdict::Allowed => allowed.push(entry),
            Verdict::Refused => {}
            Verdict::Undecided => undecided.push(entry),
        }
    }
    Matched {
        host,
        submit_host,
        allowed,
        undecided,
    }
}

/// The entries that match the URL best.
///
/// The entries that match it equally well are kept: the rule keeps
/// the best matches, not the only match.
fn the_best_only(mut found: Vec<Found>) -> Vec<Found> {
    let best = found.iter().map(|entry| entry.distance).min();
    found.retain(|entry| Some(entry.distance) == best);
    found
}

/// Whether the entry's scheme is the scheme of the URL the request
/// was about.
fn the_scheme_matches(url: &str, title: &str, entry_url: &str) -> bool {
    let Some(request_scheme) = the_scheme_of(url) else {
        return true;
    };
    the_scheme_of(entry_url).as_deref() == Some(request_scheme.as_str())
        || the_scheme_of(title).as_deref() == Some(request_scheme.as_str())
}

/// The scheme of a URL.
fn the_scheme_of(url: &str) -> Option<String> {
    url.split_once("://")
        .map(|(scheme, _)| scheme.to_ascii_lowercase())
}

/// The access control an entry carries.
///
/// The fields are named the way the reference names them, so that the
/// access control of an entry is the same whichever plugin wrote it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct EntryConfig {
    /// The hosts the entry has been allowed for.
    pub allow: Vec<String>,
    /// The hosts the entry has been denied for.
    pub deny: Vec<String>,
    /// The realm the entry belongs to.
    pub realm: Option<String>,
}

/// The access control of an entry.
fn the_config(context: &Context, uuid: Uuid) -> EntryConfig {
    context
        .database
        .field(&uuid, ENTRY_CONFIG)
        .and_then(|field| serde_json::from_str(&field.value).ok())
        .unwrap_or_default()
}

/// The access control of an entry, as it is written.
fn the_config_text(config: &EntryConfig) -> String {
    serde_json::to_string(config).unwrap_or_default()
}

/// The request's second URL: the URL the form is submitted to.
///
/// The reference calls it the submit URL. A second URL that does not
/// decrypt is one that is not there: the request is answered as it
/// would have been without one.
fn the_submit_url(request: &Request, key: &Secret, nonce: &str) -> Option<String> {
    request
        .submit_url
        .as_deref()
        .and_then(|url| decrypted(key, nonce, url))
}

/// What the plugin decides about an entry before the user is asked.
///
/// The realm narrows what a request may be given, and the hosts the
/// entry has allowed and denied decide whether the user is asked.
///
/// The host of the request's second URL is held against the entry as
/// well: a host that is denied is never given, and every host the
/// request names has to be settled before the entry is given without
/// asking.
fn the_verdict(
    context: &Context,
    uuid: &Uuid,
    title: &str,
    host: &str,
    submit_host: Option<&str>,
    realm: Option<&str>,
) -> Verdict {
    let config = the_config(context, *uuid);

    // An entry that carries a realm is only given to a request that
    // carries the same one.
    if let Some(entry_realm) = &config.realm {
        if realm != Some(entry_realm.as_str()) {
            return Verdict::Refused;
        }
    }

    // A host that is denied is never given.
    if config.deny.iter().any(|denied| denied == host) {
        return Verdict::Refused;
    }
    if let Some(submit_host) = submit_host {
        if config.deny.iter().any(|denied| denied == submit_host) {
            return Verdict::Refused;
        }
    }

    // Every host the request names has to be settled: the host it
    // asked for, and the host the form is submitted to where the
    // request carries one.
    let mut settled = is_settled(&config, title, host);
    if let Some(submit_host) = submit_host {
        settled = settled && is_settled(&config, title, submit_host);
    }
    if settled {
        return Verdict::Allowed;
    }

    // Otherwise the user is asked.
    if context.options().always_allow_access {
        return Verdict::Allowed;
    }

    Verdict::Undecided
}

/// Whether a host is settled for an entry.
///
/// A host is settled when the entry's allowed list carries it, or when
/// the entry's own title is that host.
///
/// The title settles the host the entry is for, and the entries the
/// plugin creates are titled with it. Without that, an entry the
/// plugin created would be put to the user again on every request:
/// its allowed list holds the host the form was submitted to, and not
/// the host the entry is for.
fn is_settled(config: &EntryConfig, title: &str, host: &str) -> bool {
    config.allow.iter().any(|allowed| allowed == host) || title == host
}

/// The user's decision about a credential.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Decision {
    /// Whether the credential may be handed over.
    allowed: bool,
    /// Whether the decision is to be remembered.
    remember: bool,
}

/// Ask the user whether the credential may be handed over.
///
/// The question names the client and lists the entries the decision
/// is about. It is one question for all of them: the reference's form
/// has one Allow button and one Deny button for the whole list, and
/// the plugin's choice is the answer for every entry it names.
fn ask_for_access(
    context: &Context,
    request: &Request,
    host: &str,
    entries: &[Found],
) -> Option<Decision> {
    let client = request.id.clone().unwrap_or_default();
    let names: Vec<&str> = entries.iter().map(|entry| entry.title.as_str()).collect();
    let question = Dialog::new("KeePassHTTP")
        .with_text(&format!(
            "The client \"{client}\" is asking for the credentials of {host}:\n    {}",
            names.join("\n    ")
        ))
        .with_field(
            Field::new("Allow or deny:", FieldKind::Choice, "Allow")
                .with_options(&["Allow", "Deny"]),
        )
        .with_field(Field::new("Remember:", FieldKind::Check, "false"));

    let answer = context.user.ask(&question)?;
    if !answer.accepted {
        return None;
    }
    Some(Decision {
        allowed: answer.value(0) == Some("Allow"),
        remember: answer.value(1) == Some("true"),
    })
}

/// Remember the decision on the entry.
///
/// A request names the host it asked for, and the host the form is
/// submitted to where it carries one. Both of them are remembered:
/// the entry is given without asking only when every host the request
/// names is settled, and a host that has been remembered in one role
/// settles it in that role only.
///
/// A host is taken out of the list it is not in, so that the two lists
/// are never both carrying it and the order of the checks cannot
/// matter.
fn remember(context: &Context, uuid: &Uuid, hosts: &[&str], allowed: bool) {
    let mut config = the_config(context, *uuid);
    for host in hosts {
        if allowed {
            if !config.allow.iter().any(|known| known == host) {
                config.allow.push(host.to_string());
            }
            config.deny.retain(|denied| denied != host);
        } else {
            if !config.deny.iter().any(|known| known == host) {
                config.deny.push(host.to_string());
            }
            config.allow.retain(|allowed| allowed != host);
        }
    }
    let _ = crate::database::write_field(
        context.database.as_ref(),
        uuid,
        ENTRY_CONFIG,
        &the_config_text(&config),
        false,
    );
}

/// Tell the user that a credential has been handed over.
fn notify_of_handover(context: &Context, request: &Request, host: &str, entries: &[Uuid]) {
    if !context.options().notify_on_handover {
        return;
    }
    let client = request.id.clone().unwrap_or_default();
    let names: Vec<String> = entries
        .iter()
        .map(|uuid| the_field(context, uuid, "Title"))
        .collect();
    let _ = context.database.notify(
        "KeePassHTTP",
        &format!(
            "{client}: {host} is receiving credentials for:\n    {}",
            names.join("\n    ")
        ),
    );
}

/// The distance between two texts.
///
/// The reference measures the distance between the URL the request was
/// about and the URL of the entry, and the entries that are closest to
/// the request are the ones that match it best.
fn distance(one: &str, other: &str) -> usize {
    let one: Vec<char> = one.chars().collect();
    let other: Vec<char> = other.chars().collect();
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (index, left) in one.iter().enumerate() {
        let mut previous = row[0];
        row[0] = index + 1;
        for (place, right) in other.iter().enumerate() {
            let current = row[place + 1];
            let cost = usize::from(left != right);
            row[place + 1] = (previous + cost).min(row[place] + 1).min(current + 1);
            previous = current;
        }
    }
    row[other.len()]
}
