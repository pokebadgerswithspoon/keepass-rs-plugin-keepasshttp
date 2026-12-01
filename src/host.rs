//! The seams over the host's table.
//!
//! This is the only module that knows the interface exists: the
//! plugin's own traits are implemented here over the table the host
//! gave the plugin, and nowhere else.

use std::sync::Arc;

use keepass_plugin_api::{Dialog, NewEntry as HostNewEntry, Outcome, OwnedHostApi};
use uuid::Uuid;

use crate::database::{Database, Error, Field, NewEntry};
use crate::settings::Settings;
use crate::user::{Answer, Asker, User};

/// The database, over the host's table.
pub struct HostDatabase {
    /// The host's table.
    api: Arc<OwnedHostApi>,
}

impl HostDatabase {
    /// The database over the table the host gave the plugin.
    pub fn new(api: Arc<OwnedHostApi>) -> Self {
        Self { api }
    }
}

impl Database for HostDatabase {
    fn is_open(&self) -> bool {
        self.api.api().database_is_open()
    }

    fn identity(&self) -> Option<String> {
        self.api.api().database_identity()
    }

    fn search(&self, query: &str, regular: bool) -> Vec<Uuid> {
        self.api
            .api()
            .search(query, regular)
            .unwrap_or_default()
            .iter()
            .filter_map(|uuid| Uuid::parse_str(uuid).ok())
            .collect()
    }

    fn field(&self, uuid: &Uuid, name: &str) -> Option<Field> {
        let value = self.api.api().entry_field(&uuid.to_string(), name).ok()?;
        Some(Field {
            value: value.value,
            protected: value.protected,
        })
    }

    fn set_field(&self, uuid: &Uuid, name: &str, value: &str) -> Result<(), Error> {
        self.api
            .api()
            .entry_set_field(&uuid.to_string(), name, value)
            .map_err(|_| Error::Refused)
    }

    fn set_field_with_protection(
        &self,
        uuid: &Uuid,
        name: &str,
        value: &str,
        protected: bool,
    ) -> Result<(), Error> {
        self.api
            .api()
            .entry_set_field_with_protection(&uuid.to_string(), name, value, protected)
            .map_err(|_| Error::Refused)
    }

    fn names_the_protection(&self) -> bool {
        // The capability that names the protection is version 8's. A
        // host that is older does not offer it.
        self.api.api().abi_version() >= 8
    }

    fn create_entry(&self, group: &str, entry: NewEntry) -> Result<Uuid, Error> {
        let created = self
            .api
            .api()
            .create_entry(
                group,
                &HostNewEntry {
                    title: entry.title,
                    user_name: entry.user_name,
                    password: entry.password,
                    url: entry.url,
                    notes: entry.notes,
                },
            )
            .map_err(|_| Error::Refused)?;
        Uuid::parse_str(&created).map_err(|_| Error::Refused)
    }

    fn create_group(&self, path: &str) -> Result<(), Error> {
        self.api
            .api()
            .create_group(path)
            .map_err(|_| Error::Refused)
    }

    fn notify(&self, title: &str, body: &str) -> bool {
        self.api.api().notify(title, body)
    }
}

/// The settings, over the host's table.
///
/// The settings live in the application's configuration file, under the
/// plugin's own name, so that no other plugin can reach them.
pub struct HostSettings {
    /// The host's table.
    api: Arc<OwnedHostApi>,
}

impl HostSettings {
    /// The settings over the table the host gave the plugin.
    pub fn new(api: Arc<OwnedHostApi>) -> Self {
        Self { api }
    }
}

impl Settings for HostSettings {
    fn get(&self, key: &str) -> Option<String> {
        self.api.api().setting_get(key)
    }

    fn set(&self, key: &str, value: &str) -> bool {
        self.api.api().setting_set(key, value)
    }
}

/// The user, over the host's table.
///
/// The ask returns at once and the answer comes back through the
/// plugin's own table, on the application's thread.
pub struct HostUser {
    /// The question that is outstanding.
    asker: Asker,
    /// The host's table.
    api: Arc<OwnedHostApi>,
}

impl HostUser {
    /// The user over the table the host gave the plugin.
    pub fn new(api: Arc<OwnedHostApi>) -> Self {
        Self {
            asker: Asker::new(),
            api,
        }
    }

    /// Give up the wait for an answer.
    ///
    /// The plugin is dropped on the application's thread, and the
    /// answer can only be delivered by that thread: a wait that does
    /// not end on its own is a deadlock.
    pub fn stop(&self) {
        self.asker.stop();
    }

    /// The answer the user gave.
    ///
    /// The answer arrives on the application's thread, and goes to the
    /// question that is waiting for it.
    pub fn answer(&self, outcome: Outcome, values: Vec<String>) {
        self.asker.answer(outcome == Outcome::Accepted, values);
    }

    /// Whether a question is outstanding.
    pub fn has_a_question_outstanding(&self) -> bool {
        self.asker.has_a_question_outstanding()
    }
}

impl User for HostUser {
    fn ask(&self, dialog: &Dialog) -> Option<Answer> {
        let api = self.api.clone();
        self.asker.ask(move || api.api().show_dialog(dialog))
    }

    fn ask_without_waiting(&self, dialog: &Dialog) -> bool {
        let api = self.api.clone();
        self.asker
            .ask_without_waiting(move || api.api().show_dialog(dialog))
    }
}
