# Proposal

## Why

The reference plugin can answer with an entry's own fields
(`KeePassHttp/Handlers.cs:490`): a client that asks for the entries a
URL matches can be told what else the entry carries — a TOTP seed, a
number the site shows, whatever the user kept there.

The plugin answers with the title, the user name, the password and the
identifier, and nothing else. The interface could not help: it let a
plugin read a field *by name*, but not ask what fields an entry
carries. The interface now says, and the plugin can answer with them.

## What Changes

- **Two new options**, the reference's two: `return-string-fields`,
  defaulting to false the way the reference's
  `KeePassHttp_ReturnStringFields` does, and
  `return-string-fields-with-kph-only`, defaulting to true the way the
  reference's `KeePassHttp_ReturnStringFieldsWithKphOnly` does.

- **The answer's entries carry the entry's own fields** when the
  option is on: a list of a key and a value, both encrypted under the
  answer's nonce, the way the reference encrypts them.

- **The fields returned are the entry's own fields** — the ones the
  user added — and not the ones the answer already carries under their
  own names. The reference returns every field of the entry, the
  password among them, when its "only the KPH fields" rule is off;
  the plugin does not, and the design says why.

- **The "only the KPH fields" rule** narrows the fields to the ones
  whose name begins with `KPH: `, and the prefix is stripped from the
  name, the way the reference strips its five characters.

- **The options are offered only when the host has the capability.** A
  host that cannot say what fields an entry carries cannot be asked,
  so the plugin does not offer the options and answers with no fields.

## The parts of the protocol this touches

- **`get-logins`** — the entries it answers with, and nothing else:
  the reference answers `get-all-logins` with no fields, and so does
  the plugin.
- **The answer's entry** gains a member the reference's entry has and
  the plugin's does not:

  ```json
  "Entries": [
    { "Name": "...", "Login": "...", "Password": "...", "Uuid": "...",
      "StringFields": [ { "Key": "KPH: TOTP", "Value": "..." } ] }
  ]
  ```

  The member is left out when the answer carries no fields, the way
  every absent member is left out.
- **No other request type changes**, and no other member changes
  shape.

## Capabilities

### New Capabilities

- None. The concern is the one the plugin's own protocol capability
  already holds.

### Modified Capabilities

- `protocol`: an answer carries the entries' own fields.
- `configuration`: the plugin offers the options that answer with
  them, when the host can carry it.

## Impact

- **The interface:** the host's `entry_field_count` and
  `entry_field_name` capabilities, added in keepass-rs by the change
  *the-host-offers-the-expiry-the-fields-and-the-unlock*. The values
  are read with the `entry_field` that is already in the table. The
  plugin is built against an interface that names them (version 11)
  and finds them absent on an interface that does not.
- **The plugin's own code:** `protocol.rs` (the answer's entry, and
  the member it carries), `handlers.rs` (the fields of an entry, and
  the encryption of them), `settings.rs` (the options), `host.rs` and
  `database.rs` (the calls over the host's table and the double for
  them), `lib.rs` (the options the dialog offers).
- **The tests:** the double for the database grows the fields of an
  entry, so the tests can have an entry that carries fields of its
  own.
- **The release:** the plugin is built against the keepass-rs tag that
  carries the capabilities. The tag in `Cargo.toml`'s
  `[package.metadata.keepasshttp]` moves with the release.

## Out of scope

- **The password in the fields.** The reference sends the entry's
  password a second time, under the name "Password", when its "only
  the KPH fields" rule is off. The plugin does not, and the design
  says why.
- **The standard fields.** The answer carries the title, the user name
  and the password already, under the names the protocol gives them.
- **Resolving the references in a field's value.** The reference
  compiles `{REF:…}` and the rest of KeePass's string language into
  the value it sends. The plugin sends the value as it is; that is a
  language of its own and a change of its own.
- **The other options the interface cannot carry** — searching every
  open database. It has a change of its own, or none at all: there is
  one database per process.
