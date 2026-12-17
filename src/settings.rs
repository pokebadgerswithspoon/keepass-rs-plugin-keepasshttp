//! The plugin's own options, kept by the host.
//!
//! The options live in the application's configuration file, under the
//! plugin's own name, so that no other plugin can reach them. An
//! option that was never set has the default the reference plugin
//! uses.

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::capabilities::Capabilities;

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
    /// Whether the plugin asks the host to have the user unlock the
    /// database whenever a request arrives while it is closed.
    ///
    /// The option is the reference's, and it is off by default: a
    /// client that asks for the unlock asks for it by itself.
    ///
    /// The option needs the host's version 11, which is the version
    /// that names the unlock. A host that is older is not asked, and
    /// the option is neither offered nor acted on.
    pub unlock_database_request: bool,
    /// Whether the plugin hides the entries that have expired.
    ///
    /// The option is the reference's, and it is off by default: an
    /// expired entry is answered with unless the user says otherwise.
    ///
    /// The option needs the host's version 11, which is the version
    /// that names the expiry. A host that is older cannot say which
    /// entries have expired, so the option is neither offered nor
    /// acted on.
    pub hide_expired: bool,
    /// Whether the plugin answers with the fields an entry carries of
    /// its own.
    ///
    /// The option is the reference's, and it is off by default: a
    /// field of an entry is not handed over unless the user says so.
    ///
    /// The option needs the host's version 11, which is the version
    /// that names the fields of an entry. A host that is older cannot
    /// say what fields an entry carries, so the option is neither
    /// offered nor acted on.
    pub return_string_fields: bool,
    /// Whether the plugin answers only with the fields whose name
    /// begins with `KPH: `.
    ///
    /// The option is the reference's, and it is on by default: a
    /// field is answered with only when the user has named it that
    /// way.
    pub return_string_fields_with_kph_only: bool,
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
            unlock_database_request: false,
            hide_expired: false,
            return_string_fields: false,
            return_string_fields_with_kph_only: true,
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
/// The setting the unlock is kept under.
const UNLOCK_DATABASE_REQUEST: &str = "unlock-database-request";
/// The setting the hiding of the expired entries is kept under.
const HIDE_EXPIRED: &str = "hide-expired";
/// The setting the answering with the fields of an entry is kept
/// under.
const RETURN_STRING_FIELDS: &str = "return-string-fields";
/// The setting the narrowing of the fields of an entry is kept under.
const RETURN_STRING_FIELDS_WITH_KPH_ONLY: &str = "return-string-fields-with-kph-only";

impl Options {
    /// The options the host keeps.
    ///
    /// An option that was not set has the default the reference
    /// plugin uses.
    ///
    /// An option the host cannot carry is not read: the host has no
    /// way to do what the option asks for, so the option is off
    /// whatever the settings say.
    pub fn read(settings: &dyn Settings, capabilities: &Capabilities) -> Self {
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
        if capabilities.unlock {
            if let Some(value) = settings.get(UNLOCK_DATABASE_REQUEST) {
                options.unlock_database_request = value == "true";
            }
        }
        if capabilities.expiry {
            if let Some(value) = settings.get(HIDE_EXPIRED) {
                options.hide_expired = value == "true";
            }
        }
        if capabilities.fields {
            if let Some(value) = settings.get(RETURN_STRING_FIELDS) {
                options.return_string_fields = value == "true";
            }
            if let Some(value) = settings.get(RETURN_STRING_FIELDS_WITH_KPH_ONLY) {
                options.return_string_fields_with_kph_only = value == "true";
            }
        }
        options
    }

    /// Keep the options in the host.
    ///
    /// The plugin keeps only the options that were changed: an option
    /// that is at its default is left as the host has it.
    ///
    /// An option the host cannot carry is not written: the user was
    /// never offered it.
    pub fn write(&self, settings: &dyn Settings, capabilities: &Capabilities) {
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
        if capabilities.unlock && self.unlock_database_request != defaults.unlock_database_request {
            settings.set(
                UNLOCK_DATABASE_REQUEST,
                &self.unlock_database_request.to_string(),
            );
        }
        if capabilities.expiry && self.hide_expired != defaults.hide_expired {
            settings.set(HIDE_EXPIRED, &self.hide_expired.to_string());
        }
        if capabilities.fields {
            if self.return_string_fields != defaults.return_string_fields {
                settings.set(RETURN_STRING_FIELDS, &self.return_string_fields.to_string());
            }
            if self.return_string_fields_with_kph_only
                != defaults.return_string_fields_with_kph_only
            {
                settings.set(
                    RETURN_STRING_FIELDS_WITH_KPH_ONLY,
                    &self.return_string_fields_with_kph_only.to_string(),
                );
            }
        }
    }

    /// The options as the user sees them in the options dialog.
    ///
    /// An option the host cannot carry is not offered: the user would
    /// be choosing something the plugin cannot do.
    pub fn as_fields(&self, capabilities: &Capabilities) -> Vec<(String, String, bool)> {
        let mut fields = vec![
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
        ];
        if capabilities.unlock {
            fields.push((
                UNLOCK_DATABASE_REQUEST.to_string(),
                self.unlock_database_request.to_string(),
                true,
            ));
        }
        if capabilities.expiry {
            fields.push((
                HIDE_EXPIRED.to_string(),
                self.hide_expired.to_string(),
                true,
            ));
        }
        if capabilities.fields {
            fields.push((
                RETURN_STRING_FIELDS.to_string(),
                self.return_string_fields.to_string(),
                true,
            ));
            fields.push((
                RETURN_STRING_FIELDS_WITH_KPH_ONLY.to_string(),
                self.return_string_fields_with_kph_only.to_string(),
                true,
            ));
        }
        fields
    }

    /// The options the user chose in the options dialog.
    ///
    /// An option the host cannot carry is not read: the dialog never
    /// offered it.
    pub fn from_fields(fields: &[(String, String)], capabilities: &Capabilities) -> Option<Self> {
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
                UNLOCK_DATABASE_REQUEST if capabilities.unlock => {
                    options.unlock_database_request = value == "true"
                }
                HIDE_EXPIRED if capabilities.expiry => options.hide_expired = value == "true",
                RETURN_STRING_FIELDS if capabilities.fields => {
                    options.return_string_fields = value == "true"
                }
                RETURN_STRING_FIELDS_WITH_KPH_ONLY if capabilities.fields => {
                    options.return_string_fields_with_kph_only = value == "true"
                }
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

    /// The capabilities of a host that names them.
    fn everything() -> Capabilities {
        Capabilities::read(crate::capabilities::CAPABILITIES_VERSION)
    }

    #[test]
    fn an_option_that_was_written_reads_back() {
        let settings = MapSettings::new();
        let options = Options {
            port: 19456,
            match_schemes: true,
            ..Options::default()
        };
        options.write(&settings, &everything());

        let read = Options::read(&settings, &everything());
        assert_eq!(read.port, 19456);
        assert!(read.match_schemes);
    }

    #[test]
    fn an_option_that_was_not_written_has_its_default() {
        let settings = MapSettings::new();
        let options = Options::read(&settings, &everything());

        assert_eq!(options.port, DEFAULT_PORT);
        assert!(!options.match_schemes);
        assert!(!options.best_matches_only);
        assert!(!options.always_allow_access);
        assert!(!options.always_allow_updates);
        assert!(options.notify_on_handover);
        assert!(options.sort_by_user_name);
        assert!(!options.unlock_database_request);
    }

    #[test]
    fn the_options_the_user_chose_are_the_options() {
        let options = Options::from_fields(
            &[
                ("port".into(), "19456".into()),
                ("match-schemes".into(), "true".into()),
                ("sort-by-user-name".into(), "false".into()),
            ],
            &everything(),
        )
        .expect("the options are read");

        assert_eq!(options.port, 19456);
        assert!(options.match_schemes);
        assert!(!options.sort_by_user_name);
        assert!(options.notify_on_handover, "the rest keep their defaults");
    }

    #[test]
    fn an_option_a_host_cannot_carry_is_not_offered() {
        let options = Options::default();
        let fields = options.as_fields(&Capabilities::none());

        assert!(
            !fields
                .iter()
                .any(|(name, _, _)| name == UNLOCK_DATABASE_REQUEST),
            "the option is not offered: {fields:?}"
        );
    }

    #[test]
    fn an_option_a_host_can_carry_is_offered() {
        let options = Options::default();
        let fields = options.as_fields(&everything());

        assert!(
            fields
                .iter()
                .any(|(name, _, _)| name == UNLOCK_DATABASE_REQUEST),
            "the option is offered: {fields:?}"
        );
    }

    #[test]
    fn an_option_a_host_cannot_carry_is_not_read() {
        let settings = MapSettings::new();
        settings.set(UNLOCK_DATABASE_REQUEST, "true");
        let options = Options::read(&settings, &Capabilities::none());

        assert!(
            !options.unlock_database_request,
            "an option the host cannot carry is off"
        );
    }

    #[test]
    fn the_option_that_hides_the_expired_entries_is_offered_by_a_host_that_can_say() {
        let options = Options::default();
        let fields = options.as_fields(&everything());

        assert!(
            fields.iter().any(|(name, _, _)| name == HIDE_EXPIRED),
            "the option is offered: {fields:?}"
        );
    }

    #[test]
    fn the_option_that_hides_the_expired_entries_is_not_offered_by_a_host_that_cannot_say() {
        let options = Options::default();
        let fields = options.as_fields(&Capabilities::none());

        assert!(
            !fields.iter().any(|(name, _, _)| name == HIDE_EXPIRED),
            "the option is not offered: {fields:?}"
        );
    }

    #[test]
    fn the_option_that_hides_the_expired_entries_is_not_read_by_a_host_that_cannot_say() {
        let settings = MapSettings::new();
        settings.set(HIDE_EXPIRED, "true");
        let options = Options::read(&settings, &Capabilities::none());

        assert!(
            !options.hide_expired,
            "an option the host cannot carry is off"
        );
    }

    #[test]
    fn the_options_that_answer_with_the_fields_are_offered_by_a_host_that_can_say() {
        let options = Options::default();
        let fields = options.as_fields(&everything());

        assert!(
            fields
                .iter()
                .any(|(name, _, _)| name == RETURN_STRING_FIELDS),
            "the option is offered: {fields:?}"
        );
        assert!(
            fields
                .iter()
                .any(|(name, _, _)| name == RETURN_STRING_FIELDS_WITH_KPH_ONLY),
            "the option is offered: {fields:?}"
        );
    }

    #[test]
    fn the_options_that_answer_with_the_fields_are_not_offered_by_a_host_that_cannot_say() {
        let options = Options::default();
        let fields = options.as_fields(&Capabilities::none());

        assert!(
            !fields
                .iter()
                .any(|(name, _, _)| name == RETURN_STRING_FIELDS),
            "the option is not offered: {fields:?}"
        );
        assert!(
            !fields
                .iter()
                .any(|(name, _, _)| name == RETURN_STRING_FIELDS_WITH_KPH_ONLY),
            "the option is not offered: {fields:?}"
        );
    }

    #[test]
    fn the_options_that_answer_with_the_fields_have_the_reference_defaults() {
        let options = Options::default();

        assert!(
            !options.return_string_fields,
            "the answer carries no fields until the user says so"
        );
        assert!(
            options.return_string_fields_with_kph_only,
            "the fields are narrowed until the user says otherwise"
        );
    }

    #[test]
    fn the_options_that_answer_with_the_fields_are_not_read_by_a_host_that_cannot_say() {
        let settings = MapSettings::new();
        settings.set(RETURN_STRING_FIELDS, "true");
        settings.set(RETURN_STRING_FIELDS_WITH_KPH_ONLY, "false");
        let options = Options::read(&settings, &Capabilities::none());

        assert!(
            !options.return_string_fields,
            "an option the host cannot carry is off"
        );
        assert!(
            options.return_string_fields_with_kph_only,
            "the narrowing keeps its default"
        );
    }
}
