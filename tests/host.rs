//! The seams over the host's table.
//!
//! The host's table is reached through the interface's own state: a
//! `HostContext` over a host that answers what it is told, and the
//! handle the plugin is given. No `unsafe` is written here — the
//! boundary's is inside the interface crate.

use std::ffi::c_void;
use std::sync::{Arc, Mutex};

use keepass_plugin_api::{
    host_api_vtable, host_vtable, Dialog, FieldValue, HostApiProvider, HostContext, HostHandle,
    NewEntry, Status,
};
use keepass_plugin_api::{Menu, Plugin, PluginContributions};
use keepass_rs_plugin_keepasshttp::database::{write_field, Database, NewEntry as PluginNewEntry};
use keepass_rs_plugin_keepasshttp::host::{HostDatabase, HostSettings};
use keepass_rs_plugin_keepasshttp::settings::Settings;
use keepass_rs_plugin_keepasshttp::KeepassHttp;
use uuid::Uuid;

/// The calls the host was asked for.
#[derive(Debug, Default)]
struct Calls {
    /// The calls, in the order they were made.
    calls: Mutex<Vec<String>>,
}

/// A host that answers what it is told.
#[derive(Default)]
struct StubHost {
    /// The calls it was asked for.
    calls: Calls,
}

impl StubHost {
    /// The calls the host was asked for.
    fn calls(&self) -> Vec<String> {
        self.calls.calls.lock().expect("the calls").clone()
    }

    /// Record a call.
    fn record(&self, call: &str) {
        self.calls
            .calls
            .lock()
            .expect("the calls")
            .push(call.to_string());
    }
}

impl HostApiProvider for StubHost {
    fn database_is_open(&self) -> bool {
        self.record("database_is_open");
        true
    }

    fn search(&self, query: &str, regular: bool) -> Vec<String> {
        self.record(&format!("search {query} {regular}"));
        vec![Uuid::from_bytes([1u8; 16]).to_string()]
    }

    fn entry_field(&self, uuid: &str, field: &str) -> Result<FieldValue, Status> {
        self.record(&format!("entry_field {uuid} {field}"));
        Ok(FieldValue {
            value: "the value".to_string(),
            protected: false,
        })
    }

    fn entry_set_field(&self, uuid: &str, field: &str, value: &str) -> Result<(), Status> {
        self.record(&format!("entry_set_field {uuid} {field} {value}"));
        Ok(())
    }

    fn entry_set_field_with_protection(
        &self,
        uuid: &str,
        field: &str,
        value: &str,
        protected: bool,
    ) -> Result<(), Status> {
        self.record(&format!(
            "entry_set_field_with_protection {uuid} {field} {value} {protected}"
        ));
        Ok(())
    }

    fn entry_group_path(&self, uuid: &str) -> Result<String, Status> {
        self.record(&format!("entry_group_path {uuid}"));
        Ok("Work".to_string())
    }

    fn create_entry(&self, group_path: &str, entry: NewEntry) -> Result<String, Status> {
        self.record(&format!("create_entry {group_path} {}", entry.title));
        Ok(Uuid::from_bytes([2u8; 16]).to_string())
    }

    fn setting_get(&self, plugin: &str, key: &str) -> Option<String> {
        self.record(&format!("setting_get {plugin} {key}"));
        match key {
            // The port the operating system picks, so that the test
            // does not take a port of its own.
            "port" => Some("0".to_string()),
            _ => Some("false".to_string()),
        }
    }

    fn setting_set(&self, plugin: &str, key: &str, value: &str) -> bool {
        self.record(&format!("setting_set {plugin} {key} {value}"));
        true
    }

    fn copy_to_clipboard(&self, value: &str) -> bool {
        self.record(&format!("copy_to_clipboard {value}"));
        true
    }

    fn show_dialog(&self, plugin: &str, dialog: &Dialog) -> bool {
        self.record(&format!("show_dialog {plugin} {}", dialog.title));
        false
    }

    fn database_identity(&self) -> Option<String> {
        self.record("database_identity");
        Some(Uuid::from_bytes([3u8; 16]).to_string())
    }

    fn create_group(&self, path: &str) -> Result<(), Status> {
        self.record(&format!("create_group {path}"));
        Ok(())
    }

    fn notify(&self, title: &str, body: &str) -> bool {
        self.record(&format!("notify {title} {body}"));
        true
    }
}

/// The host's table, over a host that answers what it is told.
///
/// The context is kept alive for as long as the table is used: the
/// table points at it.
fn the_table(host: Arc<StubHost>) -> (Box<HostContext>, keepass_plugin_api::OwnedHostApi) {
    let mut context = Box::new(HostContext::new(
        host,
        "keepasshttp",
        "2.0.0",
        "/tmp/keepass-rs",
    ));
    let handle = HostHandle {
        state: context.as_mut() as *mut HostContext as *mut c_void,
        vtable: host_vtable(),
        api: host_api_vtable(),
    };
    let api = handle
        .host()
        .owned_api()
        .expect("the host gives the plugin a table");
    (context, api)
}

#[test]
fn the_database_reaches_each_of_the_calls() {
    let host = Arc::new(StubHost::default());
    let (_context, api) = the_table(host.clone());
    let database = HostDatabase::new(Arc::new(api));

    // The identity.
    assert!(
        database.identity().is_some(),
        "the identity must reach the host"
    );

    // Whether a database is open.
    assert!(
        database.is_open(),
        "the answer must reach the host: the host has a database open"
    );

    // The search.
    let found = database.search("example.com", false);
    assert_eq!(found.len(), 1, "the search must reach the host");

    // The fields.
    let uuid = found[0];
    assert!(
        database.field(&uuid, "Title").is_some(),
        "the field must reach the host"
    );
    database
        .set_field(&uuid, "Title", "a title")
        .expect("the write must reach the host");

    // The creation of an entry and of a group.
    let created = database
        .create_entry(
            "Work",
            PluginNewEntry {
                title: "An Entry".into(),
                ..PluginNewEntry::default()
            },
        )
        .expect("the creation must reach the host");
    assert_eq!(created, Uuid::from_bytes([2u8; 16]));
    database
        .create_group("Work/New")
        .expect("the creation must reach the host");

    // The notification.
    assert!(database.notify("A title", "A body"));

    // And the write that names the protection.
    database
        .set_field_with_protection(&uuid, "Allow", "example.com", false)
        .expect("the write must reach the host");

    let calls = host.calls();
    for call in [
        "database_is_open",
        "database_identity",
        "search example.com false",
        "entry_set_field",
        "entry_set_field_with_protection",
        "create_entry Work An Entry",
        "create_group Work/New",
        "notify A title A body",
    ] {
        assert!(
            calls.iter().any(|made| made.starts_with(call)),
            "the host must have been asked for {call}: {calls:?}"
        );
    }
}

#[test]
fn the_write_names_the_protection_when_the_host_offers_it() {
    // The host speaks version 8 or later, and the plugin says how the
    // value is to be held.
    let host = Arc::new(StubHost::default());
    let (_context, api) = the_table(host.clone());
    let database = HostDatabase::new(Arc::new(api));
    let uuid = Uuid::from_bytes([1u8; 16]);

    assert!(
        database.names_the_protection(),
        "the host must offer the choice"
    );

    write_field(&database, &uuid, "Allow", "example.com", false)
        .expect("the write must reach the host");

    let calls = host.calls();
    assert!(
        calls.iter().any(|made| made
            == "entry_set_field_with_protection 01010101-0101-0101-0101-010101010101 Allow example.com false"),
        "the host must have been told how the value is to be held: {calls:?}"
    );
}

#[test]
fn the_write_is_made_as_it_was_when_the_host_is_too_old() {
    // A host that is older than version 8 does not offer the choice.
    // The value is written protected, which is what the host would
    // have done with it anyway, and the user is told that a value
    // they are meant to read is masked.
    let host = Arc::new(StubHost::default());
    let mut context = Box::new(HostContext::new(
        host.clone(),
        "keepasshttp",
        "2.0.0",
        "/tmp/keepass-rs",
    ));
    // The table is the interface's own, with the version given.
    let mut table = *host_api_vtable();
    table.abi_version = 7;
    let handle = HostHandle {
        state: context.as_mut() as *mut HostContext as *mut c_void,
        vtable: host_vtable(),
        api: &table,
    };
    let api = handle
        .host()
        .owned_api()
        .expect("the host gives the plugin a table");
    let database = HostDatabase::new(Arc::new(api));
    let uuid = Uuid::from_bytes([1u8; 16]);

    assert!(
        !database.names_the_protection(),
        "the host must not offer the choice"
    );

    write_field(&database, &uuid, "Allow", "example.com", false)
        .expect("the write must reach the host");

    let calls = host.calls();
    assert!(
        calls.iter().any(|made| made.starts_with("entry_set_field")),
        "the write must be the one that does not name the protection: {calls:?}"
    );
    assert!(
        !calls
            .iter()
            .any(|made| made.starts_with("entry_set_field_with_protection")),
        "the write must not name the protection: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|made| made.starts_with("notify KeePassHTTP")),
        "the user must be told that the host is too old: {calls:?}"
    );
}

#[test]
fn the_settings_reach_the_host() {
    let host = Arc::new(StubHost::default());
    let (_context, api) = the_table(host.clone());
    let settings = HostSettings::new(Arc::new(api));

    assert_eq!(
        settings.get("port").as_deref(),
        Some("0"),
        "the setting must reach the host"
    );
    assert!(settings.set("port", "19456"));

    let calls = host.calls();
    assert!(
        calls
            .iter()
            .any(|made| made == "setting_get keepasshttp port"),
        "the host must have been asked for the setting: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|made| made == "setting_set keepasshttp port 19456"),
        "the host must have been asked to keep the setting: {calls:?}"
    );
}

#[test]
fn choosing_an_item_runs_the_thing_it_names() {
    let host = Arc::new(StubHost::default());
    let (mut context, _api) = the_table(host.clone());
    let handle = HostHandle {
        state: context.as_mut() as *mut HostContext as *mut c_void,
        vtable: host_vtable(),
        api: host_api_vtable(),
    };

    // The plugin is started, and the server is listening.
    let mut plugin = KeepassHttp::new();
    assert!(plugin.initialize(&handle.host()), "the plugin must start");
    let port = plugin.port().expect("the server must be running");
    assert!(
        std::net::TcpStream::connect(("127.0.0.1", port)).is_ok(),
        "the server must be listening"
    );

    // The items the plugin offers.
    let contributions = keepass_rs_plugin_keepasshttp::contributions();
    let count = PluginContributions::item_count(&contributions, Menu::Tools);
    let labels: Vec<String> = (0..count)
        .filter_map(|index| PluginContributions::item(&contributions, Menu::Tools, index))
        .map(|item| item.label.to_string_lossy().to_string())
        .collect();
    assert!(
        labels.contains(&"KeePassHTTP options".to_string()),
        "the options are offered: {labels:?}"
    );

    // Choosing the options asks the user.
    PluginContributions::chosen(&contributions, "keepasshttp.options", "");
    assert!(
        host.calls()
            .iter()
            .any(|call| call.starts_with("show_dialog")),
        "the options must ask the user: {:?}",
        host.calls()
    );

    // Choosing the removal of every key writes to the database.
    PluginContributions::chosen(&contributions, "keepasshttp.remove-keys", "");
    assert!(
        host.calls()
            .iter()
            .any(|call| call.starts_with("entry_set_field")),
        "the keys must be removed: {:?}",
        host.calls()
    );

    // Choosing the stop of the listener closes it.
    PluginContributions::chosen(&contributions, "keepasshttp.stop", "");
    assert!(
        std::net::TcpStream::connect(("127.0.0.1", port)).is_err(),
        "the listener must be closed"
    );
}

#[test]
fn stopping_the_server_does_not_give_up_the_questions() {
    // The plugin asks the user before it hands a credential over, and
    // the server can be stopped and started again. Stopping the server
    // must not silence the plugin: only the plugin's own end gives
    // the wait up.
    let host = Arc::new(StubHost::default());
    let (_context, api) = the_table(host.clone());
    let state = keepass_rs_plugin_keepasshttp::State::new(Arc::new(api));

    state.stop_the_server();
    state.ask_for_the_options();

    assert!(
        host.calls()
            .iter()
            .any(|call| call.starts_with("show_dialog")),
        "the plugin must still be able to ask the user: {:?}",
        host.calls()
    );
}

#[test]
fn the_plugins_own_question_does_not_wait_for_the_answer() {
    // The plugin's own items are chosen on the window's thread, and
    // the answer comes back on that thread. A wait for it there would
    // wait for ever, and the window would freeze.
    let host = Arc::new(StubHost::default());
    let (_context, api) = the_table(host.clone());
    let state = keepass_rs_plugin_keepasshttp::State::new(Arc::new(api));

    let asked = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let for_the_thread = asked.clone();
    let answer = std::thread::spawn(move || {
        // The question is asked on this thread, and the answer comes
        // on the window's thread. The plugin must not wait here.
        state.ask_for_the_options();
        for_the_thread.store(true, std::sync::atomic::Ordering::SeqCst);
    });

    assert!(
        answer.join().is_ok(),
        "the question must not wait for the answer"
    );
    assert!(asked.load(std::sync::atomic::Ordering::SeqCst));
    assert!(
        host.calls()
            .iter()
            .any(|call| call.starts_with("show_dialog")),
        "the plugin must have asked the user: {:?}",
        host.calls()
    );
}
