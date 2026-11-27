# Proposal

## Why

This repository holds the plugin's documentation and its plan. The plan
says the interface as it stands is enough for the protocol's core, and
it names two things the interface does not have: the database's
identity, and a way to tell the user something.

Reading the reference implementation against the interface as it now
stands found more than those two. The reference needs, and the
interface does not offer:

- the identity of the open database, for the hash every answer carries;
- a way to create a group, for the entries the plugin creates;
- a way to tell the user that a credential was delivered;
- a write that keeps a field protected, for the key the plugin shares
  with a client;
- a write that keeps the entry's history, so that replacing a password
  does not destroy the only copy of the old one.

Those are changes to the application, not to the plugin, and they are
made in `../keepass-rs`:

- `a-write-keeps-the-entry-history`
- `a-plugins-write-keeps-a-protected-field-protected`
- `plugin-host-identity-group-and-notification`

This change writes the plugin itself, against the interface those three
changes leave behind.

The plugin is a port of pfn's KeePassHTTP, the C# plugin for KeePass
2.x, and the browser extensions that speak it — PassIFox and
chromeIPass — are what it is for. It serves the open database over
HTTP on the loopback interface, so that a browser can ask it for the
credential of a site and get it without the user typing it.

## What Changes

- **The plugin serves the protocol.** The seven request types the
  reference serves, the JSON shapes it uses, and the AES-256-CBC
  envelope it wraps the encrypted fields in — so that the extensions
  that speak it work against this plugin unchanged. The reference's
  quirks are not reproduced: its "unknown command" branch is dead code,
  and its examples in its own README do not match what it emits.

- **The plugin matches a request's URL against the entries by host**,
  with the rule the reference has except that the rule has a domain
  boundary: a request for `notexample.com` does not find the entry for
  `example.com`, which the reference's suffix test lets through.

- **The plugin keeps the key it shares with each client in the open
  database**, the way the reference keeps it: one settings entry, one
  protected field per key, named by the label the user gave it. A key
  is therefore per database, and a client associated against one
  database finds nothing in another.

- **The plugin asks the user before it hands a credential over**, per
  entry, and remembers the answer as the reference remembers it — in
  the entry itself, as the hosts it has allowed and the hosts it has
  denied.

- **The plugin tells the user when a credential is delivered**, so that
  the user knows a secret left the database.

- **The plugin keeps its options through the host**, under its own
  name, so that they live in the application's configuration file and
  no other plugin can reach them.

- **The plugin stops everything it starts when it is unloaded.** The
  listener is closed and its threads are joined before the library is
  closed underneath them.

## Capabilities

### New Capabilities

- `protocol`: the exchange — the transport, the shapes of the requests
  and the answers, the encryption they carry, and the rule that decides
  which entries a request finds.
- `access-control`: what the plugin does before it hands a credential
  over, and what it tells the user afterwards.
- `configuration`: the plugin's options, and the state it keeps.

### Modified Capabilities

- None. This repository has no specifications yet; these three are its
  first.

## Impact

- **The repository gains the plugin.** A `cdylib` that exports the two
  symbols the interface reads, and the modules the plan describes:
  the protocol's shapes, the cipher, the handlers, the entry search,
  the options, and the listener.
- **The plugin depends on `keepass-plugin-api`**, by path while it is
  developed against a checkout and by a tag when it is released.
- **The three changes in `../keepass-rs` are its prerequisites.** It
  uses the identity, the group creation, the notification, the
  protected write and the history; without them it cannot be written
  as it is described here.
- **Nothing in `../keepass-rs` changes.** The application does not know
  this plugin exists, and needs no change to serve it.
- **The reference implementation is not touched.** It is read-only, and
  is the authority on the protocol.

## Out of scope

- **The reference's options the interface cannot carry.** Asking the
  application to unlock the database, searching every open database,
  hiding expired entries and returning the entries' own fields all need
  something the interface does not have, and the plugin does without
  them.
- **The reference's quirks.** Its suffix test without a domain
  boundary, its habit of writing the distance between two URLs into the
  entry's use count, its dead branch for an unknown command, and the
  examples in its own README that do not match its output.
- **An icon endpoint.** The protocol has none; the reference serves no
  icon, and the plan's table of protocol requests lists one in error.
- **Resolving the string references in a user's name and password.**
  The application can resolve them; the plugin is given the values as
  they are stored.
- **The plugin's own window.** The plugin contributes items to the
  window's menus and asks the user questions through the host's
  dialogs, and draws nothing of its own.
- **Anything but the loopback interface.** The key travels in the clear
  when a client associates, so the listener is bound to the loopback
  interface and to nothing else.
- **A second database at a time.** The application opens one database,
  and the plugin serves the one it has.
