# Design

## Context

The reference plugin checks the request before it looks at the
database (`KeePassHttp/KeePassHttp.cs:338`):

```csharp
if (request != null && (configOpt.UnlockDatabaseRequest || request.TriggerUnlock == "true") && !db.IsOpen)
```

and when that holds it brings the application's window to the front and
opens KeePass's unlock dialog for the locked database — on the
application's own thread, from the plugin's request thread, through
`win.Invoke`. It then carries on: the database is still locked, so the
request is answered with the 503 that says the database is not open,
and the client comes back.

The plugin reads the `TriggerUnlock` member and drops it
(`src/protocol.rs:100`), and the answer for a closed database is the
503 (`src/handlers.rs:69`).

Two of the plugin's own rules bear on this:

- a plugin's thread must not wait for the window's thread — the plugin
  is unloaded on the window's thread, and the two would wait for each
  other;
- the plugin does not offer the user an option the interface cannot
  carry.

The interface now offers the host's own unlock: the host asks the user,
on the application's thread, and returns at once. The capability was
added in keepass-rs by the change *the-host-offers-the-expiry-the-fields-and-the-unlock*.

## Goals / Non-Goals

**Goals:**

- A client that asks for the unlock gets the user asked, and the
  client can tell the database was not open yet.
- The plugin never waits for the user and never asks twice for one
  request.
- The plugin offers the option only when the host can carry it.

**Non-Goals:**

- Waiting for the user. The plugin answers at once and the client
  retries; the reference does the same.
- The unlock dialog. It is the application's own, and the application
  shows it.
- Unlocking without being asked. The plugin asks when the client asks,
  or when the user turned the option on.
- The other options the interface cannot carry — each has a change of
  its own.

## Decisions

### The plugin asks and answers at once; it does not wait

The reference opens the dialog and carries on; the request ends in a
503 and the client retries. The plugin does the same: it asks the
host, and answers the request with the 503 it answers today.

The alternative — blocking the request's thread until the database is
open — was considered and rejected. The answer to "has the user
unlocked it" arrives on the application's thread, and the plugin's
thread waiting for the window's thread is the deadlock the plugin's
own rules forbid. The client is the thing that retries; it is the
only party that can afford to.

### The request is compared ignoring the case

The reference compares `request.TriggerUnlock == "true"` exactly. The
plugin reads the member the way it reads every member: exactly, then
ignoring the case, and whatever the client sent it as — a boolean is
read as its text, so `"TriggerUnlock": true` is read as `"true"`
(`src/protocol.rs:274`). The comparison is therefore against `"true"`
ignoring the case, and a client that sends `"True"` is understood.

This is the leniency the plugin already shows the reference's members,
and the reference's own README sends the member as a boolean.

### The option is the reference's, and it is off by default

`unlock-database-request` is the reference's
`KeePassHttp_UnlockDatabaseRequest`: while it is on, the plugin asks
the host on every request that arrives while no database is open,
whether the client asked for it or not. It is off by default, like the
reference's.

### The option is offered only when the host can carry it

The plugin's own rule says it does not offer the options the interface
cannot carry, and the unlock is one of them until the host names it.
The plugin already reads the host's interface version for the
protection capability (`src/host.rs:79`), and the same test decides
this one.

This makes the options conditional where they were not: the options
are read with the capabilities in hand, and the dialog lists the
options the host can carry. A host of version 10 is offered the
options it can carry and not the one it cannot.

### The ask happens once per request, before the answer

The ask sits where the reference's does: in the answer, before the
database is looked at and before the 503 is written. A request asks
once — the plugin has one place where it decides to ask, and it does
not ask again for the same request.

A request that arrives while the database is closed cannot be served
whatever it asks for: the key it would be made with lives in the
database, so the plugin cannot find it and cannot answer the request
in any case. The ask is therefore not made on the request's behalf —
it is made so that the *next* request can be served.

## Secret handling

The unlock carries no secret in either direction. The plugin asks the
host and holds nothing: there is no key, no password and no database
entry in the request that asks for the unlock, because none of them
can be read while the database is closed.

The plugin's own secrets are untouched by this change: the key the
client would be verified with is not read on this path, and the
request's nonce and verifier are not used.

## Risks / Trade-offs

- **A client that asks in a loop could nag the user.** → The host
  ignores a request that arrives while its own dialog of that kind is
  open, and the plugin asks once per request. The client is a
  browser extension, and it retries at its own pace.
- **The option asks on every request while the database is closed.**
  → That is what the option is for, and it is off by default. The
  reference's option behaves the same way.
- **The plugin's options become conditional.** → The options are read
  with the capabilities in hand, which is a small change to
  `settings.rs` and the reason the other two changes need it too.

## Cross-platform implications

None. The plugin asks the host, and the host asks its own window. What
crosses the boundary is a call that returns at once; the toolkit is
the application's own.
