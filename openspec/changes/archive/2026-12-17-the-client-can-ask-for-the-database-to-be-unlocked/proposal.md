# Proposal

## Why

The protocol's requests carry a `TriggerUnlock` member, and the
reference plugin opens the application's unlock dialog when a request
sets it: the client asks for the database to be unlocked, and the
reference carries on and answers the request with the database still
locked, so the client retries.

The plugin reads the member and drops it. The interface had no way to
ask the user to unlock anything, so the plugin could only say no; the
interface now offers the host's own unlock, and the plugin can ask
for it.

## What Changes

- **The plugin asks the host to have the user unlock the database**
  when the database is closed and the request asks for it, or when the
  user has said the plugin should always ask.

- **The plugin answers the request as it does today** — with the 503
  that says the database is not open — because the user has not
  answered yet. The client retries, as the reference's client does.

- **A new option**, `unlock-database-request`, defaulting to false
  the way the reference's `KeePassHttp_UnlockDatabaseRequest` does: the
  plugin asks for the unlock on every request while the database is
  closed, whether the client asked for it or not.

- **The option is offered only when the host has the capability.** A
  host that does not have it cannot be asked, so the plugin does not
  offer the option and says nothing about it.

## The parts of the protocol this touches

- **`TriggerUnlock`** — the request member the plugin reads and now
  acts on. The member is read the way the plugin reads every member:
  exactly, then ignoring the case, and whatever the client sent it as.
- **The answer to a request made while the database is closed** — the
  status stays 503 and the body still says the database is not open.
  Nothing else about the answer changes.
- **No other request type changes.** The other six are answered
  exactly as they are today.

## Capabilities

### New Capabilities

- None. The concern is the one the plugin's own protocol capability
  already holds.

### Modified Capabilities

- `protocol`: a client can ask for the database to be unlocked, and the
  plugin asks the host for it.
- `configuration`: the plugin offers the option that asks for the
  unlock, when the host can carry it.

## Impact

- **The interface:** the host's `unlock_database` capability, added in
  keepass-rs by the change *the-host-offers-the-expiry-the-fields-and-the-unlock*.
  The plugin is built against an interface that names it (version 11)
  and finds it absent on an interface that does not.
- **The plugin's own code:** `handlers.rs` (the answer to a request
  made while the database is closed), `settings.rs` (the option, and
  the options the host can carry), `host.rs` and `database.rs` (the
  call over the host's table), `lib.rs` (the options the dialog
  offers).
- **The tests:** the doubles in `database.rs` grow a record of the
  unlock that was asked for, so the tests can see that it was asked
  for once and not otherwise.
- **The release:** the plugin is built against the keepass-rs tag that
  carries the capability. The tag in `Cargo.toml`'s
  `[package.metadata.keepasshttp]` moves with the release.

## Out of scope

- **Waiting for the user.** The plugin does not block until the
  database is unlocked: it asks, answers 503, and the client retries.
  The reference does the same.
- **The unlock dialog itself.** It is the application's own, and the
  application shows it.
- **Unlocking the database for the user without being asked.** The
  plugin asks only when the client asked or when the user turned the
  option on.
- **The other options the interface cannot carry** — searching every
  open database, hiding the entries that have expired, and answering
  with the entries' own fields. Each has a change of its own.
