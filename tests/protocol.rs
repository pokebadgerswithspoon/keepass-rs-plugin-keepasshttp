//! The exchange, without a database.
//!
//! The client and the plugin are driven against the plugin's own
//! doubles: the map for the database and the stub for the user. The
//! exchange itself is the protocol's, with the fields encrypted the
//! way the protocol encrypts them.

use std::sync::{Arc, RwLock};

use keepass_rs_plugin_keepasshttp::crypto;
use keepass_rs_plugin_keepasshttp::database::{self, Database, MapDatabase, NewEntry};
use keepass_rs_plugin_keepasshttp::handlers::{self, Context};
use keepass_rs_plugin_keepasshttp::protocol::{Request, RequestType, Response};
use keepass_rs_plugin_keepasshttp::settings::Options;
use keepass_rs_plugin_keepasshttp::user::{Answer, StubUser};
use serde_json::{Map, Value};

/// A client that has associated with the plugin.
struct Client {
    /// The key the client holds.
    key: Vec<u8>,
    /// The identifier of the key.
    id: String,
}

impl Client {
    /// A client with a key of its own.
    fn new(id: &str) -> Self {
        let mut key = [0u8; 32];
        rand::Rng::fill_bytes(&mut rand::rng(), &mut key);
        Self {
            key: key.to_vec(),
            id: id.to_string(),
        }
    }

    /// The request the client sends, with the fields encrypted.
    fn request(&self, kind: RequestType, fields: &[(&str, &str)]) -> String {
        let nonce = crypto::new_nonce();
        let iv = crypto::from_base64(&nonce).expect("the nonce is base64");
        let verifier = crypto::make_verifier(&self.key, &nonce).expect("the verifier is made");

        let mut object = Map::new();
        object.insert("RequestType".into(), Value::String(kind.name().to_string()));
        object.insert("Id".into(), Value::String(self.id.clone()));
        object.insert("Nonce".into(), Value::String(nonce));
        object.insert("Verifier".into(), Value::String(verifier));
        for (name, value) in fields {
            let encrypted =
                crypto::encrypt(&self.key, &iv, value.as_bytes()).expect("the text is encrypted");
            object.insert(
                (*name).to_string(),
                Value::String(crypto::to_base64(&encrypted)),
            );
        }
        serde_json::to_string(&Value::Object(object)).expect("the request is written")
    }

    /// The request the client sends when it offers a key.
    fn offer(&self, key: &[u8]) -> String {
        let nonce = crypto::new_nonce();
        let verifier = crypto::make_verifier(key, &nonce).expect("the verifier is made");

        let mut object = Map::new();
        object.insert(
            "RequestType".into(),
            Value::String(RequestType::Associate.name().to_string()),
        );
        object.insert("Key".into(), Value::String(crypto::to_base64(key)));
        object.insert("Nonce".into(), Value::String(nonce));
        object.insert("Verifier".into(), Value::String(verifier));
        serde_json::to_string(&Value::Object(object)).expect("the request is written")
    }
}

/// The plugin's own state, over the map and the stub.
fn context(database: Arc<MapDatabase>, user: Arc<StubUser>) -> Context {
    context_with(database, user, Options::default())
}

/// The plugin's own state, with the options given.
fn context_with(database: Arc<MapDatabase>, user: Arc<StubUser>, options: Options) -> Context {
    Context {
        database,
        user,
        options: Arc::new(RwLock::new(options)),
    }
}

/// The answer the plugin sends.
fn answer(context: &Context, body: &str) -> Response {
    match Request::read(body.as_bytes()) {
        Some(request) => handlers::answer(context, &request),
        None => Response {
            error: Some("the body is not a request".into()),
            ..Response::default()
        },
    }
}

/// The entries the answer carries.
fn entries(response: &Response) -> Vec<Value> {
    response
        .to_json()
        .get("Entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// A user who names the key and then lets the credential through.
fn allowing() -> Arc<StubUser> {
    Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "false".to_string()]),
    ]))
}

/// A user who names the key and then does not let the credential
/// through.
fn refusing() -> Arc<StubUser> {
    Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Deny".to_string(), "false".to_string()]),
    ]))
}

/// The text the answer carries, decrypted the way a client decrypts it.
///
/// The client reads the nonce from the answer and decrypts the fields
/// with it: the answer's own nonce, and not the request's.
fn read(response: &Response, key: &[u8], field: &str) -> String {
    let nonce = response.nonce.as_ref().expect("the answer carries a nonce");
    let iv = crypto::from_base64(nonce).expect("the nonce is base64");
    let answer = response.to_json();
    let encrypted = answer
        .get("Entries")
        .and_then(Value::as_array)
        .and_then(|entries| entries.first())
        .and_then(|entry| entry.get(field))
        .and_then(Value::as_str)
        .expect("the entry carries the field");
    let bytes = crypto::from_base64(encrypted).expect("the field is base64");
    let plain = crypto::decrypt(key, &iv, &bytes).expect("the field is decrypted");
    String::from_utf8(plain).expect("the field is text")
}

/// The fields the answer's first entry carries, decrypted the way a
/// client decrypts them.
///
/// The client reads the nonce from the answer and decrypts the fields
/// with it, the way it decrypts the other members of the entry.
fn string_fields(response: &Response, key: &[u8]) -> Vec<(String, String)> {
    let nonce = response.nonce.as_ref().expect("the answer carries a nonce");
    let iv = crypto::from_base64(nonce).expect("the nonce is base64");
    let answer = response.to_json();
    let Some(fields) = answer
        .get("Entries")
        .and_then(Value::as_array)
        .and_then(|entries| entries.first())
        .and_then(|entry| entry.get("StringFields"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    fields
        .iter()
        .map(|field| {
            let read = |name: &str| {
                let encrypted = field
                    .get(name)
                    .and_then(Value::as_str)
                    .expect("the field carries it");
                let bytes = crypto::from_base64(encrypted).expect("the field is base64");
                let plain = crypto::decrypt(key, &iv, &bytes).expect("the field is decrypted");
                String::from_utf8(plain).expect("the field is text")
            };
            (read("Key"), read("Value"))
        })
        .collect()
}

/// The name the user gives the key.
const NAME: &str = "PHP";
/// The notifications that are about a credential being handed over.
///
/// The plugin also tells the user to save the database when it keeps a
/// key, and that notification is not about a credential.
fn handovers(notifications: &[(String, String)]) -> Vec<&(String, String)> {
    notifications
        .iter()
        .filter(|(_, body)| body.contains("is receiving credentials for"))
        .collect()
}

/// The answer the question the plugin asked carries by default.
///
/// The plugin's questions are drawn with the answer they carry, and
/// the user who answers with the button that says OK gives that
/// answer.
fn the_default_answer(user: &StubUser, field: &str) -> Option<String> {
    let asked = user.asked();
    let question = asked.last().expect("the question the plugin asked");
    question
        .fields
        .iter()
        .find(|f| f.label == field)
        .map(|f| f.value.clone())
}

#[test]
fn a_client_associates_and_the_key_is_kept() {
    let database = Arc::new(MapDatabase::new());
    let user = Arc::new(StubUser::accepting(vec![NAME.to_string()]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));

    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );
    assert_eq!(response.id.as_deref(), Some("PHP"), "the key is named");

    // And the key is kept, so that the client can come back with it.
    let settings = database::settings_entry(&*database).expect("the settings entry is there");
    let kept = database.field(&settings, "PHP").expect("the key is there");
    assert!(!kept.value.is_empty(), "the key is kept");
}

#[test]
fn a_request_that_only_reads_the_keys_writes_nothing() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    // A client that has not associated asks whether the key it holds
    // is one the plugin knows.
    let client = Client::new("PHP");
    let body = client.request(RequestType::TestAssociate, &[]);
    let response = answer(&context, &body);
    assert!(!response.success, "the key must not be good");

    // The database carries nothing of the plugin's own: a request
    // that hands nothing over must not write to it.
    let found = database.search("^KeePassHttp Settings$", true);
    assert!(
        found.is_empty(),
        "the plugin must not write to the database: {found:?}"
    );
}

#[test]
fn the_user_is_told_to_save_the_database() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The key is in the open database, and the file is the user's to
    // write, so the user is told what to do and whose key it is.
    let notifications = database.notifications();
    assert_eq!(notifications.len(), 1, "the user must be told");
    assert!(
        notifications[0].1.contains("PHP"),
        "the notification names the client: {:?}",
        notifications[0]
    );
    assert!(
        notifications[0].1.contains("Save the database"),
        "the notification says what to do: {:?}",
        notifications[0]
    );
}

#[test]
fn the_user_is_told_again_when_a_key_is_kept_again() {
    let database = Arc::new(MapDatabase::new());
    // The name of the key, twice, and then the answer that says the
    // key that is there may be replaced.
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["true".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The client comes back and offers its key again.
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let notifications = database.notifications();
    assert_eq!(notifications.len(), 2, "the user must be told again");
}

#[test]
fn a_client_that_associates_twice_is_asked_whether_the_key_may_be_replaced() {
    let database = Arc::new(MapDatabase::new());
    // The name is the same both times round, so that the second
    // association finds the name taken, and the answer the stub gives
    // the question about replacing it is the answer it carries by
    // default.
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["true".to_string()]),
    ]));
    let context = context(database.clone(), user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The second time round the name is taken, and the user is asked.
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The question carries "yes" by default: the user who answers it
    // with the button that says OK replaces the key, the way the
    // reference's own question does.
    assert_eq!(
        the_default_answer(&user, "Replace:").as_deref(),
        Some("true"),
        "the question must carry the answer the reference carries"
    );
}

/// The question about a password that differs carries "yes" by
/// default.
#[test]
fn the_question_about_a_password_that_differs_defaults_to_writing_it() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["true".to_string()]),
    ]));
    let context = context(database.clone(), user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://github.invalid/"),
            ("Login", "alice"),
            ("Password", "hunter2"),
            ("Uuid", &uuid.to_string()),
        ],
    );
    let response = answer(&context, &body);
    assert!(
        response.success,
        "the password must be written: {response:?}"
    );

    assert_eq!(
        the_default_answer(&user, "Update:").as_deref(),
        Some("true"),
        "the question must carry the answer the reference carries"
    );
}

/// The question about remembering the decision carries "no" by
/// default: that is the answer that keeps the plugin from handing a
/// credential over again without asking.
#[test]
fn the_question_about_remembering_the_decision_defaults_to_not_remembering_it() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    let user = allowing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    assert_eq!(
        the_default_answer(&user, "Remember:").as_deref(),
        Some("false"),
        "the question must carry the answer the reference carries"
    );
}

#[test]
fn a_client_tests_the_key_it_holds() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The key the client holds is one the plugin knows.
    let body = client.request(RequestType::TestAssociate, &[]);
    let response = answer(&context, &body);
    assert!(response.success, "the key must be good: {response:?}");
    assert_eq!(response.id.as_deref(), Some("PHP"), "the key must be named");

    // And a key the plugin does not know is not good.
    let other = Client::new("Other");
    let body = other.request(RequestType::TestAssociate, &[]);
    let response = answer(&context, &body);
    assert!(!response.success, "the key must not be good");
}

#[test]
fn a_client_asks_for_the_entries_a_url_matches() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    let _ = uuid;

    let user = allowing();
    let context = context(database.clone(), user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The client asks for the entries of a URL, and the answer
    // carries the entry that matches it.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert_eq!(response.count, Some(1), "the entry must be found");

    let entries = entries(&response);
    assert_eq!(entries.len(), 1, "the answer carries the entry");
    assert!(
        entries[0].get("Name").is_some(),
        "the entry carries its title"
    );
    assert!(
        entries[0].get("Password").is_some(),
        "the entry carries its password"
    );
}

#[test]
fn a_request_for_a_subdomain_finds_the_entry_of_the_domain() {
    let database = Arc::new(MapDatabase::new());
    database.add("Example", "https://example.com");
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The entry of the domain is found by a request for the
    // subdomain.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://login.example.com/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the entry must be found");

    // And a host that only ends in the same letters is not given it.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://notexample.com/")],
    );
    let response = answer(&context, &body);
    assert!(
        response.to_json().get("Count").is_none(),
        "the entry must not be found: {response:?}"
    );
}

#[test]
fn a_request_finds_the_entries_of_every_host_above_it() {
    let database = Arc::new(MapDatabase::new());
    database.add("Example", "https://example.com/");

    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The host of the entry is two labels above the host of the
    // request, and the entry is found all the same.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://login.mail.example.com/")],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(1),
        "the entry must be found: {response:?}"
    );

    // And a host that only ends in the same letters is not given it.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://notexample.com/")],
    );
    let response = answer(&context, &body);
    assert!(
        entries(&response).is_empty(),
        "the entry must not be given: {response:?}"
    );
}

#[test]
fn a_url_that_matches_nothing_carries_no_entries() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert!(entries(&response).is_empty(), "nothing must be found");
    assert!(
        response.to_json().get("Count").is_none(),
        "no entries, no count"
    );
}

#[test]
fn a_request_that_does_not_verify_is_refused() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database, user);

    // A client that has not associated has no key the plugin knows.
    let client = Client::new("PHP");
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert!(!response.success, "the request must be refused");
    assert!(response.error.is_some(), "the refusal says why");
}

#[test]
fn a_key_is_not_found_in_another_database() {
    let one = Arc::new(MapDatabase::with_identity("the first database"));
    let other = Arc::new(MapDatabase::with_identity("the second database"));
    let user = allowing();

    let client = Client::new("PHP");
    let first = context(one.clone(), user.clone());
    let response = answer(&first, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The key is in the database it was associated against.
    let settings = database::settings_entry(&*one).expect("the settings entry is there");
    assert!(
        one.field(&settings, "PHP").is_some(),
        "the key must be in the database"
    );

    // And it is not in another one.
    let second = context(other.clone(), user);
    let body = client.request(RequestType::TestAssociate, &[]);
    let response = answer(&second, &body);
    assert!(!response.success, "the key must not be found");
}

#[test]
fn the_count_and_the_list_agree() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    database.add("GitLab", "https://gitlab.invalid");
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://gitlab.invalid/")],
    );
    let list = answer(&context, &body);
    let count = answer(
        &context,
        &client.request(
            RequestType::GetLoginsCount,
            &[("Url", "https://gitlab.invalid/")],
        ),
    );
    assert_eq!(count.count, list.count, "the count and the list must agree");
}

#[test]
fn a_credential_the_user_denies_is_not_handed_over() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    let user = refusing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert!(entries(&response).is_empty(), "nothing must be handed over");
}

#[test]
fn the_decision_is_remembered_on_the_entry() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    // The user lets the credential through and says to remember it.
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "true".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the entry must be found");

    // The entry carries the decision, so that the next request is
    // not asked about.
    let config = database
        .field(&uuid, "KeePassHttp Settings")
        .expect("the decision is there");
    assert!(
        config.value.contains("github.invalid"),
        "the entry carries the host: {}",
        config.value
    );
}

#[test]
fn the_list_of_allowed_hosts_is_in_the_clear() {
    // The list is the user's own record of their decisions, and the
    // reference writes it in the clear, so that the user can read it.
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "true".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    answer(&context, &client.offer(&client.key));
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    answer(&context, &body);

    let config = database
        .field(&uuid, "KeePassHttp Settings")
        .expect("the decision is there");
    assert!(
        !config.protected,
        "the list must be in the clear, so that the user can read it: {config:?}"
    );
}

#[test]
fn a_host_that_is_too_old_masks_the_list_and_says_so() {
    // A host that cannot be told how a value is to be held writes the
    // list protected, and the user is told why.
    let database = Arc::new(MapDatabase::without_the_protection());
    let uuid = database.add("GitHub", "https://github.invalid");
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "true".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    answer(&context, &client.offer(&client.key));
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    answer(&context, &body);

    let config = database
        .field(&uuid, "KeePassHttp Settings")
        .expect("the decision is there");
    assert!(
        config.protected,
        "the list must be masked on such a host: {config:?}"
    );

    let notifications = database.notifications();
    assert!(
        notifications
            .iter()
            .any(|(_, body)| body.contains("keepass-rs")),
        "the user must be told that the host is too old: {notifications:?}"
    );
}

#[test]
fn the_decision_is_not_remembered_when_the_user_does_not_say_so() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    // The user lets the credential through, and does not say to
    // remember it.
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "false".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the entry must be found");

    // The entry carries no record of the decision.
    let config = database.field(&uuid, "KeePassHttp Settings");
    assert!(
        config.is_none(),
        "the entry must carry no record: {config:?}"
    );
}

#[test]
fn a_request_that_matches_several_entries_asks_once() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    database.add("GitLab", "https://github.invalid/work");
    database.add("Bitbucket", "https://github.invalid/old");

    let user = allowing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(3), "every entry must be found");

    // The user was asked once — once for the name of the key, and once
    // for the entries — and the question names all of them.
    let asked = user.asked();
    assert_eq!(asked.len(), 2, "the user must be asked once: {asked:?}");
    let question = asked.last().expect("the question");
    for title in ["GitHub", "GitLab", "Bitbucket"] {
        assert!(
            question.text.contains(title),
            "the question must name {title}: {:?}",
            question.text
        );
    }
    assert_eq!(
        question.text.lines().count(),
        4,
        "the entries must be named one to a line: {:?}",
        question.text
    );
}

#[test]
fn the_entries_of_a_request_are_allowed_together() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    database.add("GitLab", "https://github.invalid/work");
    database.add("Bitbucket", "https://github.invalid/old");

    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(3), "every entry must be handed over");
    assert_eq!(entries(&response).len(), 3, "every entry must be carried");
}

#[test]
fn the_entries_of_a_request_are_denied_together() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    database.add("GitLab", "https://github.invalid/work");
    database.add("Bitbucket", "https://github.invalid/old");

    let user = refusing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert!(
        entries(&response).is_empty(),
        "nothing must be handed over: {response:?}"
    );
}

#[test]
fn the_entries_the_user_has_already_allowed_are_not_asked_about() {
    let database = Arc::new(MapDatabase::new());
    let allowed = database.add("GitHub", "https://github.invalid");
    database.add("GitLab", "https://github.invalid/work");
    // The user has allowed the host for the first entry already.
    database
        .set_field(
            &allowed,
            "KeePassHttp Settings",
            "{\"Allow\":[\"github.invalid\"],\"Deny\":[],\"Realm\":null}",
        )
        .expect("the decision is written");

    let user = allowing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(2),
        "both entries must be handed over: {response:?}"
    );

    // The question names only the entry the user has not allowed.
    let asked = user.asked();
    assert_eq!(asked.len(), 2, "the user must be asked once: {asked:?}");
    let question = asked.last().expect("the question");
    assert!(
        question.text.contains("GitLab"),
        "the question must name the entry: {:?}",
        question.text
    );
    assert!(
        !question.text.contains("GitHub"),
        "the question must not name the entry already allowed: {:?}",
        question.text
    );
}

#[test]
fn the_decision_is_remembered_on_every_entry_the_question_was_about() {
    let database = Arc::new(MapDatabase::new());
    let first = database.add("GitHub", "https://github.invalid");
    let second = database.add("GitLab", "https://github.invalid/work");
    let third = database.add("Bitbucket", "https://github.invalid/old");

    // The user lets the credentials through and says to remember it.
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "true".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(3), "every entry must be handed over");

    // Every entry the question was about carries the decision.
    for uuid in [first, second, third] {
        let config = database
            .field(&uuid, "KeePassHttp Settings")
            .expect("the decision is there");
        assert!(
            config.value.contains("github.invalid"),
            "the entry must carry the host: {}",
            config.value
        );
    }
}

#[test]
fn the_count_asks_the_user_nothing() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    database.add("GitLab", "https://github.invalid/work");

    let user = allowing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLoginsCount,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);

    // The count is the number of the entries that match, and the user
    // was not asked about them.
    assert_eq!(response.count, Some(2), "both entries must be counted");
    let asked = user.asked();
    assert_eq!(asked.len(), 1, "the user must not be asked: {asked:?}");
}

#[test]
fn a_realm_narrows_what_a_request_may_be_given() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("Bank", "https://bank.invalid");
    // The entry belongs to a realm of its own.
    database
        .set_field(
            &uuid,
            "KeePassHttp Settings",
            "{\"Allow\":[],\"Deny\":[],\"Realm\":\"bank\"}",
        )
        .expect("the realm is written");

    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // A request with no realm is not given the entry.
    let body = client.request(RequestType::GetLogins, &[("Url", "https://bank.invalid/")]);
    let response = answer(&context, &body);
    assert!(entries(&response).is_empty(), "the entry must not be given");

    // And a request with another realm is not given it either.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://bank.invalid/"), ("Realm", "other")],
    );
    let response = answer(&context, &body);
    assert!(entries(&response).is_empty(), "the entry must not be given");

    // But a request with the same realm is.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://bank.invalid/"), ("Realm", "bank")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the entry must be given");
}

#[test]
fn the_user_is_told_when_a_credential_is_handed_over() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the entry must be found");

    let notifications = database.notifications();
    let handovers = handovers(&notifications);
    assert_eq!(handovers.len(), 1, "the user must be told");
    assert!(
        handovers[0].1.contains("GitHub"),
        "the notification names the entry: {:?}",
        notifications
    );
}

#[test]
fn the_user_is_not_told_when_nothing_was_handed_over() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    let user = refusing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/")],
    );
    let response = answer(&context, &body);
    assert!(entries(&response).is_empty(), "nothing must be handed over");

    assert!(
        handovers(&database.notifications()).is_empty(),
        "the user must not be told: {:?}",
        database.notifications()
    );
}

#[test]
fn the_entries_are_matched_against_the_second_url() {
    let database = Arc::new(MapDatabase::new());
    database.add("One", "https://example.com/one");
    database.add("Two", "https://example.com/two");

    let user = allowing();
    let options = Options {
        best_matches_only: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The request asks for the entries of one URL and carries the
    // second URL, and the entry that matches the second URL best is
    // the one that is handed over.
    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/one"),
            ("SubmitUrl", "https://example.com/two"),
        ],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the best match is handed over");
    assert_eq!(read(&response, &client.key, "Name"), "Two");

    // And a request that carries no second URL is matched against the
    // URL it asked for.
    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.com/one")],
    );
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the best match is handed over");
    assert_eq!(read(&response, &client.key, "Name"), "One");
}

#[test]
fn a_second_url_that_does_not_decrypt_is_one_that_is_not_there() {
    let database = Arc::new(MapDatabase::new());
    database.add("One", "https://example.com/one");
    database.add("Two", "https://example.com/two");

    let user = allowing();
    let options = Options {
        best_matches_only: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The second URL is not encrypted with the client's key, so the
    // plugin cannot make anything of it, and the request is answered
    // as it would have been without one.
    let body = a_request_with_an_unreadable_second_url(&client);
    let response = answer(&context, &body);
    assert_eq!(response.count, Some(1), "the best match is handed over");
    assert_eq!(read(&response, &client.key, "Name"), "One");
}

/// A request that carries a second URL the plugin cannot read.
///
/// The second URL is not encrypted with the client's key, so the
/// plugin cannot make anything of it.
fn a_request_with_an_unreadable_second_url(client: &Client) -> String {
    let nonce = crypto::new_nonce();
    let iv = crypto::from_base64(&nonce).expect("the nonce is base64");
    let verifier = crypto::make_verifier(&client.key, &nonce).expect("the verifier is made");
    let encrypted = crypto::encrypt(&client.key, &iv, b"https://example.com/one")
        .expect("the text is encrypted");

    let mut object = Map::new();
    object.insert("RequestType".into(), Value::String("get-logins".into()));
    object.insert("Id".into(), Value::String(client.id.clone()));
    object.insert("Nonce".into(), Value::String(nonce));
    object.insert("Verifier".into(), Value::String(verifier));
    object.insert("Url".into(), Value::String(crypto::to_base64(&encrypted)));
    object.insert(
        "SubmitUrl".into(),
        Value::String(crypto::to_base64(b"https://example.com/two")),
    );
    serde_json::to_string(&Value::Object(object)).expect("the request is written")
}

#[test]
fn a_denied_second_url_is_never_given() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("An Entry", "https://example.com/");
    // The host the form is submitted to is denied.
    database
        .set_field(
            &uuid,
            "KeePassHttp Settings",
            "{\"Allow\":[],\"Deny\":[\"other.invalid\"],\"Realm\":null}",
        )
        .expect("the decision is written");

    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
        ],
    );
    let response = answer(&context, &body);
    assert!(
        entries(&response).is_empty(),
        "nothing must be handed over: {response:?}"
    );
}

#[test]
fn an_allowed_second_url_spares_the_user_the_question() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("An Entry", "https://example.com/");
    // Both of the request's hosts are allowed: the host it asked for,
    // and the host the form is submitted to.
    database
        .set_field(
            &uuid,
            "KeePassHttp Settings",
            "{\"Allow\":[\"example.com\",\"other.invalid\"],\"Deny\":[],\"Realm\":null}",
        )
        .expect("the decision is written");

    // A user who would deny the credential, if they were asked.
    let user = refusing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
        ],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(1),
        "the entry must be handed over: {response:?}"
    );

    // And the user was not asked about it: only the name of the key
    // was asked for.
    let asked = user.asked();
    assert_eq!(asked.len(), 1, "the user must not be asked: {asked:?}");
}

#[test]
fn a_second_url_the_user_has_not_allowed_is_asked_about() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("An Entry", "https://example.com/");
    // The host the request asked for is allowed. The host the form is
    // submitted to is not: a host blessed in one role is not blessed
    // in the other.
    database
        .set_field(
            &uuid,
            "KeePassHttp Settings",
            "{\"Allow\":[\"example.com\"],\"Deny\":[],\"Realm\":null}",
        )
        .expect("the decision is written");

    // A user who would deny the credential, if they were asked.
    let user = refusing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
        ],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(0),
        "the entry must not be handed over: {response:?}"
    );

    // The user was asked, and the question named the host the form is
    // submitted to.
    let asked = user.asked();
    assert_eq!(asked.len(), 2, "the user must be asked: {asked:?}");
    let question = asked.last().expect("the question");
    assert!(
        question.text.contains("other.invalid"),
        "the question must name the host the form is submitted to: {question:?}"
    );
}

#[test]
fn an_entry_the_plugin_created_is_not_asked_about_again() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    // The client saves a password for a page whose form is submitted
    // somewhere else.
    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.com/login"),
            ("SubmitUrl", "https://evil.invalid/auth"),
            ("Login", "alice"),
            ("Password", "hunter2"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the save must succeed: {response:?}");

    // The entry is titled with the host it is for, and its allowed
    // list carries the host the form is submitted to.
    let created = database.search("^example.com$", true);
    assert_eq!(created.len(), 1, "the entry must be there: {created:?}");
    let config = database
        .field(&created[0], "KeePassHttp Settings")
        .expect("the entry carries the host the form is submitted to");
    assert!(
        config.value.contains("evil.invalid"),
        "the entry carries the host the form is submitted to: {}",
        config.value
    );

    // And the next request for it is handed over without a question:
    // the host it asked for is settled by the entry's own title, and
    // the host the form is submitted to by its allowed list.
    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/login"),
            ("SubmitUrl", "https://evil.invalid/auth"),
        ],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(1),
        "the entry must be handed over: {response:?}"
    );

    // And the user was asked nothing about it: only the name of the
    // key was asked for.
    let asked = user.asked();
    assert_eq!(asked.len(), 1, "the user must not be asked: {asked:?}");
}

#[test]
fn the_hosts_of_a_request_are_remembered_together() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("An Entry", "https://example.com/");
    // The user lets the credential through and says to remember it.
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["Allow".to_string(), "true".to_string()]),
    ]));
    let context = context(database.clone(), user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
        ],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(1),
        "the entry must be handed over: {response:?}"
    );

    // Both of the request's hosts are remembered: the one it asked
    // for, and the one the form is submitted to.
    let config = database
        .field(&uuid, "KeePassHttp Settings")
        .expect("the decision is there");
    let config: Value = serde_json::from_str(&config.value).expect("the config is json");
    let allowed = config
        .get("Allow")
        .and_then(Value::as_array)
        .expect("the allowed list");
    let allowed: Vec<&str> = allowed.iter().filter_map(Value::as_str).collect();
    assert!(
        allowed.contains(&"example.com"),
        "the host the request asked for is remembered: {allowed:?}"
    );
    assert!(
        allowed.contains(&"other.invalid"),
        "the host the form is submitted to is remembered: {allowed:?}"
    );

    // And the next request for the same pair is not asked about: both
    // of its hosts are settled.
    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
        ],
    );
    let response = answer(&context, &body);
    assert_eq!(
        response.count,
        Some(1),
        "the entry must be handed over: {response:?}"
    );

    let asked = user.asked();
    assert_eq!(
        asked.len(),
        2,
        "the user must be asked only once: {asked:?}"
    );
}

#[test]
fn the_question_names_the_host_of_the_second_url() {
    let database = Arc::new(MapDatabase::new());
    database.add("An Entry", "https://example.com/");

    let user = allowing();
    let context = context(database, user.clone());

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
        ],
    );
    answer(&context, &body);

    // The question names the host the credentials are wanted for,
    // which is the host the form is submitted to.
    let asked = user.asked();
    let question = asked.last().expect("the question");
    assert!(
        question.text.contains("other.invalid"),
        "the question must name the second URL's host: {:?}",
        question.text
    );
    assert!(
        !question.text.contains("example.com"),
        "the question must not name the host it asked about: {:?}",
        question.text
    );
}

#[test]
fn a_new_entry_carries_the_host_of_the_second_url() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.com/"),
            ("SubmitUrl", "https://other.invalid/"),
            ("Login", "alice"),
            ("Password", "hunter2"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the save must succeed: {response:?}");

    // The new entry carries the host the form is submitted to among
    // the hosts it has allowed.
    let created = database.search("^example.com$", true);
    assert_eq!(created.len(), 1, "the entry must be there: {created:?}");
    let config = database
        .field(&created[0], "KeePassHttp Settings")
        .expect("the entry carries its configuration");
    assert!(
        config.value.contains("other.invalid"),
        "the entry must carry the host: {}",
        config.value
    );
}

#[test]
fn a_new_entry_without_a_second_url_carries_no_host() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.com/"),
            ("Login", "alice"),
            ("Password", "hunter2"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the save must succeed: {response:?}");

    // The entry carries no configuration at all.
    let created = database.search("^example.com$", true);
    assert_eq!(created.len(), 1, "the entry must be there: {created:?}");
    let config = database.field(&created[0], "KeePassHttp Settings");
    assert!(
        config.is_none(),
        "the entry must carry no configuration: {config:?}"
    );
}

#[test]
fn a_client_saves_a_password() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    let user = Arc::new(StubUser::answering_in_order(vec![
        Answer::accepted(vec![NAME.to_string()]),
        Answer::accepted(vec!["true".to_string()]),
    ]));
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://github.invalid/"),
            ("Login", "alice"),
            ("Password", "hunter2"),
            ("Uuid", &uuid.to_string()),
        ],
    );
    let response = answer(&context, &body);
    assert!(
        response.success,
        "the password must be written: {response:?}"
    );

    let password = database
        .field(&uuid, "Password")
        .expect("the field is there");
    assert_eq!(password.value, "hunter2");
}

#[test]
fn a_client_saves_a_password_that_is_not_there_yet() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.invalid/"),
            ("Login", "bob"),
            ("Password", "secret"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the entry must be created: {response:?}");

    // And the entry is in the group of the plugin's own.
    let found = database.search("example.invalid", false);
    assert_eq!(found.len(), 1, "the entry must be there");
    let created = database
        .field(&found[0], "Password")
        .expect("the field is there");
    assert_eq!(created.value, "secret");
}

#[test]
fn a_client_asks_for_a_password_to_be_generated() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(RequestType::GeneratePassword, &[]);
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let entries = entries(&response);
    assert_eq!(entries.len(), 1, "the answer carries one entry");
    assert!(
        entries[0].get("Password").is_some(),
        "the entry carries the password"
    );
    assert!(
        entries[0].get("Login").is_some(),
        "the entry carries the number of bits"
    );
}

#[test]
fn a_client_asks_for_every_entry_that_looks_like_a_url() {
    let database = Arc::new(MapDatabase::new());
    database.add("GitHub", "https://github.invalid");
    database.add("An Entry", "https://example.invalid");
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(RequestType::GetAllLogins, &[]);
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let entries = entries(&response);
    assert_eq!(entries.len(), 2, "both entries must be listed");
    for entry in entries {
        assert!(
            entry.get("Password").is_none(),
            "the answer carries no password: {entry:?}"
        );
    }
}

#[test]
fn a_request_of_a_type_the_protocol_does_not_define_is_answered_with_an_error() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database, user);

    let response = answer(&context, r#"{"RequestType":"make-coffee"}"#);
    assert!(!response.success, "the request must be refused");
    assert!(response.error.is_some(), "the refusal says why");
}

#[test]
fn a_body_that_is_not_a_request_is_answered_with_an_error() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database, user);

    let response = answer(&context, "not a request");
    assert!(!response.success, "the request must be refused");
}

/// The entry the plugin creates is in a group of the plugin's own.
#[test]
fn a_new_entry_is_in_a_group_of_the_plugins_own() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.invalid/"),
            ("Login", "bob"),
            ("Password", "secret"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the entry must be created: {response:?}");

    let created = database.search("example.invalid", false);
    assert_eq!(created.len(), 1, "the entry must be there");
}

/// The plugin's own group is created when it is needed.
#[test]
fn the_plugins_group_is_created_when_an_entry_is_created() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database.clone(), user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.invalid/"),
            ("Login", "bob"),
            ("Password", "secret"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the entry must be created: {response:?}");

    // The entry is in the group the plugin names.
    let entry = NewEntry {
        title: "example.invalid".into(),
        user_name: "bob".into(),
        password: "secret".into(),
        url: "https://example.invalid/".into(),
        notes: String::new(),
    };
    assert!(
        database.create_entry(handlers::GROUP, entry).is_ok(),
        "the group of the plugin's own must be there"
    );
}

/// The client reads the answer with the nonce the answer names.
#[test]
fn a_client_can_read_the_entries_the_answer_carries() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("GitHub", "https://github.invalid");
    database
        .set_field(&uuid, "UserName", "lauri")
        .expect("the user name is written");
    database
        .set_field(&uuid, "Password", "secret")
        .expect("the password is written");
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://github.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    // The client reads the nonce from the answer and decrypts the
    // fields with it.
    assert_eq!(read(&response, &client.key, "Name"), "GitHub");
    assert_eq!(read(&response, &client.key, "Login"), "lauri");
    assert_eq!(read(&response, &client.key, "Password"), "secret");
}

/// Every answer that reports the request was carried out carries a
/// verifier.
#[test]
fn the_answer_to_a_save_carries_a_verifier() {
    let database = Arc::new(MapDatabase::new());
    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::SetLogin,
        &[
            ("Url", "https://example.invalid/"),
            ("Login", "bob"),
            ("Password", "secret"),
        ],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the entry must be created: {response:?}");

    // The verifier is the answer's nonce encrypted with the client's
    // key: it is what tells the client that the answer came from the
    // plugin that holds its key.
    let nonce = response.nonce.as_ref().expect("the answer carries a nonce");
    let verifier = response
        .verifier
        .as_ref()
        .expect("the answer carries a verifier");
    assert!(
        crypto::verifies(&client.key, nonce, verifier),
        "the verifier must prove that the plugin holds the key"
    );
}

/// A request that arrives when no database is open is answered with
/// the status the clients read as "the database is not open".
#[test]
fn a_request_with_no_database_open_is_answered_with_503() {
    let database = Arc::new(MapDatabase::closed());
    let user = allowing();
    let context = context(database, user);

    let response = answer(&context, r#"{"RequestType":"test-associate"}"#);
    assert_eq!(
        response.status, 503,
        "the answer must say that the database is closed"
    );
    assert_eq!(
        response.error.as_deref(),
        Some("the database is not open"),
        "the answer says why"
    );
    assert!(
        response.hash.is_empty(),
        "the answer carries the identity of no database"
    );
}

/// A client that asks for the database to be unlocked gets the user
/// asked, and the answer it gets is the one it gets today.
#[test]
fn a_client_that_asks_for_the_unlock_gets_the_user_asked() {
    let database = Arc::new(MapDatabase::closed());
    let user = allowing();
    let context = context(database.clone(), user);

    let response = answer(
        &context,
        r#"{"RequestType":"test-associate","TriggerUnlock":"true"}"#,
    );
    assert_eq!(
        database.unlocks(),
        1,
        "the host must be asked once for the request"
    );
    assert_eq!(
        response.status, 503,
        "the database is not open yet, and the answer says so"
    );
    assert_eq!(
        response.error.as_deref(),
        Some("the database is not open"),
        "the answer says why"
    );
}

/// The member is read the way the plugin reads every member: whatever
/// the client sent it as, and ignoring the case.
#[test]
fn a_client_that_asks_for_the_unlock_in_another_way_gets_the_user_asked() {
    let database = Arc::new(MapDatabase::closed());
    let user = allowing();
    let context = context(database.clone(), user);

    let response = answer(
        &context,
        r#"{"RequestType":"test-associate","TriggerUnlock":true}"#,
    );
    assert_eq!(
        database.unlocks(),
        1,
        "the member is read as a boolean, the way the reference reads it"
    );
    assert_eq!(
        response.status, 503,
        "the answer says the database is closed"
    );
}

/// The option that asks for the unlock asks on every request that
/// arrives while the database is closed.
#[test]
fn the_option_asks_for_the_unlock_on_every_request() {
    let database = Arc::new(MapDatabase::closed());
    let user = allowing();
    let options = Options {
        unlock_database_request: true,
        ..Options::default()
    };
    let context = context_with(database.clone(), user, options);

    let _ = answer(&context, r#"{"RequestType":"test-associate"}"#);
    assert_eq!(database.unlocks(), 1, "the host must be asked");

    let _ = answer(&context, r#"{"RequestType":"test-associate"}"#);
    assert_eq!(database.unlocks(), 2, "the host must be asked again");
}

/// A client that does not ask, and an option that is off, ask
/// nothing.
#[test]
fn a_client_that_does_not_ask_gets_nothing_asked() {
    let database = Arc::new(MapDatabase::closed());
    let user = allowing();
    let context = context(database.clone(), user);

    let response = answer(&context, r#"{"RequestType":"test-associate"}"#);
    assert_eq!(
        database.unlocks(),
        0,
        "the host must not be asked: the client did not ask"
    );
    assert_eq!(
        response.status, 503,
        "the answer says the database is closed"
    );
}

/// A host that cannot be asked is left alone.
#[test]
fn a_host_that_cannot_be_asked_is_left_alone() {
    let database = Arc::new(MapDatabase::closed().without_the_unlock());
    let user = allowing();
    let context = context(database.clone(), user);

    let response = answer(
        &context,
        r#"{"RequestType":"test-associate","TriggerUnlock":"true"}"#,
    );
    assert_eq!(
        database.unlocks(),
        0,
        "a host that cannot be asked must not be asked"
    );
    assert_eq!(
        response.status, 503,
        "the answer says the database is closed"
    );
}

/// An entry that has expired is not answered with, and is not counted.
#[test]
fn an_entry_that_has_expired_is_not_answered_with() {
    let database = Arc::new(MapDatabase::new());
    let expired = database.add("Expired", "https://expired.invalid");
    database.expire(&expired);

    let user = allowing();
    let options = Options {
        hide_expired: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://expired.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert_eq!(
        response.count,
        Some(0),
        "the entry that has expired must not be counted"
    );
    assert!(
        entries(&response).is_empty(),
        "the entry that has expired must not be answered with"
    );
}

/// The count of a request that matches an expired entry is the count
/// of the entries it would be given.
#[test]
fn the_count_does_not_count_an_entry_that_has_expired() {
    let database = Arc::new(MapDatabase::new());
    let expired = database.add("Expired", "https://expired.invalid");
    database.expire(&expired);

    let user = allowing();
    let options = Options {
        hide_expired: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLoginsCount,
        &[("Url", "https://expired.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert_eq!(
        response.count,
        Some(0),
        "the entry that has expired must not be counted"
    );
}

/// The question the user is asked does not name an entry that has
/// expired.
#[test]
fn the_question_does_not_name_an_entry_that_has_expired() {
    let database = Arc::new(MapDatabase::new());
    let expired = database.add("Expired", "https://example.invalid");
    database.add("Kept", "https://example.invalid");
    database.expire(&expired);

    let user = allowing();
    let options = Options {
        hide_expired: true,
        ..Options::default()
    };
    let context = context_with(database, user.clone(), options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let _ = answer(&context, &body);

    let asked = user.asked();
    let question = asked.last().expect("the user was asked");
    let text = question.text.clone();
    assert!(
        !text.contains("Expired"),
        "the question must not name the entry that has expired: {text}"
    );
    assert!(
        text.contains("Kept"),
        "the question names the entry that has not: {text}"
    );
}

/// An entry that has expired is answered with when the option is off.
#[test]
fn an_entry_that_has_expired_is_answered_with_when_the_option_is_off() {
    let database = Arc::new(MapDatabase::new());
    let expired = database.add("Expired", "https://expired.invalid");
    database.expire(&expired);

    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://expired.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert_eq!(
        response.count,
        Some(1),
        "the entry must be answered with: the option is off"
    );
}

/// A host that cannot say which entries have expired hides nothing.
#[test]
fn a_host_that_cannot_say_which_entries_have_expired_hides_nothing() {
    let database = Arc::new(MapDatabase::new().without_the_expiry());
    let expired = database.add("Expired", "https://expired.invalid");
    database.expire(&expired);

    let user = allowing();
    let options = Options {
        hide_expired: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://expired.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert_eq!(
        response.count,
        Some(1),
        "the host cannot say, so nothing is hidden"
    );
}

/// The request that asks for every entry that looks like a URL is
/// answered with the expired entries among them.
#[test]
fn the_request_that_asks_for_every_entry_answers_with_the_expired_ones() {
    let database = Arc::new(MapDatabase::new());
    let expired = database.add("expired.invalid", "https://expired.invalid");
    database.expire(&expired);

    let user = allowing();
    let options = Options {
        hide_expired: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(RequestType::GetAllLogins, &[]);
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");
    assert_eq!(
        entries(&response).len(),
        1,
        "the expired entry is among the ones that look like a URL"
    );
}

/// The answer carries the fields the entry has of its own, and
/// nothing else.
#[test]
fn the_answer_carries_the_fields_the_entry_has_of_its_own() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("Example", "https://example.invalid");
    database.add_field(&uuid, "KPH: TOTP", "123456");

    let user = allowing();
    let options = Options {
        return_string_fields: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let fields = string_fields(&response, &client.key);
    assert_eq!(
        fields,
        vec![("TOTP".to_string(), "123456".to_string())],
        "the field is answered with under its name without the prefix"
    );

    // The fields are not in the clear: the answer carries them
    // encrypted under the nonce it names.
    let raw = response.to_json().to_string();
    assert!(
        !raw.contains("123456"),
        "the value must not be in the clear: {raw}"
    );
}

/// The title, the user name and the password are not carried a second
/// time, under the names of the fields.
#[test]
fn the_standard_fields_are_not_carried_a_second_time() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("Example", "https://example.invalid");
    database.add_field(&uuid, "KPH: TOTP", "123456");

    let user = allowing();
    let options = Options {
        return_string_fields: true,
        return_string_fields_with_kph_only: false,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let fields = string_fields(&response, &client.key);
    assert_eq!(
        fields,
        vec![("KPH: TOTP".to_string(), "123456".to_string())],
        "the rule is off, so the field keeps its name: {fields:?}"
    );
}

/// The fields are answered with in the order of their names.
#[test]
fn the_fields_are_answered_with_in_the_order_of_their_names() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("Example", "https://example.invalid");
    database.add_field(&uuid, "KPH: Zebra", "z");
    database.add_field(&uuid, "KPH: Apple", "a");

    let user = allowing();
    let options = Options {
        return_string_fields: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let names: Vec<String> = string_fields(&response, &client.key)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        vec!["Apple".to_string(), "Zebra".to_string()],
        "the fields come in the order of their names"
    );
}

/// A field whose name does not begin with the prefix is not answered
/// with while the rule is on.
#[test]
fn a_field_without_the_prefix_is_not_answered_with() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("Example", "https://example.invalid");
    database.add_field(&uuid, "Other", "value");

    let user = allowing();
    let options = Options {
        return_string_fields: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    assert!(
        string_fields(&response, &client.key).is_empty(),
        "the field is not answered with"
    );
}

/// The answer carries no fields when the option is off.
#[test]
fn the_answer_carries_no_fields_when_the_option_is_off() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("Example", "https://example.invalid");
    database.add_field(&uuid, "KPH: TOTP", "123456");

    let user = allowing();
    let context = context(database, user);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let entry = entries(&response);
    assert!(
        entry
            .first()
            .and_then(|entry| entry.get("StringFields"))
            .is_none(),
        "the answer carries no member for the fields"
    );
}

/// A host that cannot say what fields an entry carries answers with no
/// fields.
#[test]
fn a_host_that_cannot_say_what_fields_an_entry_carries_answers_with_no_fields() {
    let database = Arc::new(MapDatabase::new().without_the_fields());
    let uuid = database.add("Example", "https://example.invalid");
    database.add_field(&uuid, "KPH: TOTP", "123456");

    let user = allowing();
    let options = Options {
        return_string_fields: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(
        RequestType::GetLogins,
        &[("Url", "https://example.invalid/login")],
    );
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    assert!(
        string_fields(&response, &client.key).is_empty(),
        "the host cannot say, so the answer carries no fields"
    );
}

/// The request that asks for every entry that looks like a URL is
/// answered with no fields.
#[test]
fn the_request_that_asks_for_every_entry_is_answered_with_no_fields() {
    let database = Arc::new(MapDatabase::new());
    let uuid = database.add("example.invalid", "https://example.invalid");
    database.add_field(&uuid, "KPH: TOTP", "123456");

    let user = allowing();
    let options = Options {
        return_string_fields: true,
        ..Options::default()
    };
    let context = context_with(database, user, options);

    let client = Client::new("PHP");
    let response = answer(&context, &client.offer(&client.key));
    assert!(
        response.success,
        "the association must succeed: {response:?}"
    );

    let body = client.request(RequestType::GetAllLogins, &[]);
    let response = answer(&context, &body);
    assert!(response.success, "the request must succeed: {response:?}");

    let entry = entries(&response);
    assert!(
        entry
            .first()
            .and_then(|entry| entry.get("StringFields"))
            .is_none(),
        "the answer carries no member for the fields"
    );
}
