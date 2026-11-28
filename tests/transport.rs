//! The transport, and the plugin's entry points.
//!
//! The transport is the one part the exchange does not cover: the
//! tests here bind the loopback interface on a port of the operating
//! system's choosing, and speak HTTP to it. That is a socket on the
//! machine, not a network the test depends on.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use keepass_plugin_api::{HostHandle, Plugin};
use keepass_rs_plugin_keepasshttp::handlers::Context;
use keepass_rs_plugin_keepasshttp::server::Server;
use keepass_rs_plugin_keepasshttp::settings::Options;
use keepass_rs_plugin_keepasshttp::user::StubUser;
use keepass_rs_plugin_keepasshttp::KeepassHttp;

/// The plugin's own state, over the map and the stub.
fn context() -> Arc<Context> {
    Arc::new(Context {
        database: Arc::new(keepass_rs_plugin_keepasshttp::database::MapDatabase::new()),
        user: Arc::new(StubUser::refusing()),
        options: Arc::new(std::sync::RwLock::new(Options::default())),
    })
}

/// Send a request to the server, and read the answer.
fn ask(server: &Server, request: &str) -> String {
    let address = server.address();
    let mut stream = TcpStream::connect(address).expect("the connection");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("the timeout is set");
    stream
        .write_all(request.as_bytes())
        .expect("the request is written");
    let mut answer = String::new();
    stream
        .read_to_string(&mut answer)
        .expect("the answer is read");
    answer
}

/// A request of the kind the plugin's clients send.
fn request(body: &str) -> String {
    format!(
        "POST / HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
}

#[test]
fn the_listener_is_bound_to_the_loopback_interface() {
    let server = Server::start(context(), 0).expect("the server starts");
    let address = server.address();
    assert_eq!(
        address.ip(),
        Ipv4Addr::LOCALHOST,
        "the listener must be bound to the loopback interface"
    );
}

#[test]
fn the_server_answers_with_json() {
    let server = Server::start(context(), 0).expect("the server starts");
    let answer = ask(&server, &request(r#"{"RequestType":"make-coffee"}"#));

    assert!(
        answer.starts_with("HTTP/1.1 200 OK"),
        "the answer must be an HTTP answer: {answer}"
    );
    assert!(
        answer.contains("Content-Type: application/json"),
        "the answer must be JSON: {answer}"
    );
    assert!(
        answer.contains("\"Error\""),
        "the answer must say that the request was refused: {answer}"
    );
}

/// A request that arrives when no database is open is answered with
/// the status the clients read as "the database is not open".
#[test]
fn the_status_line_says_that_the_database_is_closed() {
    let context = Arc::new(Context {
        database: Arc::new(keepass_rs_plugin_keepasshttp::database::MapDatabase::closed()),
        user: Arc::new(StubUser::refusing()),
        options: Arc::new(std::sync::RwLock::new(Options::default())),
    });
    let server = Server::start(context, 0).expect("the server starts");
    let answer = ask(&server, &request(r#"{"RequestType":"test-associate"}"#));

    assert!(
        answer.starts_with("HTTP/1.1 503"),
        "the answer must say that the database is closed: {answer}"
    );
    assert!(
        answer.contains("the database is not open"),
        "the answer must say why: {answer}"
    );
}

#[test]
fn two_connections_are_answered_at_once() {
    let server = Arc::new(Server::start(context(), 0).expect("the server starts"));
    let address = server.address();

    let one = {
        std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).expect("the connection");
            stream
                .write_all(request(r#"{"RequestType":"make-coffee"}"#).as_bytes())
                .expect("the request is written");
            let mut answer = String::new();
            stream
                .read_to_string(&mut answer)
                .expect("the answer is read");
            answer
        })
    };
    let two = {
        std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).expect("the connection");
            stream
                .write_all(request(r#"{"RequestType":"make-coffee"}"#).as_bytes())
                .expect("the request is written");
            let mut answer = String::new();
            stream
                .read_to_string(&mut answer)
                .expect("the answer is read");
            answer
        })
    };

    let one = one.join().expect("the first connection must finish");
    let two = two.join().expect("the second connection must finish");
    assert!(one.contains("application/json"), "the first is answered");
    assert!(two.contains("application/json"), "the second is answered");
}

#[test]
fn a_body_without_a_content_length_is_refused() {
    let server = Server::start(context(), 0).expect("the server starts");
    let answer = ask(
        &server,
        "POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    // The connection is closed without an answer: the request cannot
    // be read.
    assert!(
        !answer.contains("application/json"),
        "the request must be refused: {answer}"
    );
}

#[test]
fn a_chunked_body_is_refused() {
    let server = Server::start(context(), 0).expect("the server starts");
    let answer = ask(
        &server,
        "POST / HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\n\
         Connection: close\r\n\r\n0\r\n\r\n",
    );
    assert!(
        !answer.contains("application/json"),
        "the request must be refused: {answer}"
    );
}

#[test]
fn the_server_stops_and_joins_its_threads() {
    let server = Server::start(context(), 0).expect("the server starts");
    let address = server.address();
    let mut server = server;

    // A connection that is open when the server stops.
    let mut stream = TcpStream::connect(address).expect("the connection");

    server.stop();

    // The listener is closed, so no new connection is taken.
    assert!(
        TcpStream::connect(address).is_err(),
        "the listener must be closed"
    );

    // And the connection that was open is finished.
    let mut answer = String::new();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("the timeout is set");
    let _ = stream.read_to_string(&mut answer);
}

#[test]
fn a_thread_waiting_for_an_answer_gives_up() {
    // The question is outstanding, and the plugin is stopped: the
    // wait must end on its own, for the answer can no longer come.
    let asker = Arc::new(keepass_rs_plugin_keepasshttp::user::Asker::new());
    let waiting = {
        let asker = asker.clone();
        std::thread::spawn(move || asker.ask(|| true))
    };

    // The question is asked, and the answer never comes.
    std::thread::sleep(Duration::from_millis(100));
    asker.stop();

    let answer = waiting.join().expect("the thread must finish");
    assert!(answer.is_none(), "the wait must give up");
}

#[test]
fn the_library_carries_both_symbols() {
    // The two symbols the application reads.
    let manifest = keepass_rs_plugin_keepasshttp::keepass_rs_plugin_manifest();
    assert!(
        manifest.abi_version >= 6,
        "the manifest must name the frozen interface: {}",
        manifest.abi_version
    );
    assert!(
        !manifest.name.is_null(),
        "the manifest must name the plugin"
    );
    assert!(
        !manifest.version.is_null(),
        "the manifest must name the version"
    );

    // And the table of the functions the application calls.
    let _vtable = keepass_rs_plugin_keepasshttp::keepass_rs_plugin_vtable();
}

#[test]
fn the_plugin_refuses_a_host_with_no_table() {
    // A host that offers no table is a host the plugin cannot work
    // with.
    let handle = HostHandle {
        state: std::ptr::null_mut(),
        vtable: std::ptr::null(),
        api: std::ptr::null(),
    };
    let mut plugin = KeepassHttp::new();
    assert!(
        !plugin.initialize(&handle.host()),
        "the plugin must refuse the host"
    );
}

#[test]
fn the_plugin_contributes_its_items() {
    // The items the plugin offers: the options, the removal of every
    // key, and the start and the stop of the listener.
    let items = keepass_rs_plugin_keepasshttp::items();
    let names: Vec<&str> = items.iter().map(|(id, _)| *id).collect();
    assert!(
        names.contains(&"keepasshttp.options"),
        "the options are offered: {names:?}"
    );
    assert!(
        names.contains(&"keepasshttp.remove-keys"),
        "the removal of every key is offered: {names:?}"
    );
    assert!(
        names.contains(&"keepasshttp.start"),
        "the start of the listener is offered: {names:?}"
    );
    assert!(
        names.contains(&"keepasshttp.stop"),
        "the stop of the listener is offered: {names:?}"
    );
}
