//! What the host can do.
//!
//! The host's interface names a capability by its version: a plugin
//! built against an interface that names a capability finds it absent
//! on an interface that does not. The plugin keeps what the host can
//! do in one place, so that the options it offers the user and the
//! handlers it runs agree on it — an option the host cannot carry is
//! neither offered nor acted on.

/// The interface version that names the unlock, the expiry and the
/// entry's fields.
///
/// The three were named together, in the host's table, and a host of
/// an earlier version has none of them.
pub const CAPABILITIES_VERSION: u32 = 11;

/// What the host can do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// The host can be asked to have the user unlock the database.
    pub unlock: bool,
    /// The host can say whether an entry has expired.
    pub expiry: bool,
    /// The host can say what fields an entry carries.
    pub fields: bool,
}

impl Capabilities {
    /// The capabilities the host's interface version names.
    ///
    /// The version is what names a capability: the host's table has a
    /// slot for each of them, and the slot is there from the version
    /// that named it on.
    pub fn read(version: u32) -> Self {
        let named = version >= CAPABILITIES_VERSION;
        Self {
            unlock: named,
            expiry: named,
            fields: named,
        }
    }

    /// The capabilities of a host that names none of them.
    pub fn none() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_that_names_the_capabilities_has_them() {
        let capabilities = Capabilities::read(CAPABILITIES_VERSION);
        assert!(capabilities.unlock);
        assert!(capabilities.expiry);
        assert!(capabilities.fields);
    }

    #[test]
    fn a_host_of_an_earlier_version_has_none_of_them() {
        let capabilities = Capabilities::read(CAPABILITIES_VERSION - 1);
        assert!(!capabilities.unlock);
        assert!(!capabilities.expiry);
        assert!(!capabilities.fields);
    }
}
