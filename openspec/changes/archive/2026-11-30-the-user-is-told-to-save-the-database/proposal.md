# Proposal

## Why

The plugin stores the key it shares with a browser in the open
database, and the file is the user's to write: the plugin cannot save
the database, and the database is written only when the user saves it.

So the key survives only if the user saves. If they do not, the key is
gone when the application closes, the browser's `test-associate` fails,
the browser offers its key again, and the plugin asks the user to name
the client — again, for every session, until the user happens to save.

Two things make that worse than it has to be.

**The plugin writes to the database for requests that hand nothing
over.** The entry the keys are kept in is made when it is *looked for*,
not when it is needed. A browser that has never associated still
sends `test-associate`, and the lookup makes the entry — so the user's
database is marked as changed by every probe, whether or not a key was
ever stored. The reference makes the entry only when a key is kept in
it: `VerifyRequest` asks for the config entry with `create` false, and
only `AssociateHandler` asks for it with `create` true.

**The plugin never says that the database has to be saved.** The
requirement is invisible. The README states it, but the README is not
what the user sees when a browser connects.

## What Changes

- **The plugin does not write to the database to read a key.** The
  entry the keys are kept in is made when a key is kept in it, and a
  request that only reads the keys leaves the database alone.

- **The plugin tells the user to save the database when it keeps a
  key**, and names the client the key belongs to. The requirement
  becomes visible at the moment it applies.

The parts of the protocol the change touches are **`associate`** — the
request that keeps a key — and, for the reading of it, **`test-associate`**
and every other request that names a key.

## Out of scope

- **Saving the database.** The plugin cannot save it: the interface
  has no such capability, and `AGENTS.md` says the file is written when
  the user saves it. The plugin's part is to say so.

- **Keeping the keys somewhere that survives without a save.** The
  plugin's own settings live in the application's configuration file,
  which is plain text. The key is what protects the credentials in
  transit, and in the database it is protected by the master's key.
  Moving it to the configuration file would be a security downgrade,
  and the reference keeps it in the database for the same reason.

- **The application saving the database when it quits.** keepass-rs
  writes the file only on the Save action and on locking the
  workspace; quitting discards the changes. That is the application's
  own business, and it is a change in the application, not here.

- **Anything about the protocol's shapes, the cipher, the access
  control or the options.**

## Capabilities

### New Capabilities

None. The plugin already claims what it keeps its keys in.

### Modified Capabilities

- `configuration`: the entry the keys are kept in is made when a key
  is kept in it and not when one is read; and the user is told to save
  the database when a key is kept.

## Impact

- **`src/database.rs`.** The lookup of the entry the keys are kept in
  splits into a lookup that finds it and a lookup that finds it and
  makes it.

- **`src/handlers.rs`.** The `associate` handler tells the user to
  save the database after it keeps a key.

- **`tests/protocol.rs`.** A test asserts that a request that only
  reads the keys writes nothing to the database, and a test asserts
  that the user is told to save.

- **The interface, the cipher, the protocol's shapes and the options**
  are as they were.
