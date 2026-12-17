//! The shapes of the requests and the answers.
//!
//! The protocol's wire format is JSON: the request's members are
//! named as the reference names them, and a member the answer does
//! not have is left out, so that a client that reads an absent member
//! reads it as absent rather than as a default.

use serde_json::{Map, Value};

/// The types of request the protocol defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestType {
    /// The client asks whether the key it holds is one the plugin
    /// knows.
    TestAssociate,
    /// The client offers a key and asks to be given a name.
    Associate,
    /// The client asks for the entries a URL matches.
    GetLogins,
    /// The client asks how many entries a URL matches.
    GetLoginsCount,
    /// The client asks for every entry that looks like a URL.
    GetAllLogins,
    /// The client asks for a password to be written.
    SetLogin,
    /// The client asks for a password to be generated.
    GeneratePassword,
}

impl RequestType {
    /// The type's name on the wire.
    pub fn name(self) -> &'static str {
        match self {
            RequestType::TestAssociate => "test-associate",
            RequestType::Associate => "associate",
            RequestType::GetLogins => "get-logins",
            RequestType::GetLoginsCount => "get-logins-count",
            RequestType::GetAllLogins => "get-all-logins",
            RequestType::SetLogin => "set-login",
            RequestType::GeneratePassword => "generate-password",
        }
    }

    /// The type a name stands for.
    ///
    /// The name is matched exactly, and then ignoring the case: the
    /// reference's serialiser reads a member's name both ways.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        let found = match name {
            "test-associate" => RequestType::TestAssociate,
            "associate" => RequestType::Associate,
            "get-logins" => RequestType::GetLogins,
            "get-logins-count" => RequestType::GetLoginsCount,
            "get-all-logins" => RequestType::GetAllLogins,
            "set-login" => RequestType::SetLogin,
            "generate-password" => RequestType::GeneratePassword,
            _ => return None,
        };
        if name.eq_ignore_ascii_case(found.name()) {
            Some(found)
        } else {
            None
        }
    }
}

/// A request the client sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// The type of the request.
    pub kind: Option<RequestType>,
    /// The identifier of the key the request is made with.
    pub id: Option<String>,
    /// The key the client offers, when it associates.
    pub key: Option<String>,
    /// The nonce the request's encrypted fields are encrypted under.
    pub nonce: Option<String>,
    /// The verifier: the nonce encrypted with the key.
    pub verifier: Option<String>,
    /// The URL the request is about, encrypted.
    pub url: Option<String>,
    /// The URL the form is submitted to, encrypted.
    pub submit_url: Option<String>,
    /// The user name, encrypted.
    pub login: Option<String>,
    /// The password, encrypted.
    pub password: Option<String>,
    /// The entry the request is about, encrypted.
    pub uuid: Option<String>,
    /// The realm the request is about, encrypted.
    pub realm: Option<String>,
    /// Whether the client asked the application to unlock the
    /// database.
    ///
    /// The reference declares this member a string, and the examples
    /// in its own README send it as a boolean. The plugin reads it
    /// the same lenient way, and cannot unlock the database either
    /// way.
    pub trigger_unlock: Option<String>,
}

impl Request {
    /// Read a request from the body the client sent.
    ///
    /// The body must be a JSON object. A member's name is matched
    /// exactly and then ignoring the case, a member the plugin does
    /// not know is ignored, and a member the reference declares a
    /// string is read whatever the client sent it as: a client the
    /// reference served is not refused.
    pub fn read(body: &[u8]) -> Option<Self> {
        let value: Value = serde_json::from_slice(body).ok()?;
        let object = value.as_object()?;
        Some(Request {
            kind: member(object, "RequestType")
                .and_then(Value::as_str)
                .and_then(RequestType::from_name),
            id: text(object, "Id"),
            key: text(object, "Key"),
            nonce: text(object, "Nonce"),
            verifier: text(object, "Verifier"),
            url: text(object, "Url"),
            submit_url: text(object, "SubmitUrl"),
            login: text(object, "Login"),
            password: text(object, "Password"),
            uuid: text(object, "Uuid"),
            realm: text(object, "Realm"),
            trigger_unlock: text(object, "TriggerUnlock"),
        })
    }
}

/// An answer the plugin sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    /// The status the answer is sent with.
    ///
    /// The protocol has no member for it: the status is the HTTP
    /// answer's, and a client reads it there.
    pub status: u16,
    /// The type of the request the answer is for.
    pub kind: Option<RequestType>,
    /// Whether the request was carried out.
    pub success: bool,
    /// The identifier of the key the request was carried out with.
    pub id: Option<String>,
    /// The error, when there was one.
    pub error: Option<String>,
    /// The number of entries the answer found.
    pub count: Option<usize>,
    /// The plugin's own version.
    pub version: String,
    /// The identity of the database.
    pub hash: String,
    /// The entries the answer carries.
    pub entries: Option<Vec<ResponseEntry>>,
    /// The nonce the answer's encrypted fields are encrypted under.
    pub nonce: Option<String>,
    /// The verifier: the nonce encrypted with the key.
    pub verifier: Option<String>,
}

impl Default for Response {
    fn default() -> Self {
        Self {
            status: 200,
            kind: None,
            success: false,
            id: None,
            error: None,
            count: None,
            version: String::new(),
            hash: String::new(),
            entries: None,
            nonce: None,
            verifier: None,
        }
    }
}

impl Response {
    /// The answer as the client reads it.
    ///
    /// A member the answer does not have is left out, so that a
    /// client that reads an absent member reads it as absent rather
    /// than as a default.
    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        if let Some(kind) = self.kind {
            object.insert("RequestType".into(), Value::String(kind.name().into()));
        }
        if let Some(error) = &self.error {
            object.insert("Error".into(), Value::String(error.clone()));
        }
        if self.success {
            object.insert("Success".into(), Value::Bool(true));
        }
        if let Some(id) = &self.id {
            object.insert("Id".into(), Value::String(id.clone()));
        }
        if let Some(count) = self.count {
            if count > 0 {
                object.insert("Count".into(), Value::from(count));
            }
        }
        if !self.version.is_empty() {
            object.insert("Version".into(), Value::String(self.version.clone()));
        }
        if !self.hash.is_empty() {
            object.insert("Hash".into(), Value::String(self.hash.clone()));
        }
        if let Some(entries) = &self.entries {
            object.insert(
                "Entries".into(),
                Value::Array(entries.iter().map(ResponseEntry::to_json).collect()),
            );
        }
        if let Some(nonce) = &self.nonce {
            object.insert("Nonce".into(), Value::String(nonce.clone()));
        }
        if let Some(verifier) = &self.verifier {
            object.insert("Verifier".into(), Value::String(verifier.clone()));
        }
        Value::Object(object)
    }
}

/// An entry the answer carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResponseEntry {
    /// The entry's title.
    pub name: String,
    /// The entry's user name.
    pub login: String,
    /// The entry's password, when the answer carries one.
    pub password: Option<String>,
    /// The entry's identifier.
    pub uuid: String,
    /// The fields the entry carries of its own, when the answer
    /// carries them.
    pub string_fields: Option<Vec<ResponseStringField>>,
}

impl ResponseEntry {
    /// The entry as the client reads it.
    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("Name".into(), Value::String(self.name.clone()));
        object.insert("Login".into(), Value::String(self.login.clone()));
        if let Some(password) = &self.password {
            object.insert("Password".into(), Value::String(password.clone()));
        }
        object.insert("Uuid".into(), Value::String(self.uuid.clone()));
        if let Some(fields) = &self.string_fields {
            object.insert(
                "StringFields".into(),
                Value::Array(fields.iter().map(ResponseStringField::to_json).collect()),
            );
        }
        Value::Object(object)
    }
}

/// A field of an entry, as the answer carries it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResponseStringField {
    /// The field's name.
    pub key: String,
    /// The field's value.
    pub value: String,
}

impl ResponseStringField {
    /// The field as the client reads it.
    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("Key".into(), Value::String(self.key.clone()));
        object.insert("Value".into(), Value::String(self.value.clone()));
        Value::Object(object)
    }
}

/// The member of the object, by its name.
///
/// The name is matched exactly, and then ignoring the case: the
/// reference's serialiser reads a member's name both ways.
fn member<'a>(object: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
    if let Some(value) = object.get(name) {
        return Some(value);
    }
    object
        .iter()
        .find(|(member, _)| member.eq_ignore_ascii_case(name))
        .map(|(_, value)| value)
}

/// A member's text, whatever the client sent it as.
///
/// The reference declares some of its members strings, and the
/// examples in its own README send them as booleans. The plugin
/// reads them the same lenient way.
fn text(object: &Map<String, Value>, name: &str) -> Option<String> {
    match member(object, name)? {
        Value::String(text) => Some(text.clone()),
        Value::Bool(value) => Some(value.to_string()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_read() {
        let body = br#"{"RequestType":"get-logins","Id":"PHP","Nonce":"bm9uY2U="}"#;
        let request = Request::read(body).expect("the request is read");
        assert_eq!(request.kind, Some(RequestType::GetLogins));
        assert_eq!(request.id.as_deref(), Some("PHP"));
        assert_eq!(request.nonce.as_deref(), Some("bm9uY2U="));
    }

    #[test]
    fn a_body_that_is_not_an_object_is_refused() {
        assert!(Request::read(b"[]").is_none());
        assert!(Request::read(b"not json").is_none());
    }

    #[test]
    fn a_members_name_is_matched_ignoring_the_case() {
        let body = br#"{"requesttype":"test-associate","id":"PHP"}"#;
        let request = Request::read(body).expect("the request is read");
        assert_eq!(request.kind, Some(RequestType::TestAssociate));
        assert_eq!(request.id.as_deref(), Some("PHP"));
    }

    #[test]
    fn a_member_the_plugin_does_not_know_is_ignored() {
        let body = br#"{"RequestType":"get-logins","SomethingNew":"value"}"#;
        let request = Request::read(body).expect("the request is read");
        assert_eq!(request.kind, Some(RequestType::GetLogins));
    }

    #[test]
    fn a_member_the_reference_declares_a_string_is_read_as_a_boolean() {
        let body = br#"{"RequestType":"get-logins","TriggerUnlock":true}"#;
        let request = Request::read(body).expect("the request is read");
        assert_eq!(request.kind, Some(RequestType::GetLogins));
        assert_eq!(request.trigger_unlock.as_deref(), Some("true"));
    }

    #[test]
    fn a_request_of_a_type_the_protocol_does_not_define_has_no_kind() {
        let body = br#"{"RequestType":"make-coffee"}"#;
        let request = Request::read(body).expect("the request is read");
        assert_eq!(request.kind, None);
    }

    #[test]
    fn an_answer_carries_only_what_it_has() {
        let response = Response {
            kind: Some(RequestType::TestAssociate),
            version: "0.1.0".into(),
            hash: "the identity".into(),
            ..Response::default()
        };
        let object = response.to_json();
        let object = object.as_object().expect("the answer is an object");
        assert_eq!(
            object.len(),
            3,
            "the answer carries three members: {object:?}"
        );
        assert!(object.contains_key("RequestType"));
        assert!(object.contains_key("Version"));
        assert!(object.contains_key("Hash"));
        assert!(
            !object.contains_key("Success"),
            "a failure carries no success"
        );
        assert!(!object.contains_key("Count"), "no entries, no count");
        assert!(!object.contains_key("Entries"), "no entries, no entries");
    }

    #[test]
    fn an_answer_with_no_entries_carries_no_count() {
        let response = Response {
            kind: Some(RequestType::GetLogins),
            count: Some(0),
            entries: Some(Vec::new()),
            ..Response::default()
        };
        let object = response.to_json();
        let object = object.as_object().expect("the answer is an object");
        assert!(!object.contains_key("Count"));
        assert!(
            object.contains_key("Entries"),
            "the answer carries the entries it found"
        );
    }

    #[test]
    fn an_answer_that_succeeded_carries_the_success() {
        let response = Response {
            kind: Some(RequestType::GetLogins),
            success: true,
            count: Some(2),
            id: Some("PHP".into()),
            ..Response::default()
        };
        let object = response.to_json();
        let object = object.as_object().expect("the answer is an object");
        assert_eq!(object.get("Success"), Some(&Value::Bool(true)));
        assert_eq!(object.get("Count"), Some(&Value::from(2)));
        assert_eq!(object.get("Id"), Some(&Value::String("PHP".into())));
    }
}
