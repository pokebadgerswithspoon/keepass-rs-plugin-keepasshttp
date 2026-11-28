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
use crate::protocol::{Request, RequestType, Response, ResponseEntry};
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
    response.id = Some(name);
    seal(&key, response);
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

    let entries = the_entries(context, request, &key, &request_nonce, &url);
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

    // The count is the number of entries the client would be given,
    // so that the count and the list agree.
    let entries = the_entries(context, request, &key, &nonce, &url);
    response.count = Some(entries.len());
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
        None => create_an_entry(context, &url, &login, &password, realm, response),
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
    response: &mut Response,
) {
    let host = database::host_of(url);
    // The group of the plugin's own.
    let _ = context.database.create_group(GROUP);
    let created = context.database.create_entry(
        GROUP,
        NewEntry {
            title: host,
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
    // to a request with the same realm.
    if let Some(realm) = realm {
        let mut config = the_config(context, uuid);
        config.realm = Some(realm);
        let _ = context
            .database
            .set_field(&uuid, ENTRY_CONFIG, &the_config_text(&config));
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
) -> Vec<Uuid> {
    let host = database::host_of(url);
    let candidates = database::candidates(&*context.database, &host);
    let options = context.options();

    let mut found: Vec<(usize, Uuid)> = Vec::new();
    for uuid in candidates {
        let title = the_field(context, &uuid, "Title");
        let entry_url = the_field(context, &uuid, "URL");
        if !database::entry_matches_host(&host, &title, &entry_url) {
            continue;
        }
        if options.match_schemes && !the_scheme_matches(url, &title, &entry_url) {
            continue;
        }
        let realm = request
            .realm
            .as_deref()
            .and_then(|realm| decrypted(key, nonce, realm));
        if !may_be_handed_over(context, request, &uuid, &host, realm.as_deref()) {
            continue;
        }
        let distance = distance(&url.to_lowercase(), &entry_url.to_lowercase());
        found.push((distance, uuid));
    }

    // The entries that match the URL best come first, and the ones
    // that match it equally well are ordered by the user name or by
    // the title, as the user chose.
    found.sort_by(|one, two| {
        one.0.cmp(&two.0).then_with(|| {
            let one = the_field(
                context,
                &one.1,
                if options.sort_by_user_name {
                    "UserName"
                } else {
                    "Title"
                },
            );
            let two = the_field(
                context,
                &two.1,
                if options.sort_by_user_name {
                    "UserName"
                } else {
                    "Title"
                },
            );
            one.cmp(&two)
        })
    });

    if options.best_matches_only {
        let best = found.first().map(|(distance, _)| *distance);
        found.retain(|(distance, _)| Some(*distance) == best);
    }
    found.into_iter().map(|(_, uuid)| uuid).collect()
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

/// Whether the entry may be handed to the request.
///
/// The realm narrows what a request may be given, and the hosts the
/// entry has allowed and denied decide whether the user is asked.
fn may_be_handed_over(
    context: &Context,
    request: &Request,
    uuid: &Uuid,
    host: &str,
    realm: Option<&str>,
) -> bool {
    let config = the_config(context, *uuid);

    // An entry that carries a realm is only given to a request that
    // carries the same one.
    if let Some(entry_realm) = &config.realm {
        if realm != Some(entry_realm.as_str()) {
            return false;
        }
    }

    // A host that is denied is never given.
    if config.deny.iter().any(|denied| denied == host) {
        return false;
    }

    // A host that is allowed is given without asking.
    if config.allow.iter().any(|allowed| allowed == host) {
        return true;
    }

    // Otherwise the user is asked.
    if context.options().always_allow_access {
        return true;
    }

    let entries: Vec<(String, String)> = vec![(
        the_field(context, uuid, "Title"),
        the_field(context, uuid, "UserName"),
    )];
    let Some(decision) = ask_for_access(context, request, host, &entries) else {
        return false;
    };
    if decision.remember {
        remember(context, uuid, host, decision.allowed);
    }
    decision.allowed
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
/// The question names the client and the entries the plugin found.
fn ask_for_access(
    context: &Context,
    request: &Request,
    host: &str,
    entries: &[(String, String)],
) -> Option<Decision> {
    let client = request.id.clone().unwrap_or_default();
    let names: Vec<&str> = entries.iter().map(|(title, _)| title.as_str()).collect();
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
fn remember(context: &Context, uuid: &Uuid, host: &str, allowed: bool) {
    let mut config = the_config(context, *uuid);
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
    let _ = context
        .database
        .set_field(uuid, ENTRY_CONFIG, &the_config_text(&config));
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
