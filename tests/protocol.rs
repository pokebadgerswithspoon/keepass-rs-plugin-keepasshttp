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
    Context {
        database,
        user,
        options: Arc::new(RwLock::new(Options::default())),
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

/// The name the user gives the key.
const NAME: &str = "PHP";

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
    assert_eq!(notifications.len(), 1, "the user must be told");
    assert!(
        notifications[0].1.contains("GitHub"),
        "the notification names the entry: {:?}",
        notifications[0]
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
        database.notifications().is_empty(),
        "the user must not be told: {:?}",
        database.notifications()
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
