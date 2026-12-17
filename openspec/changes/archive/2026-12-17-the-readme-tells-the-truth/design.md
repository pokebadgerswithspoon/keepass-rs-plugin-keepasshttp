# Design

## Context

The README's status section (`README.md:14`) opens with a table of
the protocol's requests and what each one needs:

```
| protocol request | what it needs | available today |
| --- | --- | --- |
| `test-associate` | the database's identity, to answer with a `Hash` | ✓ |
...
| `icon` | serving an entry's icon | ✗ — not in the interface |
| `unlock` | asking the host to unlock the database | ✗ — not in the interface |
```

Seven of the rows are the protocol's seven request types
(`KeePassHttp/Protocol.cs:70-83`): `test-associate`, `associate`,
`get-logins`, `get-logins-count`, `get-all-logins`, `set-login` and
`generate-password`. The eighth row, `icon`, is not one of them: the
protocol defines no request that serves an icon, and the reference
plugin has no handler for one. `Icon` in the reference is a
`MessageBoxIcon` (`Handlers.cs:597`) and a `PwIcon`
(`Handlers.cs:788`), neither of which is ever on the wire.

The section below the table (`README.md:31`) says:

> Three things the protocol wants that the interface did not have. All
> are **host-side capabilities**, and all fit in the reserved slots the
> interface froze for exactly this purpose — the shape does not
> change, the interface version goes up, and no plugin is refused. The
> interface is at version **8**, and it names them.

and goes on to name four — the identity, the notification, the group,
and the write that says how a value is to be held — the last of them
under "Version 8 names a fourth:".

The interface is at version 10. Version 9 named the registry that
hands a capability's table over, and version 10 named three
capabilities reached through it: the plugin's panel, the host's
surface and the host's selection. The plugin uses none of the three.

## Goals / Non-Goals

**Goals:**

- The table lists the requests the protocol defines, and nothing else.
- The version sentence stays true as the interface grows.

**Non-Goals**

- The features the other changes add. Each of them updates its own
  row and its own entry in the list of the capabilities.
- The rest of the README.

## Decisions

### The `unlock` row goes as well

The `unlock` row was in the table for the same reason the `icon` row
was: it names something the protocol does not define as a request.
The protocol's requests carry a `TriggerUnlock` *member*, and a
client that sets it is asking for the database to be unlocked — that
is a member of a request, not a request of its own.

The row was left to the change that adds the unlock, on the ground
that a row a feature changes is changed by that feature's change. The
change that adds the unlock did write the row — and the row was still
not a row of a table of requests. It is gone now, and the unlock is
written up where it belongs: in the list of the capabilities the
plugin uses, and in the section that tells a user what the plugin
does.

### The version sentence names the versions that named the capabilities

The sentence "the interface is at version 8" is a snapshot, and it
went stale as soon as the interface grew. The durable form names the
version that named each capability: the four capabilities the plugin
uses are version 8's, version 9 named the registry, and version 10
named three capabilities the plugin does not use.

That way the sentence is about the capabilities rather than about the
interface's current version, and the next change that adds a
capability adds a sentence of its own — "version 11 names three
more" — without this one having to be corrected.

### The `icon` row goes, and nothing replaces it

The row said "✗ — not in the interface", which read as "the interface
cannot serve an icon". The truth is stronger: the protocol has no
such request, so there is nothing to serve and no interface that
could. A row that promises a request is not there is worse than a row
that is missing: it puts a feature in the reader's mind that no client
will ever ask for.

The alternative — keeping the row and re-wording it ("the protocol
defines no icon request") — was considered and rejected: a table of
the requests the protocol defines should hold the requests the
protocol defines.

### The check that keeps the table honest

The table is checked by `scripts/check-readme-table`, and the check
runs in the pull request's checks: every row must name a request the
plugin answers, and every request the plugin answers must have a row.
The request types are read out of `src/protocol.rs`, so the check
follows the code rather than a list of its own.

A table that is checked cannot drift: the row that was wrong — the
`icon` one — is the row the check refuses.

### The `unlock` row is left to the change that makes it false

The row was true today: the interface had no way to ask the user to
unlock anything. The change *the-client-can-ask-for-the-database-to-be-unlocked*
turned it into a row that was true then, and it is that change's
business to write it.

Two changes writing the same row is how a row ends up saying two
things; one change writing it is how it ends up saying one. The row
turned out not to be a row of this table at all — see the decision
above.

## Risks / Trade-offs

- **The table no longer mentions the icons.** → Nothing reads the
  table expecting an icon request: the table is a reader's map of the
  protocol, and the protocol has no icon request.
- **The version sentence is longer than it was.** → It is a sentence
  about three versions and one registry, and it does not have to be
  corrected again.
- **The table is checked now, and the check can be wrong.** → The
  check reads the request types out of the code and the rows out of
  the README, and it refuses a row that names no request and a
  request that has no row. It is a check on two lists, and both are
  read from files a reader can see.

## Cross-platform implications

None. The README is the same on every platform.
