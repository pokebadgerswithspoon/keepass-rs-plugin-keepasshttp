# Proposal

## Why

The README is the first thing a reader of this repository sees, and
it says two things that are not true:

- its table of the protocol's requests lists an **`icon`** request —
  a request to serve an entry's icon — and the protocol defines no
  such request. The reference implementation has none either: `Icon`
  in the reference is a `MessageBoxIcon` and a `PwIcon`, never a
  member on the wire. The row promises a feature that no
  implementation of this protocol has ever had.
- it says the interface "is at version **8**". The interface is at
  version 10: version 9 named the registry that hands a capability's
  table over, and version 10 named three capabilities reached through
  it. The plugin uses none of the three, but the sentence names the
  interface's version and it is two versions behind.

## What Changes

- **The `icon` row goes.** The table lists the requests the protocol
  defines, and the protocol defines seven.

- **The `unlock` row goes too.** It is not a request either: the
  protocol's requests carry a `TriggerUnlock` *member*, and there is
  no request that serves an unlock. The unlock is a capability the
  plugin uses, and it is written up as one — in the list of the
  capabilities below, and in the section that tells a user what the
  plugin does.

- **The version sentence names the versions that named the four
  capabilities** the plugin uses, rather than the interface's current
  version — so that it stays true as the interface grows, and does
  not have to be corrected again with every version.

## The parts of the protocol this touches

None. This change touches the documentation of the protocol and the
interface, and not the protocol itself.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- None. No requirement of the plugin's behaviour changes: the
  plugin does the same things it did, and the README now says so.
  The change's `.openspec.yaml` says `skip_specs: true`, because a
  document that was wrong is not a behaviour.

## Impact

- **The README only.** No code, no specification, no test.
- **The other three changes** in this repository update the table and
  the list of the capabilities as they add their own, and this change
  does not touch what they will touch.

## Out of scope

- **The features themselves.** The unlock, the expiry and the entries'
  own fields each have a change of their own.
- **The `unlock` row.** It is true today, and the change that makes
  it false changes it.
- **The release machinery**, the building, the installing and the
  using: the README's other sections say nothing about the interface's
  version, and are left alone.
