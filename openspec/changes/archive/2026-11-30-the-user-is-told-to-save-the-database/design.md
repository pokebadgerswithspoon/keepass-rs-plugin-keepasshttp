# Design

## Context

The keys the plugin shares with clients live in the open database, in
the entry titled "KeePassHttp Settings" — one protected field per key,
named by the label the user gave it (`src/database.rs`, `keep_key`).

The database's *file* is the user's to write. The host marks the
database as changed when the plugin writes to it (`model.mark_changed`
in the application's host) and writes nothing else; the file is written
when the user saves. `AGENTS.md` states the rule: *"The file is not
written until the user saves it."*

`settings_entry` is the one function that finds that entry, and it
**makes** the entry when it is not there. `key` — the lookup, on the
path of every request that names a key — calls it.

The application never tells the user the database has unsaved changes:
its own specification says it should (*"so that the user is told the
database has unsaved changes"*), and the window does not do it. The
window writes the file only on the Save action and on locking the
workspace; quitting discards the changes.

## Goals / Non-Goals

**Goals:**

- A request that only reads the keys leaves the open database alone.
- The user learns, at the moment it applies, that the key is in the
  database and that the database has to be saved.

**Non-Goals:**

- Saving the database. The plugin cannot: the interface has no such
  capability, and the file is the user's to write.
- Moving the keys out of the database. The plugin's own settings live
  in the application's configuration file, in plain text; the key would
  leave the protection of the master's key for nothing.
- Changing the application. Whether the application saves on quit is
  the application's own business.

## Decisions

### The entry is made by the write, not by the lookup

The lookup of the entry splits into two: one that finds it, and one
that finds it and makes it. The write — keeping a key — uses the
second; everything else uses the first.

This is the reference's arrangement, and the reference draws the
distinction explicitly:

```csharp
private PwEntry GetConfigEntry(bool create)
{
    ...
    if (entry == null && create)
    {
        entry = new PwEntry(false, true);
        ...
    }
    return entry;
}
```

`VerifyRequest` asks for it with `create` false, so a request that
only looks a key up makes nothing; `AssociateHandler` asks for it with
`create` true, so the entry is made when a key is kept in it.

**Alternative considered.** Make the entry once, when the plugin
starts, and keep it. Rejected: a plugin that starts against a closed
database cannot make it, and a plugin that starts against an open
database would still dirty a database the user never associated
against.

**Alternative considered.** Find the entry by a fixed UUID, the way
the reference does. Not adopted: that is a separate divergence — the
reference's UUID is a constant in its own source, and the plugin finds
the entry by an anchored title search so that an entry the reference
made is found too. The change leaves the lookup as it is.

### Removing every key makes nothing

The menu item that removes every key the plugin keeps finds the entry
and clears it. When the entry is not there, there is nothing to clear,
so nothing is made.

**Alternative considered.** Make the entry and clear it, so that the
item always has something to write. Rejected: it writes to the user's
database to remove something that is not in it.

### The user is told with a notification, not a question

The interface offers the plugin two instruments: a **notification**,
which carries a title and a body and asks nothing, and a **dialog**,
which asks the user something and waits for the answer.

The plugin is not asking the user to do something it can then act on:
it cannot save the database, so there is no answer it could use. A
dialog would block the request thread on an answer that changes
nothing. The notification is the right instrument, and it is the one
the interface gives for exactly this.

The notification names the client, because the user has to know *which*
client will have to associate again:

```
KeePassHTTP
The key for "PHP" is in the open database. Save the database, or the
client will have to associate again.
```

The client label is the label the user typed a moment ago; it is not a
secret.

The notification is queued by the host and shown by the window's tick,
so the request's thread is not held up by it.

The reference does not warn: it relies on KeePass asking to save when
it closes. The application this plugin runs in does not ask, so the
plugin says so itself. That is the whole difference, and it is the
reason the plugin's behaviour differs from the reference here.

**Alternative considered.** Say nothing, and let the README carry the
requirement. Rejected: the README is not in front of the user when a
browser connects, and the requirement is invisible until the key is
already lost.

## Risks / Trade-offs

- **The notification can be missed.** It is a notification, not a
  modal, and the user may be looking at the browser. → The requirement
  is also in the README, and it is in the plugin's specification now,
  so it is written down in more than one place.

- **The user is told on every association.** → An association happens
  once per client, and the notification is the price of the key
  surviving.

- **A browser that probes still writes nothing.** A `test-associate`
  from a client that has never associated reads the database and
  leaves it alone. → The entry is made when a key is kept in it, which
  is the only time it is needed.

## Secret-handling impact

Nothing moves.

The key stays where it was: in the open database, in a protected field
of the entry the plugin keeps its keys in. The plugin does not write
it to the configuration file, and the change does not make the
application's configuration file hold a secret.

The notification carries the client's **label** — the text the user
typed when they named the key — and nothing else. It is not a secret,
and it is not derived from one: the key is never printed, and it is
not in the notification, in an error message, or in a log.

The plugin's part in the secret's life is unchanged: the key is held
for the length of a request and cleared after it, and the write to the
database is the host's, under the model's lock.
