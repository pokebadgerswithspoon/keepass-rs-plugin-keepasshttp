//! The HTTP listener and the thread that runs it.
//!
//! The plugin binds a `TcpListener` on the loopback interface and
//! hands each accepted connection to a thread of its own. The thread
//! reads the request with `httparse`, reads the body by its content
//! length, hands the request to the handlers, and writes the answer.

use std::io::{BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::handlers::Context;
use crate::protocol::{Request, Response};

/// How long a connection waits for a request before it ends.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// How long the listener waits before it looks for a connection
/// again.
const ACCEPT_INTERVAL: Duration = Duration::from_millis(20);

/// The server the plugin runs.
pub struct Server {
    /// The thread that accepts the connections.
    acceptor: Option<JoinHandle<()>>,
    /// The threads the connections run on.
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
    /// Whether the server is stopping.
    stopping: Arc<AtomicBool>,
    /// The address the listener is bound to.
    address: SocketAddr,
}

impl Server {
    /// Bind the listener on the loopback interface, and start the
    /// server.
    ///
    /// The listener is bound to the loopback interface and to nothing
    /// else: the key travels in the clear when a client associates.
    pub fn start(context: Arc<Context>, port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        listener.set_nonblocking(true)?;
        let address = listener
            .local_addr()
            .unwrap_or(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));

        let stopping = Arc::new(AtomicBool::new(false));
        let workers = Arc::new(Mutex::new(Vec::new()));
        let acceptor = {
            let context = context.clone();
            let stopping = stopping.clone();
            let workers = workers.clone();
            std::thread::spawn(move || accept(context, listener, stopping, workers))
        };

        Ok(Self {
            acceptor: Some(acceptor),
            workers,
            stopping,
            address,
        })
    }

    /// The address the listener is bound to.
    ///
    /// It is the loopback interface, and the port the options name.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Stop the server and join its threads.
    ///
    /// The listener is closed and the threads are joined, so that no
    /// thread of the plugin's own is running when the plugin's
    /// library is closed.
    pub fn stop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        if let Some(acceptor) = self.acceptor.take() {
            let _ = acceptor.join();
        }
        let mut workers = self.workers.lock().expect("the workers");
        for worker in workers.drain(..) {
            let _ = worker.join();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Accept the connections, and hand each of them to a thread of its
/// own.
fn accept(
    context: Arc<Context>,
    listener: TcpListener,
    stopping: Arc<AtomicBool>,
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
) {
    while !stopping.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                let context = context.clone();
                let stopping = stopping.clone();
                let worker = std::thread::spawn(move || serve(context, stream, stopping));
                workers.lock().expect("the workers").push(worker);
            }
            // The listener is not blocking, so it says so when there
            // is nothing to accept.
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(ACCEPT_INTERVAL);
            }
            Err(_) => break,
        }
    }
}

/// Serve the requests of one connection.
fn serve(context: Arc<Context>, stream: TcpStream, stopping: Arc<AtomicBool>) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_nodelay(true);
    let Ok(write_half) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    let mut writer = write_half;
    let mut pending: Vec<u8> = Vec::new();

    loop {
        let Some((body, keep_alive)) = read_a_request(&mut reader, &mut pending, &stopping) else {
            return;
        };
        let response = match Request::read(&body) {
            Some(request) => crate::handlers::answer(&context, &request),
            None => Response {
                error: Some("the body is not a request".into()),
                ..Response::default()
            },
        };
        write_an_answer(&mut writer, &response);
        if !keep_alive {
            return;
        }
    }
}

/// Read a request from the connection.
///
/// The request line and the headers are read with `httparse`, and the
/// body by its content length. A body without a content length, and
/// a chunked body, are refused: the reference's clients send a
/// content length, and refusing the rest is better than mis-reading
/// it.
fn read_a_request(
    reader: &mut BufReader<TcpStream>,
    pending: &mut Vec<u8>,
    stopping: &AtomicBool,
) -> Option<(Vec<u8>, bool)> {
    loop {
        if stopping.load(Ordering::SeqCst) {
            return None;
        }

        // The request line and the headers are parsed out of what has
        // been read so far. The parse borrows the buffer, so what it
        // found is taken out of it before the buffer is read into
        // again.
        let parsed = {
            let mut headers = [httparse::EMPTY_HEADER; 64];
            let mut request = httparse::Request::new(&mut headers[..]);
            match request.parse(&pending[..]) {
                Ok(httparse::Status::Complete(length)) => {
                    let keep_alive = wants_to_keep_alive(request.headers);
                    let body_length = content_length(request.headers)?;
                    Some((length, body_length, keep_alive))
                }
                // The request is not all here yet.
                Ok(httparse::Status::Partial) => None,
                Err(_) => return None,
            }
        };

        let Some((length, body_length, keep_alive)) = parsed else {
            read_more(reader, pending)?;
            continue;
        };

        // The body may not be here yet either.
        while pending.len() < length + body_length {
            read_more(reader, pending)?;
        }
        let body = pending[length..length + body_length].to_vec();
        pending.drain(..length + body_length);
        return Some((body, keep_alive));
    }
}

/// Read more of the connection into the buffer.
fn read_more(reader: &mut BufReader<TcpStream>, pending: &mut Vec<u8>) -> Option<()> {
    let mut chunk = [0u8; 4096];
    let read = reader.read(&mut chunk).ok()?;
    if read == 0 {
        return None;
    }
    pending.extend_from_slice(&chunk[..read]);
    Some(())
}

/// The length of the body, when the request names one.
///
/// A request without a content length, and a request whose body is
/// chunked, have none.
fn content_length(headers: &[httparse::Header<'_>]) -> Option<usize> {
    let mut length = None;
    for header in headers {
        if header.name.eq_ignore_ascii_case("transfer-encoding") {
            return None;
        }
        if header.name.eq_ignore_ascii_case("content-length") {
            length = std::str::from_utf8(header.value)
                .ok()
                .and_then(|value| value.trim().parse().ok());
        }
    }
    length
}

/// Whether the connection is to stay open.
fn wants_to_keep_alive(headers: &[httparse::Header<'_>]) -> bool {
    for header in headers {
        if header.name.eq_ignore_ascii_case("connection") {
            let value = std::str::from_utf8(header.value).unwrap_or_default();
            if value.to_ascii_lowercase().contains("close") {
                return false;
            }
        }
    }
    true
}

/// Write the answer.
///
/// The status the answer names is the status the answer is sent with:
/// the protocol has no member for it, and a client reads it in the
/// status line.
fn write_an_answer(writer: &mut TcpStream, response: &Response) {
    let body = serde_json::to_vec(&response.to_json()).unwrap_or_default();
    let reason = match response.status {
        200 => "OK",
        503 => "Service Unavailable",
        _ => "OK",
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        response.status,
        reason,
        body.len()
    );
    if writer.write_all(head.as_bytes()).is_err() {
        return;
    }
    let _ = writer.write_all(&body);
    let _ = writer.flush();
}
