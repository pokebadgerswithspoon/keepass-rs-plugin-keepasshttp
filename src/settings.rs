//! The plugin's own options, kept by the host.
//!
//! The options live in the application's configuration file, under the
//! plugin's own name, so that no other plugin can reach them. An
//! option that was never set has the default the reference plugin
//! uses.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// The port the plugin listens on, unless the user chose another.
pub const DEFAULT_PORT: u16 = 19455;

/// The settings the plugin keeps.
pub trait Settings: Send + Sync {
    /// The value of a setting, when it is set.
    fn get(&self, key: &str) -> Option<String>;

    /// Keep a setting.
    fn set(&self, key: &str, value: &str) -> bool;
}

/// The plugin's own options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// The port the plugin listens on.
    pub port: u16,
    /// Whether the plugin answers only with the entries whose scheme
    /// is the scheme of the URL it was asked for.
    pub match_schemes: bool,
    /// Whether the plugin answers only with the entries that match the
    /// URL best.
    pub best_matches_only: bool,
    /// Whether the plugin always hands a credential over, without
    /// asking the user.
    pub always_allow_access: bool,
    /// Whether the plugin always replaces a password, without asking
    /// the user.
    pub always_allow_updates: bool,
    /// Whether the plugin tells the user when a credential has been
    /// handed over.
    pub notify_on_handover: bool,
    /// Whether the plugin sorts the entries it answers with by the
    /// user name rather than by the title.
    pub sort_by_user_name: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            match_schemes: false,
            best_matches_only: false,
            always_allow_access: false,
            always_allow_updates: false,
            notify_on_handover: true,
            sort_by_user_name: true,
        }
    }
}

/// The setting the port is kept under.
const PORT: &str = "port";
/// The setting the scheme matching is kept under.
const MATCH_SCHEMES: &str = "match-schemes";
/// The setting the best matches are kept under.
const BEST_MATCHES_ONLY: &str = "best-matches-only";
/// The setting the always allowed access is kept under.
const ALWAYS_ALLOW_ACCESS: &str = "always-allow-access";
/// The setting the always allowed updates are kept under.
const ALWAYS_ALLOW_UPDATES: &str = "always-allow-updates";
/// The setting the notification is kept under.
const NOTIFY_ON_HANDOVER: &str = "notify-on-handover";
/// The setting the sorting is kept under.
const SORT_BY_USER_NAME: &str = "sort-by-user-name";

impl Options {
    /// The options the host keeps.
    ///
    /// An option that was not set has the default the reference
    /// plugin uses.
    pub fn read(settings: &dyn Settings) -> Self {
        let mut options = Options::default();
        if let Some(port) = settings.get(PORT).and_then(|port| port.parse().ok()) {
            options.port = port;
        }
        if let Some(value) = settings.get(MATCH_SCHEMES) {
            options.match_schemes = value == "true";
        }
        if let Some(value) = settings.get(BEST_MATCHES_ONLY) {
            options.best_matches_only = value == "true";
        }
        if let Some(value) = settings.get(ALWAYS_ALLOW_ACCESS) {
            options.always_allow_access = value == "true";
        }
        if let Some(value) = settings.get(ALWAYS_ALLOW_UPDATES) {
            options.always_allow_updates = value == "true";
        }
        if let Some(value) = settings.get(NOTIFY_ON_HANDOVER) {
            options.notify_on_handover = value == "true";
        }
        if let Some(value) = settings.get(SORT_BY_USER_NAME) {
            options.sort_by_user_name = value == "true";
        }
        options
    }

    /// Keep the options in the host.
    ///
    /// The plugin keeps only the options that were changed: an option
    /// that is at its default is left as the host has it.
    pub fn write(&self, settings: &dyn Settings) {
        let defaults = Options::default();
        if self.port != defaults.port {
            settings.set(PORT, &self.port.to_string());
        }
        if self.match_schemes != defaults.match_schemes {
            settings.set(MATCH_SCHEMES, &self.match_schemes.to_string());
        }
        if self.best_matches_only != defaults.best_matches_only {
            settings.set(BEST_MATCHES_ONLY, &self.best_matches_only.to_string());
        }
        if self.always_allow_access != defaults.always_allow_access {
            settings.set(ALWAYS_ALLOW_ACCESS, &self.always_allow_access.to_string());
        }
        if self.always_allow_updates != defaults.always_allow_updates {
            settings.set(ALWAYS_ALLOW_UPDATES, &self.always_allow_updates.to_string());
        }
        if self.notify_on_handover != defaults.notify_on_handover {
            settings.set(NOTIFY_ON_HANDOVER, &self.notify_on_handover.to_string());
        }
        if self.sort_by_user_name != defaults.sort_by_user_name {
            settings.set(SORT_BY_USER_NAME, &self.sort_by_user_name.to_string());
        }
    }

    /// The options as the user sees them in the options dialog.
    pub fn as_fields(&self) -> Vec<(String, String, bool)> {
        vec![
            (PORT.to_string(), self.port.to_string(), false),
            (
                MATCH_SCHEMES.to_string(),
                self.match_schemes.to_string(),
                true,
            ),
            (
                BEST_MATCHES_ONLY.to_string(),
                self.best_matches_only.to_string(),
                true,
            ),
            (
                ALWAYS_ALLOW_ACCESS.to_string(),
                self.always_allow_access.to_string(),
                true,
            ),
            (
                ALWAYS_ALLOW_UPDATES.to_string(),
                self.always_allow_updates.to_string(),
                true,
            ),
            (
                NOTIFY_ON_HANDOVER.to_string(),
                self.notify_on_handover.to_string(),
                true,
            ),
            (
                SORT_BY_USER_NAME.to_string(),
                self.sort_by_user_name.to_string(),
                true,
            ),
        ]
    }

    /// The options the user chose in the options dialog.
    pub fn from_fields(fields: &[(String, String)]) -> Option<Self> {
        let mut options = Options::default();
        for (name, value) in fields {
            match name.as_str() {
                PORT => options.port = value.parse().ok()?,
                MATCH_SCHEMES => options.match_schemes = value == "true",
                BEST_MATCHES_ONLY => options.best_matches_only = value == "true",
                ALWAYS_ALLOW_ACCESS => options.always_allow_access = value == "true",
                ALWAYS_ALLOW_UPDATES => options.always_allow_updates = value == "true",
                NOTIFY_ON_HANDOVER => options.notify_on_handover = value == "true",
                SORT_BY_USER_NAME => options.sort_by_user_name = value == "true",
                _ => {}
            }
        }
        Some(options)
    }
}

/// The settings, as a map.
///
/// The map is the plugin's own double: the tests drive the options
/// against it, and it answers what it is told.
#[derive(Debug, Default)]
pub struct MapSettings {
    /// The settings that are set.
    values: Mutex<BTreeMap<String, String>>,
}

impl MapSettings {
    /// The settings of the map.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Settings for MapSettings {
    fn get(&self, key: &str) -> Option<String> {
        self.values.lock().expect("the settings").get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> bool {
        self.values
            .lock()
            .expect("the settings")
            .insert(key.to_string(), value.to_string());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_that_was_written_reads_back() {
        let settings = MapSettings::new();
        let options = Options {
            port: 19456,
            match_schemes: true,
            ..Options::default()
        };
        options.write(&settings);

        let read = Options::read(&settings);
        assert_eq!(read.port, 19456);
        assert!(read.match_schemes);
    }

    #[test]
    fn an_option_that_was_not_written_has_its_default() {
        let settings = MapSettings::new();
        let options = Options::read(&settings);

        assert_eq!(options.port, DEFAULT_PORT);
        assert!(!options.match_schemes);
        assert!(!options.best_matches_only);
        assert!(!options.always_allow_access);
        assert!(!options.always_allow_updates);
        assert!(options.notify_on_handover);
        assert!(options.sort_by_user_name);
    }

    #[test]
    fn the_options_the_user_chose_are_the_options() {
        let options = Options::from_fields(&[
            ("port".into(), "19456".into()),
            ("match-schemes".into(), "true".into()),
            ("sort-by-user-name".into(), "false".into()),
        ])
        .expect("the options are read");

        assert_eq!(options.port, 19456);
        assert!(options.match_schemes);
        assert!(!options.sort_by_user_name);
        assert!(options.notify_on_handover, "the rest keep their defaults");
    }
}
