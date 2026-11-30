# Proposal

## Why

The plugin asks the user once for **every entry** a request matches,
where the reference asks once for **all of them together**.

A URL that matches three entries — a personal account, a work account
and an old account the user has not deleted — puts three dialogs in
front of the user, one after the other, for a single request. The
user answers the same question three times about the same site, and
the plugin has no way to say "all of these, please" in one go.

The plugin's own specification already describes the reference's shape:
*"The question the plugin asks SHALL name the client, SHALL list the
entries the plugin found."* The implementation lists one entry. The
code and the specification disagree, and the reference settles which
of the two is right.

## What Changes

- **The plugin asks the user once about a request, and the question
  lists every entry the decision is about** — every entry the request
  matched that the user has not already allowed. A URL that matches
  three entries is one question with three entries in it.

- **One decision covers all of them.** Where the user allows the
  entries, every one of them is handed over; where the user denies
  them, none of them is. The decision is remembered on each of the
  entries, as the reference remembers it on each of them. An entry the
  user has already allowed is handed over whatever the answer is.

- **A request that hands no credential over asks the user nothing.**
  `get-logins-count` asks the user today, and the reference does not:
  the reference counts the entries a URL matches and leaves the
  question to `get-logins`. The plugin's own specification says the
  user is asked "before it hands a credential over", and a count
  hands nothing over. A browser extension that polls the count would
  otherwise put a dialog in front of the user on every poll.

The parts of the protocol the change touches are **`get-logins`** and
**`get-logins-count`**, and the access control that decides which
entries they may be given.

## Out of scope

- **The reference's rule that an entry whose *title is* the host needs
  no question.** The reference hands such an entry over without
  asking, on the ground that it is obviously the right one. The plugin
  asks about every entry it has not already been given permission for,
  and keeps asking.

- **`SubmitUrl`, which the plugin parses and throws away.** It is the
  reference's second URL, and the one the "best match" is measured
  against. It is a change of its own.

- **The realm rule, which is the mirror image of the reference's.**
  The reference drops an entry when the *request* carries a realm and
  the entry carries another; the plugin drops it when the *entry*
  carries a realm and the request does not. The plugin's half of the
  rule is a deliberate tightening and stays; the other half is a
  change of its own.

- **The host levels the plugin looks up.** The plugin looks at the
  host and the one above it; the reference looks at every level above
  it. A change of its own.

- **The interface.** The plugin does not change it. The question is
  drawn with the dialog the interface already has: a line of text, a
  choice and a box.

## Capabilities

### New Capabilities

None. The change is about how the plugin asks, and the plugin already
claims what it asks about.

### Modified Capabilities

- `access-control`: the question names the entries the decision is
  about rather than one entry; every entry of a request that the user
  has not already allowed is decided by one question; the decision is
  remembered on each of them; and a request that hands nothing over
  asks nothing.

## Impact

- **`src/handlers.rs`.** The access control is split into the part
  that decides without asking and the part that asks. `the_entries`
  grows a sibling for the requests that hand nothing over.

- **`src/handlers.rs`.** The question lists every entry the decision
  is about. The text it draws grows with the number of entries.

- **`tests/protocol.rs`.** The tests that assert on the question and
  on the decision change: a request that matches several entries asks
  once, and the count asks nothing.

- **The interface, the cipher, the protocol's shapes and the options**
  are as they were. Nothing is added to the wire, and no secret moves.
