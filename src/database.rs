//! The seam to the database, the entry search, and the field reads.
//!
//! The plugin declares what it needs of the database as a trait of
//! its own, and implements it twice: over the host's table, and over
//! a map, for the tests. The handlers are plain functions over the
//! trait, and the tests drive them against the map.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use uuid::Uuid;

/// The title of the entry the plugin keeps its keys in.
pub const SETTINGS_TITLE: &str = "KeePassHttp Settings";

/// The field the names of the keys are kept under.
///
/// The names are kept so that the plugin can remove every key it
/// keeps: the interface reads a field by its name and cannot list
/// the fields an entry carries.
pub const KEY_NAMES: &str = "AES Keys";

/// The names the settings entry's own fields carry.
///
/// A key's name is the name of a field of the settings entry, and
/// those fields have their names: the five every KeePass entry
/// carries, and the field the names of the keys are kept under.
const RESERVED_NAMES: [&str; 6] = ["Title", "UserName", "Password", "URL", "Notes", KEY_NAMES];

/// The names the fields every entry carries have.
///
/// The answer carries the title, the user name and the password under
/// the names the protocol gives them, and the fields of its own are
/// the ones the user added.
pub const STANDARD_FIELDS: [&str; 5] = ["Title", "UserName", "Password", "URL", "Notes"];

/// A field of an entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Field {
    /// The field's value.
    pub value: String,
    /// Whether the field is protected in memory.
    pub protected: bool,
}

/// An entry to create.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewEntry {
    /// The entry's title.
    pub title: String,
    /// The entry's user name.
    pub user_name: String,
    /// The entry's password.
    pub password: String,
    /// The entry's URL.
    pub url: String,
    /// The entry's notes.
    pub notes: String,
}

/// What went wrong.
///
/// An error names what went wrong and carries no secret.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The host refused the call.
    #[error("the host refused the call")]
    Refused,
    /// The entry the call named is not there.
    #[error("the entry is not there")]
    NoEntry,
    /// The group the call named is not there.
    #[error("the group is not there")]
    NoGroup,
}

/// What the plugin needs of the database.
///
/// The trait is the plugin's own seam to the host's table. It is
/// kept in step with the interface, and the mapping is one module.
pub trait Database: Send + Sync {
    /// Whether a database is open.
    ///
    /// The plugin serves the database that is open, and says so to a
    /// client that asks while there is none.
    fn is_open(&self) -> bool;

    /// The identity of the open database.
    fn identity(&self) -> Option<String>;

    /// The entries that match a query.
    ///
    /// The query is matched against the entries' titles and their
    /// URLs, as literal text or as a regular expression.
    fn search(&self, query: &str, regular: bool) -> Vec<Uuid>;

    /// A field of an entry.
    fn field(&self, uuid: &Uuid, name: &str) -> Option<Field>;

    /// Write a field of an entry.
    ///
    /// The value of a custom field is written protected: the plugin
    /// does not say otherwise, and a value whose nature nobody has
    /// said is protected.
    fn set_field(&self, uuid: &Uuid, name: &str, value: &str) -> Result<(), Error>;

    /// Write a field of an entry, and say whether the value of a
    /// custom field is protected.
    ///
    /// The choice says how the value of a *custom* field is held. The
    /// password is protected whatever the plugin says, and the title,
    /// the user name, the URL and the notes are in the clear, as they
    /// are in KeePass.
    fn set_field_with_protection(
        &self,
        uuid: &Uuid,
        name: &str,
        value: &str,
        protected: bool,
    ) -> Result<(), Error> {
        let _ = protected;
        self.set_field(uuid, name, value)
    }

    /// Whether the host can be told how a value is to be held.
    ///
    /// A host that is older than version 8 does not offer the choice:
    /// the value of a custom field is written protected whatever the
    /// plugin says.
    fn names_the_protection(&self) -> bool;

    /// Whether the host can be asked to have the user unlock the
    /// database.
    ///
    /// A host that is older than version 11 does not offer the
    /// unlock: the plugin cannot ask, and says so.
    fn can_unlock(&self) -> bool;

    /// Ask the host to have the user unlock the database.
    ///
    /// The call returns at once: the database is usually still locked
    /// when it does, and the caller asks again when it is ready. The
    /// plugin does not wait for the user.
    fn ask_for_the_unlock(&self);

    /// Whether the host can say whether an entry has expired.
    ///
    /// A host that is older than version 11 does not offer it: the
    /// plugin cannot tell an expired entry from a live one, and hides
    /// nothing.
    fn can_read_the_expiry(&self) -> bool;

    /// Whether the entry has expired.
    ///
    /// An entry the database does not hold has not expired: the
    /// plugin is not told that an entry it does not know about is one
    /// it should hide.
    fn has_expired(&self, uuid: &Uuid) -> bool;

    /// Whether the host can say what fields an entry carries.
    ///
    /// A host that is older than version 11 does not offer it: the
    /// plugin cannot ask, and answers with no fields.
    fn can_read_the_fields(&self) -> bool;

    /// The names of the fields an entry carries.
    ///
    /// The names are the standard fields first, in the order the
    /// interface names them, and then the fields the user added, by
    /// name. An entry the database does not hold carries no fields.
    fn field_names(&self, uuid: &Uuid) -> Vec<String>;

    /// Create an entry in a group.
    fn create_entry(&self, group: &str, entry: NewEntry) -> Result<Uuid, Error>;

    /// Create a group.
    fn create_group(&self, path: &str) -> Result<(), Error>;

    /// Tell the user something.
    fn notify(&self, title: &str, body: &str) -> bool;
}

/// Write a field of an entry, and say whether the value of a custom
/// field is protected.
///
/// The choice is the plugin's, and the plugin knows what its values
/// are: a key it shares with a client is a secret, and the list of the
/// hosts the user has allowed is not.
///
/// A host that cannot be told how a value is to be held — one that is
/// older than version 8 — writes the value protected, which is what it
/// would have done with it anyway, and the user is told, because a
/// value they are meant to read is masked.
pub fn write_field(
    database: &dyn Database,
    uuid: &Uuid,
    name: &str,
    value: &str,
    protected: bool,
) -> Result<(), Error> {
    if database.names_the_protection() {
        return database.set_field_with_protection(uuid, name, value, protected);
    }
    if !protected {
        database.notify(
            "KeePassHTTP",
            "This version of keepass-rs cannot write a value in the clear, so the list of \
             the hosts you have allowed and denied is masked. Update keepass-rs to read it.",
        );
    }
    database.set_field(uuid, name, value)
}

/// The database, as a map.
///
/// The map is the plugin's own double: the tests drive the handlers
/// against it, and it answers what it is told.
#[derive(Debug)]
pub struct MapDatabase {
    /// The entries, by their identifier.
    entries: Mutex<BTreeMap<Uuid, MapEntry>>,
    /// The groups that are there.
    groups: Mutex<BTreeSet<String>>,
    /// The identity of the database.
    identity: Mutex<Option<String>>,
    /// Whether a database is open.
    open: Mutex<bool>,
    /// The notifications that were made.
    notifications: Mutex<Vec<(String, String)>>,
    /// Whether the host can be told how a value is to be held.
    names_the_protection: bool,
    /// Whether the host can be asked to have the user unlock the
    /// database.
    can_unlock: bool,
    /// Whether the host can say whether an entry has expired.
    can_read_the_expiry: bool,
    /// Whether the host can say what fields an entry carries.
    can_read_the_fields: bool,
    /// The entries that have expired.
    expired: Mutex<BTreeSet<Uuid>>,
    /// The number of times the user was asked to unlock the database.
    unlocks: Mutex<usize>,
}

/// An entry of the map.
#[derive(Debug, Default)]
struct MapEntry {
    /// The entry's title.
    title: String,
    /// The entry's user name.
    user_name: String,
    /// The entry's password.
    password: String,
    /// The entry's URL.
    url: String,
    /// The entry's notes.
    notes: String,
    /// The fields the entry carries besides the five.
    fields: BTreeMap<String, Field>,
}

impl Default for MapDatabase {
    fn default() -> Self {
        let mut groups = BTreeSet::new();
        // The root group is there from the start, the way it is in a
        // database the application opened.
        groups.insert(String::new());
        Self {
            entries: Mutex::new(BTreeMap::new()),
            groups: Mutex::new(groups),
            identity: Mutex::new(None),
            open: Mutex::new(true),
            notifications: Mutex::new(Vec::new()),
            names_the_protection: true,
            can_unlock: true,
            can_read_the_expiry: true,
            can_read_the_fields: true,
            expired: Mutex::new(BTreeSet::new()),
            unlocks: Mutex::new(0),
        }
    }
}

impl MapDatabase {
    /// The database of the map.
    pub fn new() -> Self {
        Self::default()
    }

    /// A map with no database in it.
    ///
    /// The map is what the plugin serves, and there is a time when
    /// there is none: the application has no database open.
    pub fn closed() -> Self {
        let database = Self::new();
        *database.open.lock().expect("the open") = false;
        database
    }

    /// A map over a host that cannot be told how a value is to be
    /// held.
    ///
    /// A host that is older than version 8 does not offer the choice,
    /// and the tests drive the plugin against one.
    pub fn without_the_protection() -> Self {
        let mut database = Self::new();
        database.names_the_protection = false;
        database
    }

    /// A map over a host that cannot be asked to unlock the database.
    ///
    /// A host that is older than version 11 does not offer the unlock,
    /// and the tests drive the plugin against one.
    pub fn without_the_unlock(mut self) -> Self {
        self.can_unlock = false;
        self
    }

    /// A map over a host that cannot say whether an entry has expired.
    ///
    /// A host that is older than version 11 does not offer the expiry,
    /// and the tests drive the plugin against one.
    pub fn without_the_expiry(mut self) -> Self {
        self.can_read_the_expiry = false;
        self
    }

    /// A map over a host that cannot say what fields an entry carries.
    ///
    /// A host that is older than version 11 does not offer them, and
    /// the tests drive the plugin against one.
    pub fn without_the_fields(mut self) -> Self {
        self.can_read_the_fields = false;
        self
    }

    /// Give the database an identity.
    pub fn with_identity(identity: &str) -> Self {
        let database = Self::new();
        *database.identity.lock().expect("the identity") = Some(identity.to_string());
        database
    }

    /// Add an entry to the map, and its group.
    pub fn add(&self, title: &str, url: &str) -> Uuid {
        let uuid = Uuid::new_v4();
        let mut entries = self.entries.lock().expect("the entries");
        entries.insert(
            uuid,
            MapEntry {
                title: title.to_string(),
                url: url.to_string(),
                ..MapEntry::default()
            },
        );
        uuid
    }

    /// The notifications that were made.
    pub fn notifications(&self) -> Vec<(String, String)> {
        self.notifications
            .lock()
            .expect("the notifications")
            .clone()
    }

    /// The title of an entry.
    pub fn title_of(&self, uuid: &Uuid) -> Option<String> {
        let entries = self.entries.lock().expect("the entries");
        entries.get(uuid).map(|entry| entry.title.clone())
    }

    /// The password of an entry.
    pub fn password_of(&self, uuid: &Uuid) -> Option<String> {
        let entries = self.entries.lock().expect("the entries");
        entries.get(uuid).map(|entry| entry.password.clone())
    }

    /// The number of times the user was asked to unlock the database.
    pub fn unlocks(&self) -> usize {
        *self.unlocks.lock().expect("the unlocks")
    }

    /// Say that the entry has expired.
    ///
    /// The map is the plugin's own double: the tests need an entry
    /// that has expired and one that has not.
    pub fn expire(&self, uuid: &Uuid) {
        self.expired.lock().expect("the expired").insert(*uuid);
    }

    /// Give the entry a field of its own.
    ///
    /// The map is the plugin's own double: the tests need an entry
    /// that carries the fields a user added.
    pub fn add_field(&self, uuid: &Uuid, name: &str, value: &str) {
        let mut entries = self.entries.lock().expect("the entries");
        let Some(entry) = entries.get_mut(uuid) else {
            return;
        };
        entry.fields.insert(
            name.to_string(),
            Field {
                value: value.to_string(),
                protected: false,
            },
        );
    }
}

impl Database for MapDatabase {
    fn is_open(&self) -> bool {
        *self.open.lock().expect("the open")
    }

    fn identity(&self) -> Option<String> {
        self.identity.lock().expect("the identity").clone()
    }

    fn search(&self, query: &str, regular: bool) -> Vec<Uuid> {
        let entries = self.entries.lock().expect("the entries");
        let pattern = regular
            .then(|| {
                regex::RegexBuilder::new(query)
                    .case_insensitive(true)
                    .build()
                    .ok()
            })
            .flatten();
        entries
            .iter()
            .filter(|(_, entry)| {
                let title = &entry.title;
                let url = &entry.url;
                match &pattern {
                    Some(pattern) => pattern.is_match(title) || pattern.is_match(url),
                    None => {
                        title.to_lowercase().contains(&query.to_lowercase())
                            || url.to_lowercase().contains(&query.to_lowercase())
                    }
                }
            })
            .map(|(uuid, _)| *uuid)
            .collect()
    }

    fn field(&self, uuid: &Uuid, name: &str) -> Option<Field> {
        let entries = self.entries.lock().expect("the entries");
        let entry = entries.get(uuid)?;
        match name {
            "Title" => Some(Field {
                value: entry.title.clone(),
                protected: false,
            }),
            "UserName" => Some(Field {
                value: entry.user_name.clone(),
                protected: false,
            }),
            "Password" => Some(Field {
                value: entry.password.clone(),
                protected: true,
            }),
            "URL" => Some(Field {
                value: entry.url.clone(),
                protected: false,
            }),
            "Notes" => Some(Field {
                value: entry.notes.clone(),
                protected: false,
            }),
            other => entry.fields.get(other).cloned(),
        }
    }

    fn set_field(&self, uuid: &Uuid, name: &str, value: &str) -> Result<(), Error> {
        let mut entries = self.entries.lock().expect("the entries");
        let entry = entries.get_mut(uuid).ok_or(Error::NoEntry)?;
        match name {
            "Title" => entry.title = value.to_string(),
            "UserName" => entry.user_name = value.to_string(),
            "Password" => entry.password = value.to_string(),
            "URL" => entry.url = value.to_string(),
            "Notes" => entry.notes = value.to_string(),
            other => {
                entry.fields.insert(
                    other.to_string(),
                    Field {
                        value: value.to_string(),
                        protected: true,
                    },
                );
            }
        }
        Ok(())
    }

    fn set_field_with_protection(
        &self,
        uuid: &Uuid,
        name: &str,
        value: &str,
        protected: bool,
    ) -> Result<(), Error> {
        let mut entries = self.entries.lock().expect("the entries");
        let entry = entries.get_mut(uuid).ok_or(Error::NoEntry)?;
        match name {
            "Title" => entry.title = value.to_string(),
            "UserName" => entry.user_name = value.to_string(),
            "Password" => entry.password = value.to_string(),
            "URL" => entry.url = value.to_string(),
            "Notes" => entry.notes = value.to_string(),
            other => {
                entry.fields.insert(
                    other.to_string(),
                    Field {
                        value: value.to_string(),
                        protected,
                    },
                );
            }
        }
        Ok(())
    }

    fn names_the_protection(&self) -> bool {
        self.names_the_protection
    }

    fn can_unlock(&self) -> bool {
        self.can_unlock
    }

    fn ask_for_the_unlock(&self) {
        if !self.can_unlock {
            return;
        }
        let mut unlocks = self.unlocks.lock().expect("the unlocks");
        *unlocks += 1;
    }

    fn can_read_the_expiry(&self) -> bool {
        self.can_read_the_expiry
    }

    fn has_expired(&self, uuid: &Uuid) -> bool {
        if !self.can_read_the_expiry {
            return false;
        }
        self.expired.lock().expect("the expired").contains(uuid)
    }

    fn can_read_the_fields(&self) -> bool {
        self.can_read_the_fields
    }

    fn field_names(&self, uuid: &Uuid) -> Vec<String> {
        if !self.can_read_the_fields {
            return Vec::new();
        }
        let entries = self.entries.lock().expect("the entries");
        let Some(entry) = entries.get(uuid) else {
            return Vec::new();
        };
        let mut names = STANDARD_FIELDS
            .iter()
            .map(|name| (*name).to_string())
            .collect::<Vec<String>>();
        // The fields the user added are kept by name, and the map
        // keeps them in that order.
        names.extend(entry.fields.keys().cloned());
        names
    }

    fn create_entry(&self, group: &str, entry: NewEntry) -> Result<Uuid, Error> {
        let groups = self.groups.lock().expect("the groups");
        if !groups.contains(group) {
            return Err(Error::NoGroup);
        }
        drop(groups);
        let uuid = Uuid::new_v4();
        let mut entries = self.entries.lock().expect("the entries");
        entries.insert(
            uuid,
            MapEntry {
                title: entry.title,
                user_name: entry.user_name,
                password: entry.password,
                url: entry.url,
                notes: entry.notes,
                fields: BTreeMap::new(),
            },
        );
        Ok(uuid)
    }

    fn create_group(&self, path: &str) -> Result<(), Error> {
        self.groups
            .lock()
            .expect("the groups")
            .insert(path.to_string());
        Ok(())
    }

    fn notify(&self, title: &str, body: &str) -> bool {
        self.notifications
            .lock()
            .expect("the notifications")
            .push((title.to_string(), body.to_string()));
        true
    }
}

/// The entries a request's host might match.
///
/// The plugin looks for the entries of the request's host and of every
/// host above it, and the rule decides which of them match.
pub fn candidates(database: &dyn Database, host: &str) -> Vec<Uuid> {
    let mut found = database.search(host, false);
    // Every host above the one given is looked for, and the entries of
    // every one of them are kept.
    let mut above = parent_host(host);
    while let Some(parent) = above {
        for uuid in database.search(parent, false) {
            if !found.contains(&uuid) {
                found.push(uuid);
            }
        }
        above = parent_host(parent);
    }
    found
}

/// The host above the host given.
///
/// The host of "login.example.com" is "example.com", and the host of
/// "example.com" has none above it.
pub fn parent_host(host: &str) -> Option<&str> {
    let (_, above) = host.split_once('.')?;
    if above.contains('.') {
        Some(above)
    } else {
        None
    }
}

/// Whether the request's host is the entry's host.
///
/// The request's host is the entry's host, or the request's host
/// ends with the entry's host preceded by a dot: a request for
/// "notexample.com" does not find the entry for "example.com".
pub fn matches_host(request_host: &str, entry_host: &str) -> bool {
    if entry_host.is_empty() {
        return false;
    }
    request_host == entry_host
        || request_host
            .strip_suffix(entry_host)
            .is_some_and(|head| head.ends_with('.'))
}

/// The host of a URL.
///
/// The host is what the scheme is followed by, up to the path. The
/// port is part of the host unless it is the default for the scheme,
/// the way the reference treats it. A text that is not a URL is its
/// own host.
pub fn host_of(url: &str) -> String {
    let (scheme, rest) = match url.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None => (None, url),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let authority = match authority.rsplit_once('@') {
        Some((_, host)) => host,
        None => authority,
    };
    match authority.rsplit_once(':') {
        // A port that is not a number is part of the host.
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => {
            if Some(port) == default_port(scheme) {
                host.to_string()
            } else {
                authority.to_string()
            }
        }
        _ => authority.to_string(),
    }
}

/// The default port of a scheme.
fn default_port(scheme: Option<&str>) -> Option<&str> {
    match scheme.map(|scheme| scheme.to_ascii_lowercase()).as_deref() {
        Some("http" | "ws") => Some("80"),
        Some("https" | "wss") => Some("443"),
        _ => None,
    }
}

/// Whether the entry is about the host the request names.
///
/// The entry's URL is the entry's host, and its title is the host
/// too when the title carries a URL of its own.
pub fn entry_matches_host(request_host: &str, title: &str, url: &str) -> bool {
    if matches_host(request_host, &host_of(url)) {
        return true;
    }
    let carries_a_url = ["http://", "https://", "ftp://", "sftp://"]
        .iter()
        .any(|scheme| title.starts_with(scheme));
    carries_a_url && matches_host(request_host, &host_of(title))
}

/// Whether the name can be the name of a key.
///
/// A key's name is the name of a field of the settings entry, and
/// the entry's own fields have their names.
pub fn can_be_a_key_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('\0') && !RESERVED_NAMES.contains(&name)
}

/// The entry the plugin keeps its keys in, found or made.
///
/// The entry is found by its title, with an anchored search, so that
/// a user's entry that merely mentions the title is not found.
///
/// The entry is made here, and this is the only path that makes it:
/// a request that only reads the keys leaves the database alone.
pub fn settings_entry(database: &dyn Database) -> Option<Uuid> {
    if let Some(uuid) = find_settings_entry(database) {
        return Some(uuid);
    }
    let created = database
        .create_entry(
            "",
            NewEntry {
                title: SETTINGS_TITLE.to_string(),
                ..NewEntry::default()
            },
        )
        .ok()?;
    Some(created)
}

/// The entry the plugin keeps its keys in, when it is there.
///
/// Nothing is made: a request that only reads the keys must not write
/// to the open database.
pub fn find_settings_entry(database: &dyn Database) -> Option<Uuid> {
    let found = database.search(&format!("^{SETTINGS_TITLE}$"), true);
    found.into_iter().next()
}

/// The key with the name, when the plugin keeps one.
///
/// The key is kept as the base64 text the client sent, the way the
/// reference keeps it, and it is read back as the bytes the cipher
/// wants.
pub fn key(database: &dyn Database, name: &str) -> Option<crate::crypto::Secret> {
    let entry = find_settings_entry(database)?;
    let field = database.field(&entry, name)?;
    if field.value.is_empty() {
        return None;
    }
    let bytes = crate::crypto::from_base64(&field.value).ok()?;
    Some(crate::crypto::Secret::from_bytes(bytes))
}

/// Keep the key under the name.
///
/// The key is a secret, and it is written protected: the reference
/// writes it protected too (`KeePassHttp/Handlers.cs:616`). The names
/// of the keys are the labels the user gave, and they are written in
/// the clear, so that the user can read which clients have a key.
pub fn keep_key(
    database: &dyn Database,
    name: &str,
    key: &crate::crypto::Secret,
) -> Result<(), Error> {
    if !can_be_a_key_name(name) {
        return Err(Error::Refused);
    }
    let entry = settings_entry(database).ok_or(Error::NoEntry)?;
    let text = crate::crypto::to_base64(key.expose());
    write_field(database, &entry, name, &text, true)?;
    let mut names = key_names(database);
    if !names.iter().any(|known| known == name) {
        names.push(name.to_string());
    }
    write_field(database, &entry, KEY_NAMES, &names.join("\n"), false)
}

/// The names of the keys the plugin keeps.
pub fn key_names(database: &dyn Database) -> Vec<String> {
    let Some(entry) = find_settings_entry(database) else {
        return Vec::new();
    };
    let Some(field) = database.field(&entry, KEY_NAMES) else {
        return Vec::new();
    };
    field
        .value
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

/// Remove every key the plugin keeps.
///
/// The interface cannot remove a field, so the key is written over
/// with nothing. The field was a key's field, and it stays protected:
/// the plugin removes the key, and it does not also change what the
/// field looks like.
pub fn remove_every_key(database: &dyn Database) -> Result<(), Error> {
    // Nothing is made: a database that holds no key holds nothing to
    // remove.
    let Some(entry) = find_settings_entry(database) else {
        return Ok(());
    };
    for name in key_names(database) {
        write_field(database, &entry, &name, "", true)?;
    }
    write_field(database, &entry, KEY_NAMES, "", false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_above_a_host_is_the_host_without_its_first_label() {
        assert_eq!(parent_host("login.example.com"), Some("example.com"));
        assert_eq!(parent_host("a.b.example.com"), Some("b.example.com"));
        assert_eq!(parent_host("example.com"), None);
        assert_eq!(parent_host("localhost"), None);
    }

    #[test]
    fn the_rule_has_a_domain_boundary() {
        assert!(matches_host("example.com", "example.com"));
        assert!(matches_host("login.example.com", "example.com"));
        assert!(!matches_host("notexample.com", "example.com"));
        assert!(!matches_host("example.com", ""));
    }

    #[test]
    fn the_double_reports_the_expiry_it_was_given() {
        let database = MapDatabase::new();
        let uuid = database.add("Expired", "https://expired.invalid");
        let kept = database.add("Kept", "https://kept.invalid");

        assert!(
            !database.has_expired(&uuid),
            "the entry has not expired yet"
        );
        database.expire(&uuid);
        assert!(database.has_expired(&uuid), "the entry has expired");
        assert!(!database.has_expired(&kept), "the other entry has not");
    }

    #[test]
    fn an_entry_the_database_does_not_hold_has_not_expired() {
        let database = MapDatabase::new();
        assert!(
            !database.has_expired(&Uuid::new_v4()),
            "an entry the database does not hold is not one to hide"
        );
    }

    #[test]
    fn a_host_that_cannot_say_which_entries_have_expired_says_nothing() {
        let database = MapDatabase::new().without_the_expiry();
        let uuid = database.add("Expired", "https://expired.invalid");
        database.expire(&uuid);

        assert!(
            !database.has_expired(&uuid),
            "a host that cannot say says nothing"
        );
        assert!(!database.can_read_the_expiry());
    }

    #[test]
    fn the_double_reports_the_fields_it_was_given() {
        let database = MapDatabase::new();
        let uuid = database.add("Entry", "https://example.invalid");
        database.add_field(&uuid, "KPH: TOTP", "123456");

        let names = database.field_names(&uuid);
        assert_eq!(
            names,
            vec![
                "Title".to_string(),
                "UserName".to_string(),
                "Password".to_string(),
                "URL".to_string(),
                "Notes".to_string(),
                "KPH: TOTP".to_string(),
            ],
            "the fields are the standard ones first, and then the ones the user added"
        );
        assert_eq!(
            database.field(&uuid, "KPH: TOTP").map(|field| field.value),
            Some("123456".to_string()),
            "the value is the one it was given"
        );
    }

    #[test]
    fn a_host_that_cannot_say_what_fields_an_entry_carries_says_nothing() {
        let database = MapDatabase::new().without_the_fields();
        let uuid = database.add("Entry", "https://example.invalid");
        database.add_field(&uuid, "KPH: TOTP", "123456");

        assert!(
            database.field_names(&uuid).is_empty(),
            "a host that cannot say says nothing"
        );
        assert!(!database.can_read_the_fields());
    }

    #[test]
    fn the_host_of_a_url_is_the_host() {
        assert_eq!(host_of("https://example.com/login"), "example.com");
        assert_eq!(
            host_of("https://example.com:8443/login"),
            "example.com:8443"
        );
        assert_eq!(host_of("https://example.com:443/login"), "example.com");
        assert_eq!(host_of("http://example.com:80/"), "example.com");
        assert_eq!(host_of("example.com"), "example.com");
        assert_eq!(host_of("https://user@example.com/"), "example.com");
    }

    #[test]
    fn the_entry_matches_the_host_of_its_url() {
        assert!(entry_matches_host(
            "example.com",
            "An Entry",
            "https://example.com/login"
        ));
        assert!(!entry_matches_host(
            "notexample.com",
            "An Entry",
            "https://example.com/login"
        ));
    }

    #[test]
    fn the_entry_matches_the_host_of_its_title() {
        assert!(entry_matches_host("example.com", "https://example.com", ""));
        assert!(!entry_matches_host("example.com", "An Entry", ""));
    }

    #[test]
    fn the_map_holds_what_was_written_to_it() {
        let database = MapDatabase::new();
        let uuid = database.add("An Entry", "https://example.com");

        let field = database.field(&uuid, "Title").expect("the field is there");
        assert_eq!(field.value, "An Entry");

        database
            .set_field(&uuid, "AES Key: demo", "a note")
            .expect("the write works");
        let field = database
            .field(&uuid, "AES Key: demo")
            .expect("the field is there");
        assert_eq!(field.value, "a note");
        assert!(field.protected, "a custom field is protected");
    }

    #[test]
    fn the_map_reports_what_it_does_not_hold_as_absent() {
        let database = MapDatabase::new();
        let uuid = database.add("An Entry", "https://example.com");

        assert!(database.field(&uuid, "No Such Field").is_none());
        assert!(database.field(&Uuid::new_v4(), "Title").is_none());
        assert_eq!(
            database.set_field(&Uuid::new_v4(), "Title", "x"),
            Err(Error::NoEntry)
        );
    }

    #[test]
    fn the_map_searches_the_titles_and_the_urls() {
        let database = MapDatabase::new();
        database.add("GitHub", "https://github.invalid");
        database.add("Another", "https://example.com");

        let found = database.search("git", false);
        assert_eq!(found.len(), 1, "the entry must be found: {found:?}");

        let found = database.search("example.com", false);
        assert_eq!(found.len(), 1, "the entry must be found: {found:?}");
    }

    #[test]
    fn the_map_searches_with_a_regular_expression() {
        let database = MapDatabase::new();
        database.add("GitHub", "https://github.invalid");

        assert_eq!(database.search("^Git.*$", true).len(), 1);
        assert!(database.search("^Nope$", true).is_empty());
    }

    #[test]
    fn a_key_name_that_is_the_entries_own_is_refused() {
        assert!(can_be_a_key_name("PHP"));
        assert!(!can_be_a_key_name("Title"));
        assert!(!can_be_a_key_name("Password"));
        assert!(!can_be_a_key_name(KEY_NAMES));
        assert!(!can_be_a_key_name(""));
        assert!(!can_be_a_key_name("a\0b"));
    }

    #[test]
    fn the_settings_entry_is_found_by_its_title() {
        let database = MapDatabase::new();
        let settings = database.add(SETTINGS_TITLE, "");
        // An entry that merely mentions the title is not the settings
        // entry.
        database.add("My KeePassHttp Settings", "");

        assert_eq!(settings_entry(&database), Some(settings));
    }

    #[test]
    fn the_key_is_protected_and_the_names_are_not() {
        // The key is a secret, and the reference writes it protected
        // (`KeePassHttp/Handlers.cs:616`). The names are the labels
        // the user gave, and the user is meant to read them.
        let database = MapDatabase::new();
        let entry = database.add(SETTINGS_TITLE, "");
        let key = crate::crypto::Secret::from_bytes(b"a key".to_vec());

        keep_key(&database, "PHP", &key).expect("the key is kept");

        let field = database.field(&entry, "PHP").expect("the key is there");
        assert!(field.protected, "the key must be protected: {field:?}");

        let names = database
            .field(&entry, KEY_NAMES)
            .expect("the names are there");
        assert!(
            !names.protected,
            "the names must be in the clear, so that the user can read them: {names:?}"
        );
        assert_eq!(names.value, "PHP");
    }

    #[test]
    fn a_removed_key_is_protected_and_holds_nothing() {
        // The interface cannot remove a field, so the key is written
        // over with nothing. The field was a key's field, and it stays
        // protected.
        let database = MapDatabase::new();
        let entry = database.add(SETTINGS_TITLE, "");
        let key = crate::crypto::Secret::from_bytes(b"a key".to_vec());
        keep_key(&database, "PHP", &key).expect("the key is kept");

        remove_every_key(&database).expect("the keys are removed");

        let field = database.field(&entry, "PHP").expect("the field is there");
        assert!(
            field.protected,
            "the field of a removed key must stay protected: {field:?}"
        );
        assert!(field.value.is_empty(), "the field must hold nothing");
        assert!(key_names(&database).is_empty(), "no key must be left");
    }

    #[test]
    fn a_host_that_cannot_be_told_holds_the_value_protected() {
        // A host that is older than version 8 writes the value
        // protected, whatever the plugin says, and the user is told
        // when a value they are meant to read is masked.
        let database = MapDatabase::without_the_protection();
        let uuid = database.add("An Entry", "https://example.com");

        write_field(&database, &uuid, "Allow", "example.com", false).expect("the write works");

        let field = database.field(&uuid, "Allow").expect("the field is there");
        assert!(field.protected, "the value must be protected: {field:?}");
        assert_eq!(field.value, "example.com");

        let notifications = database.notifications();
        assert_eq!(notifications.len(), 1, "the user must be told");
        assert!(
            notifications[0].1.contains("keepass-rs"),
            "the user must be told what to do: {notifications:?}"
        );
    }

    #[test]
    fn a_host_that_cannot_be_told_is_not_told_about_a_secret() {
        // A value the plugin means to be protected is masked on such a
        // host anyway, and there is nothing to tell the user about.
        let database = MapDatabase::without_the_protection();
        let uuid = database.add("An Entry", "https://example.com");

        write_field(&database, &uuid, "AES Key: demo", "a key", true).expect("the write works");

        let field = database
            .field(&uuid, "AES Key: demo")
            .expect("the field is there");
        assert!(field.protected, "the value must be protected: {field:?}");
        assert!(
            database.notifications().is_empty(),
            "the user must not be told about a secret"
        );
    }

    #[test]
    fn a_host_that_can_be_told_is_not_told_anything() {
        let database = MapDatabase::new();
        let uuid = database.add("An Entry", "https://example.com");

        write_field(&database, &uuid, "Allow", "example.com", false).expect("the write works");

        let field = database.field(&uuid, "Allow").expect("the field is there");
        assert!(
            !field.protected,
            "the value must be in the clear: {field:?}"
        );
        assert!(
            database.notifications().is_empty(),
            "the user must not be told anything"
        );
    }
}
