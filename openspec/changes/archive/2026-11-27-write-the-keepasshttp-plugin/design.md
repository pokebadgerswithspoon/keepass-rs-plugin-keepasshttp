# Design

## Context

The reference implementation is `../keepass2-plugin-keepasshttp`, pfn's
KeePassHTTP at `b9a6813` — version 1.8.4.2, the current upstream
state. It is read-only, and it is the authority on the protocol.

What it does, in one paragraph: it listens on `http://localhost:19455/`,
answers any POST whose body is a JSON object, and serves seven request
types — `test-associate`, `associate`, `get-logins`,
`get-logins-count`, `get-all-logins`, `set-login` and
`generate-password`. A client that has associated holds an AES key; the
requests it sends afterwards are encrypted under that key, and the
answers are encrypted under a nonce of their own. The plugin keeps the
keys in the open database, keeps a per-entry list of the hosts allowed
and denied, and asks the user before it hands anything over.

Three things about the interface shape the plugin:

- **The plugin runs in the application's process.** It is a `cdylib`
  the application loads at startup, and the application's library is
  closed right after the plugin is told to stop. The plugin must
  therefore have no thread running when it is dropped.
- **`Plugin::terminate` is never called.** The boundary's `terminate`
  drops the plugin's state, which runs the plugin struct's `Drop` and
  nothing else (`crates/keepass-plugin-api/src/abi.rs:354`). The
  plugin's server is stopped in `Drop`.
- **The plugin cannot stand up a host table for its own tests.** The
  API crate's `HostApi::from_parts` and `OwnedHostApi::from_handle` are
  `pub(crate)`, and the only public path — `HostContext::new` plus a
  `HostHandle` — needs a raw-pointer cast, which `#![deny(unsafe_code)]`
  forbids. A plugin's tests cannot drive the real table.

The plugin's own repository's rules: edition 2021, a stable toolchain,
`cargo fmt --check` and `cargo clippy --all-targets` clean,
`#![deny(unsafe_code)]`, `thiserror` for errors, and a test suite that
needs no database, no display and no network.

The three changes in `../keepass-rs` are the prerequisites, and this
plugin uses all of them: the database's identity, the creation of a
group, the notification, the write that keeps a field protected, and
the write that keeps the entry's history.

## Goals / Non-Goals

**Goals:**

- Serve the protocol so that the extensions that speak it work against
  this plugin unchanged.
- Keep the keys, the access decisions and the options where they belong
  — the keys and the access decisions in the open database, the options
  in the host's configuration.
- Ask the user before a credential leaves, and tell the user when one
  does.
- Be testable without a database, a display, or a network.
- Stop everything it started before the library is closed.

**Non-Goals:**

- The reference's quirks, and the options the interface cannot carry.
- Resolving the string references in a user's name and password.
- Anything but the loopback interface.
- The plugin's own window, and a second database at a time.

## Decisions

### The plugin owns the seam to the database

The plugin declares what it needs of the database as a trait of its
own, and implements it twice: over the host's table, and over a map,
for the tests.

```rust
pub trait Database {
    fn identity(&self) -> Option<String>;
    fn search(&self, query: &str, regular: bool) -> Vec<Uuid>;
    fn field(&self, uuid: &Uuid, name: &str) -> Option<Field>;
    fn set_field(&self, uuid: &Uuid, name: &str, value: &str) -> Result<(), Error>;
    fn create_entry(&self, group: &str, entry: NewEntry) -> Result<Uuid, Error>;
    fn create_group(&self, path: &str) -> Result<(), Error>;
    fn notify(&self, title: &str, body: &str) -> bool;
}
```

*Why.* The plugin cannot build a host table outside the interface crate
without `unsafe`, and the repository forbids `unsafe`. A trait of the
plugin's own is also the right shape on its own terms: the plugin
needs six operations, not the interface's twelve, and the three
capabilities it needs most — the identity, the group and the
notification — are named in the trait rather than reached through
slots. The handlers are then plain functions over the trait, and the
tests drive them against a map.

*What it costs.* The trait has to be kept in step with the interface.
The mapping is one module, and it is the only place that knows the
interface exists.

### The plugin's state is per database, and the identity is the host's

The plugin asks the host for the identity of the open database and
keeps its state under it. The keys it shares with clients live in the
open database, one protected field each, so they are per database
without the plugin having to namespace them itself.

The identity the plugin answers with on the wire is the host's
identity, hashed. The protocol's field is a fixed-length string the
client compares between requests; the host's identity is a UUID, and
hashing it keeps the database's identity off the wire.

*Why the host's.* The application owns the database and knows what it
is. The plugin cannot work it out: it can see the entries, and every
UUID it can see changes when the database changes.

*Why the state is derived rather than cached.* There is no event that
says the database changed, and the plugin does not need one: it asks
for the identity when it needs it, and the identity is what tells it
whether the state it holds still applies.

### The keys live in one settings entry, one protected field each

The plugin keeps one entry in the open database — the reference's
"KeePassHttp Settings" — and one protected field per key, named by the
label the user gave it. The plugin finds the entry by its title, with
an anchored regular expression, and finds the key by its field name.

*Why.* It is the reference's arrangement, and the one the reference's
own "remove every shared key" action expects. The field is protected,
because a plugin's write to a custom field is protected — which is one
of the changes the plugin waits for.

*Why an anchored search.* The host's regular search matches a field
against the whole pattern, so `^KeePassHttp Settings$` finds the entry
whose title is exactly that, and not a user's entry that merely
mentions it.

*Why the key's field name is the label.* The label is the user's, and
the reference names the field after it. A label that cannot be a field
name — one carrying a NUL, say — is refused, because the name crosses
the boundary as a C string.

### The candidates come from a search; the rule decides

The plugin finds the entries a request's URL might match by searching
the database for the request's host and for the host above it, and then
decides, entry by entry, whether each one matches.

*Why not the reference's regular expression.* The reference searches
with `^{host}$|/{host}/?` and then filters the results, because
KeePass's search is a substring search and the reference needs a host
to be found inside a URL. The host's search takes a regular expression
too, but a plain substring search is simpler and finds more: an entry
whose URL mentions the host anywhere is a candidate, and the rule then
decides. It also finds the entries of the parent domain without the
reference's walk up the host, because "example.com" is a substring of
"login.example.com" — but the parent is still searched, because an
entry whose URL is exactly "https://example.com" does not mention
"login.example.com".

*Why the union.* The reference stops walking up the host as soon as a
search finds something, so an entry for the parent domain is lost when
an entry for the subdomain matches. The plugin searches both and keeps
what both find.

### The rule is a domain boundary

The plugin matches an entry when the request's host is the entry's
host, or when the request's host ends with the entry's host preceded by
a dot.

*Why.* The reference's test is `formHost.EndsWith(entryHost)`, with no
boundary, so a request for `notexample.com` ends with `example.com`
and the entry for `example.com` is offered to it. The reference's
candidate search usually hides the problem, because an entry for
`example.com` does not mention `notexample.com` — but the plugin
searches more broadly, so it would not be hidden.

### The answers omit what they do not have

The reference's answers are written by a serialiser that leaves out
any member whose value is the default, so a failed `test-associate`
carries only the request's type, the version and the identity. The
plugin writes its answers the same way.

*Why.* It is the reference's wire format, and the difference is
observable: a client that reads an absent count reads it as absent
rather than as zero.

*And the requests are read leniently.* The reference's serialiser
matches a member's name exactly and then case-insensitively, and
ignores members it does not know. Its `TriggerUnlock` is a string, and
the examples in its own README send it as a boolean. The plugin reads
the requests the same lenient way, so that a client the reference
served is not refused.

### One question at a time

The plugin asks the user at most one question at a time, and matches
the answer to the question by their order.

*Why.* The interface's answer carries no identifier for the question
it answers — only the outcome and the values. With two questions
outstanding, the plugin could not tell which answer belonged to which
question. With one outstanding, the order is enough.

*And the answer is not written from.* The answer arrives on the
window's thread. A write from there would hop to the window's thread
and wait for itself. The plugin hands the work back to the thread that
asked, and only that thread writes.

### One thread per connection, and a small loop over `httparse`

The plugin binds a `TcpListener` on the loopback interface and hands
each accepted connection to a thread of its own. The thread reads the
request with `httparse`, reads the body by its content length, hands
the request to the handlers, and writes the answer.

*Why a thread per connection.* The extensions speak HTTP with
keep-alive, so a connection lives across requests. A pool of workers
would be held by idle connections; a thread per connection is idle for
free. The one place a thread waits is the question to the user, and
only one question is outstanding at a time, so at most one thread waits.

*Why `httparse`.* The reference's listener accepts any method and any
path and reads the body, and the requests are simple. `httparse` does
the fiddly part — the request line and the headers — and the rest is a
loop the plugin owns and can read. An async runtime is not wanted: the
plugin is in the application's process, and the application has one.

*What it does not accept.* A body without a content length, and a
chunked body, are refused. The reference's clients send a content
length, and refusing the rest is better than mis-reading it.

### The plugin stops itself, and the wait is interruptible

The plugin's `Drop` closes the listener, sets a flag, and joins the
threads. A thread that is waiting for the user to answer a question
wakes on the flag and gives up.

*Why the flag comes first.* The question's answer can only be delivered
by the window's thread, and the plugin is being dropped by the window's
thread. A thread that waits for an answer that can no longer come is a
deadlock, so the wait has to end on its own.

*Why `Drop` and not `terminate`.* The boundary never calls the trait's
`terminate`; it drops the plugin's state, which runs `Drop`.

### The secrets are the plugin's own

The plugin keeps the passwords it reads, the keys it holds and the
passwords it generates in a type of its own that clears its bytes when
it is dropped, and never puts one in an error message or a log.

*Why.* The interface hands a protected field over as a `String`, and
the plugin is the last place that can do anything about it.

### The generator is the plugin's own

The plugin generates the password `generate-password` answers with,
and reports the number of bits it is worth by the size of the
character set it drew from and its length.

*Why.* The reference draws on the application's own generator and
reports the application's own estimate of the password's strength.
Neither is reachable from a plugin, and the number the reference
reports is an estimate of a different generator's output. The
protocol's field is a number the client shows; the plugin's is true of
the password it made.

*And the count and the list agree.* The reference answers
`get-logins-count` with every entry the URL matches, and `get-logins`
with the entries it is allowed to hand over, so the two can disagree.
The plugin answers the count with the number of entries it would hand
over, so that a client that asks the count and then asks for the
entries gets the same number both times.

## Risks / Trade-offs

**[The candidate search is broader than the reference's]** → The plugin
searches for a host as a substring, so it looks at more entries than
the reference does. It is a scan of the entries' titles and URLs, and
the database is the user's own; the rule then decides, and the rule
has the domain boundary the reference lacks.

**[The plugin's answers differ from the reference's in two places]** →
The count and the list agree where the reference's disagree, and a
`set-login` the user declines answers with a failure where the
reference answers with a success. Both are narrowings of a rough edge,
and both are the reference's bugs rather than its design.

**[The trait has to be kept in step with the interface]** → It is one
module, and the plugin's tests drive it against a map, so a change to
the interface shows up as a test that no longer compiles.

**[A thread per connection is a thread per connection]** → A local
process could open many. The listener is bound to the loopback
interface, and the thread that reads a request has a read timeout, so
an idle connection's thread ends.

**[The transport is the one part the pure tests do not cover]** → The
handlers, the shapes and the cipher are tested without a socket, and
the transport is covered by a test that binds the loopback interface on
an ephemeral port. That is a socket on the machine, not a network the
test depends on.

**[The plugin's state is in the user's database]** → The settings entry
and the group it creates are visible in the user's database, as they
are in the reference's. The keys are protected, and the entry the
plugin writes the keys into is one the user can delete.

## Open Questions

None. The wire format, the matching rule, the question's shape, the
transport and the shutdown are settled above, and the reference is the
authority for the rest.
