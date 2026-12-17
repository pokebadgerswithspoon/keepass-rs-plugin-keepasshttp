//! A keepass-rs plugin that serves the KeePassHTTP protocol.
//!
//! The plugin listens on the loopback interface, answers any POST
//! whose body is a JSON object, and serves the seven request types
//! the protocol defines. A client that has associated holds an AES
//! key; the requests it sends afterwards are encrypted under that
//! key, and the answers are encrypted under a nonce of their own.
//!
//! The plugin keeps the keys it shares with clients in the open
//! database, keeps a per-entry list of the hosts allowed and denied,
//! and asks the user before it hands anything over.
//!
//! The plugin is a `cdylib` the application loads at startup, and
//! the application's library is closed right after the plugin is told
//! to stop: the plugin must therefore have no thread running when it
//! is dropped.

#![deny(unsafe_code)]

pub mod capabilities;
pub mod crypto;
pub mod database;
pub mod handlers;
pub mod host;
pub mod protocol;
pub mod server;
pub mod settings;
pub mod user;

use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};

use keepass_plugin_api::{
    plugin, Contributions, Dialog, Field, FieldKind, Host, Outcome, OwnedHostApi, Plugin,
};

use crate::capabilities::Capabilities;
use crate::handlers::Context;
use crate::host::{HostDatabase, HostSettings, HostUser};
use crate::settings::Options;
use crate::user::User;

thread_local! {
    /// The state the window's items reach.
    ///
    /// The contributions are made when the plugin is created, and the
    /// plugin is started afterwards, so the state the items act on is
    /// kept here for them to reach. It is kept per thread, because the
    /// window's thread is the one that starts the plugin and the one
    /// that chooses its items.
    static STATE: RefCell<Option<Arc<State>>> = const { RefCell::new(None) };
}

/// The question the plugin asked without waiting for the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pending {
    /// The answer is for the plugin's options.
    Options,
}

/// The plugin's own state.
pub struct State {
    /// The host's table.
    host: Arc<OwnedHostApi>,
    /// What the host can do.
    ///
    /// The options the user is offered and the handlers that run are
    /// both about what the host can carry, and they read it here.
    capabilities: Capabilities,
    /// The options the user chose.
    options: Arc<RwLock<Options>>,
    /// The user the plugin asks.
    user: Arc<HostUser>,
    /// The database.
    database: Arc<HostDatabase>,
    /// The server, and whether it is running.
    server: Mutex<Option<server::Server>>,
    /// The question the plugin asked without waiting for the answer.
    pending: Mutex<Option<Pending>>,
    /// What the handlers need.
    context: Arc<Context>,
}

impl State {
    /// The state over the table the host gave the plugin.
    pub fn new(host: Arc<OwnedHostApi>) -> Self {
        let settings = HostSettings::new(host.clone());
        let database = Arc::new(HostDatabase::new(host.clone()));
        let capabilities = database.capabilities();
        let options = Arc::new(RwLock::new(Options::read(&settings, &capabilities)));
        let user = Arc::new(HostUser::new(host.clone()));
        let context = Arc::new(Context {
            database: database.clone(),
            user: user.clone(),
            options: options.clone(),
        });
        Self {
            host,
            capabilities,
            options,
            user,
            database,
            server: Mutex::new(None),
            pending: Mutex::new(None),
            context,
        }
    }

    /// Start the server.
    ///
    /// The server is already running when it is asked for: the port
    /// is the only thing that changes, and the server is started
    /// again for that.
    fn start(&self) -> bool {
        let mut server = self.server.lock().expect("the server");
        if server.is_some() {
            return true;
        }
        let port = self.options.read().expect("the options").port;
        match server::Server::start(self.context.clone(), port) {
            Ok(started) => {
                *server = Some(started);
                true
            }
            Err(_) => false,
        }
    }

    /// Stop the server.
    ///
    /// The flag comes first: a thread that is waiting for the user to
    /// answer a question must give the wait up before the server's
    /// threads are joined. The answer can only be delivered by the
    /// window's thread, and the window's thread is the one that is
    /// unloading the plugin.
    fn stop(&self) {
        self.user.stop();
        self.stop_the_server();
    }

    /// Stop the server, and nothing else.
    ///
    /// The plugin's own questions are not given up: the server can be
    /// started again, and the plugin asks the user then. Only the
    /// plugin's own end gives the wait up.
    pub fn stop_the_server(&self) {
        let mut server = self.server.lock().expect("the server");
        if let Some(mut started) = server.take() {
            started.stop();
        }
    }

    /// The answer the user gave.
    ///
    /// The answer belongs to the question the plugin asked without
    /// waiting for it, and to the thread that is waiting for it
    /// otherwise.
    fn answer(&self, outcome: Outcome, values: Vec<String>) {
        let pending = self.pending.lock().expect("the pending question").take();
        if let Some(pending) = pending {
            match pending {
                Pending::Options => self.apply_the_options(outcome == Outcome::Accepted, values),
            }
            return;
        }
        self.user.answer(outcome, values);
    }

    /// Ask the user for the options, and keep what the user chose.
    pub fn ask_for_the_options(&self) {
        let options = self.options.read().expect("the options").clone();
        let fields = options.as_fields(&self.capabilities);

        let mut question = Dialog::new("KeePassHTTP").with_text("The plugin's options:");
        for (name, value, check) in &fields {
            let kind = if *check {
                FieldKind::Check
            } else {
                FieldKind::Text
            };
            question = question.with_field(Field::new(name, kind, value));
        }

        // The question is asked and not waited for: the answer comes
        // back on the window's thread, and this is the window's
        // thread — a wait for it here would wait for ever.
        if !self.user.ask_without_waiting(&question) {
            return;
        }
        *self.pending.lock().expect("the pending question") = Some(Pending::Options);
    }

    /// Apply the options the user chose.
    fn apply_the_options(&self, accepted: bool, values: Vec<String>) {
        if !accepted {
            return;
        }
        let fields = self
            .options
            .read()
            .expect("the options")
            .as_fields(&self.capabilities);
        let chosen: Vec<(String, String)> = fields
            .iter()
            .enumerate()
            .map(|(place, (name, _, _))| {
                (name.clone(), values.get(place).cloned().unwrap_or_default())
            })
            .collect();
        let Some(chosen) = Options::from_fields(&chosen, &self.capabilities) else {
            return;
        };
        chosen.write(&HostSettings::new(self.host.clone()), &self.capabilities);
        *self.options.write().expect("the options") = chosen;

        // The server listens on the port the options name, so it is
        // started again. The plugin's own questions are not given up.
        self.stop_the_server();
        self.start();
    }

    /// Remove every key the plugin keeps.
    fn remove_every_key(&self) {
        let _ = database::remove_every_key(&*self.database);
    }

    /// The port the server listens on, when it is running.
    fn port(&self) -> Option<u16> {
        let server = self.server.lock().expect("the server");
        server.as_ref().map(|server| server.address().port())
    }
}

/// The plugin.
pub struct KeepassHttp {
    /// The state the window's items reach.
    state: Option<Arc<State>>,
}

impl KeepassHttp {
    /// The plugin, before it is started.
    pub fn new() -> Self {
        Self { state: None }
    }

    /// The port the plugin listens on, when the server is running.
    pub fn port(&self) -> Option<u16> {
        let state = self.state.as_ref()?;
        state.port()
    }
}

impl Default for KeepassHttp {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for KeepassHttp {
    fn initialize(&mut self, host: &Host) -> bool {
        let Some(api) = host.owned_api() else {
            // A host with no table is a host the plugin cannot work
            // with.
            return false;
        };

        let state = Arc::new(State::new(Arc::new(api)));
        if !state.start() {
            // The listener could not be bound: the plugin cannot
            // work here.
            return false;
        }

        STATE.with(|shared| *shared.borrow_mut() = Some(state.clone()));
        self.state = Some(state);
        true
    }
}

impl Drop for KeepassHttp {
    fn drop(&mut self) {
        if let Some(state) = self.state.take() {
            // The listener is closed and the threads are joined, so
            // that no thread of the plugin's own is running when the
            // plugin's library is closed.
            state.stop();
        }
        STATE.with(|shared| *shared.borrow_mut() = None);
    }
}

/// The item that offers the options.
const OPTIONS: &str = "keepasshttp.options";
/// The item that removes every key the plugin keeps.
const REMOVE_KEYS: &str = "keepasshttp.remove-keys";
/// The item that starts the listener.
const START: &str = "keepasshttp.start";
/// The item that stops the listener.
const STOP: &str = "keepasshttp.stop";

/// The items the plugin contributes to the window.
///
/// The items are named here, so that the window's menu and the
/// plugin's own code agree on what they are called.
pub fn items() -> Vec<(&'static str, &'static str)> {
    vec![
        (OPTIONS, "KeePassHTTP options"),
        (REMOVE_KEYS, "Remove every KeePassHTTP key"),
        (START, "Start the KeePassHTTP server"),
        (STOP, "Stop the KeePassHTTP server"),
    ]
}

/// What the plugin contributes to the window.
pub fn contributions() -> Contributions {
    let mut contributions = Contributions::new();
    for (id, label) in items() {
        contributions = contributions.tools_item(id, label);
    }
    contributions
        .on_chosen(|item, _entry| {
            let state = STATE.with(|shared| shared.borrow().clone());
            let Some(state) = state else {
                return;
            };
            match item {
                OPTIONS => state.ask_for_the_options(),
                REMOVE_KEYS => state.remove_every_key(),
                START => {
                    state.start();
                }
                STOP => {
                    // Only the server is stopped: the plugin asks the
                    // user when it is started again.
                    state.stop_the_server();
                }
                _ => {}
            }
        })
        .on_answered(|outcome, values| {
            let state = STATE.with(|shared| shared.borrow().clone());
            if let Some(state) = state {
                state.answer(outcome, values);
            }
        })
}

plugin!(
    KeepassHttp::new(),
    contributions(),
    c"keepasshttp",
    c"0.1.0",
    Some(c"Serves the KeePassHTTP protocol")
);
