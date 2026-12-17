# Tasks

## 1. The table

- [x] 1.1 Take the `icon` row out of the table of the protocol's
  requests, and check the table that is left against the request
  types the plugin answers — the seven in `src/protocol.rs` — so that
  every row is a request the plugin serves; verify by reading the two
  lists side by side, and by finding no row in the README that names
  a request the plugin does not answer.
- [x] 1.2 Leave the `unlock` row alone, and record in the change's
  notes that the change that adds the unlock writes that row; verify
  that the row still reads as it does today. — The row was written by
  the change that adds the unlock, and it turned out not to name a
  request: the protocol's requests carry a `TriggerUnlock` member, and
  there is no request that serves an unlock. It is gone with the
  `icon` row, and the unlock is written up in the list of the
  capabilities and in the section that tells a user what the plugin
  does.

## 2. The version

- [x] 2.1 Rewrite the sentence that says the interface is at version
  8, so that it names the version that named each of the four
  capabilities the plugin uses, and says what version 9 and version
  10 named; verify by reading the sentence against the interface's own
  changelog, and by finding no other sentence in the README that
  names the interface's current version.
- [x] 2.2 Check the rest of the README for the same drift — every
  mention of a version — and leave the ones that name the version that
  named a capability the plugin needs; verify that the sentence about
  needing version 8 for the protection of a written value still holds,
  and that no other sentence is about the interface's current
  version.

## 3. The check

- [x] 3.1 Add a check to the repository's own scripts that the
  README's table of the protocol's requests holds exactly the request
  types the plugin answers, so that the table cannot drift again;
  verify that the check passes now, and that it fails when a row is
  added to the README that names no request type.
