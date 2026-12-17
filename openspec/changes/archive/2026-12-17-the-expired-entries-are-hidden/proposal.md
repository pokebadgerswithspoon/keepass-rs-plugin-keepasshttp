# Proposal

## Why

The reference plugin has an option that hides the entries whose expiry
has passed (`KeePassHttp/Handlers.cs:250`), and a user who keeps
expired credentials in the database expects not to be offered them.

The interface did not expose an entry's expiry, so the plugin could not
tell an expired entry from a live one and offered every entry that
matched. The interface now tells a plugin whether an entry has
expired, and the plugin can hide them.

## What Changes

- **A new option**, `hide-expired`, defaulting to false the way the
  reference's `KeePassHttp_HideExpired` does.

- **The entries that have expired are not answered with** when the
  option is on: they are not handed over, and they are not counted.
  The filter sits where the reference's sits — after the entries are
  matched and their schemes are compared, and before the user is
  asked about them — so that an expired entry never reaches the
  question.

- **The option is offered only when the host has the capability.** A
  host that does not have it cannot say whether an entry has expired,
  so the plugin does not offer the option and hides nothing.

## The parts of the protocol this touches

- **`get-logins`** — the entries it answers with, and the count it
  carries.
- **`get-logins-count`** — the number it answers with.
- **`get-all-logins`** is not touched. The reference's expiry filter
  belongs to the matching of a URL, and `get-all-logins` asks for
  every entry that looks like a URL: the reference answers it with
  the expired entries among them, and so does the plugin.
- **No other request type changes**, and no member of the answer
  changes shape.

## Capabilities

### New Capabilities

- None. The concern is the one the plugin's own protocol capability
  already holds.

### Modified Capabilities

- `protocol`: the entries that have expired are not answered with.
- `configuration`: the plugin offers the option that hides them, when
  the host can carry it.

## Impact

- **The interface:** the host's `entry_is_expired` capability, added
  in keepass-rs by the change *the-host-offers-the-expiry-the-fields-and-the-unlock*.
  The plugin is built against an interface that names it (version 11)
  and finds it absent on an interface that does not.
- **The plugin's own code:** `handlers.rs` (the filter, next to the
  scheme filter), `settings.rs` (the option), `host.rs` and
  `database.rs` (the call over the host's table and the double for
  it), `lib.rs` (the options the dialog offers).
- **The tests:** the double for the database grows an expiry, so the
  tests can have an entry that has expired and one that has not.
- **The release:** the plugin is built against the keepass-rs tag that
  carries the capability. The tag in `Cargo.toml`'s
  `[package.metadata.keepasshttp]` moves with the release.

## Out of scope

- **The expiry time itself.** The host answers whether an entry has
  expired and keeps "now" to itself; the plugin is not given a clock.
- **Hiding the expired entries by default.** The option is off by
  default, the way the reference's is.
- **Hiding an expired entry from `get-all-logins`.** The reference
  does not hide them there, and neither does the plugin.
- **The other options the interface cannot carry** — searching every
  open database and answering with the entries' own fields. Each has
  a change of its own.
