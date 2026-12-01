# Proposal

## Why

The plugin keeps the hosts it has allowed and the hosts it has denied
on the entry itself, and the user cannot read them.

The plugin writes that list into a custom field of the entry, and the
host protects every value a plugin writes into a custom field — the
host cannot tell a plugin's secret from a plugin's policy, so it
protects what a plugin writes (`keepass-rs`, the
`a-plugins-write-keeps-a-protected-field-protected` change). So the
list is masked:

```text
Title:      GitHub
UserName:   alice
Password:   ********
KeePassHttp Settings:  **************************************
```

The reference writes the same list **in the clear**:

```csharp
e.Strings.Set(KEEPASSHTTP_NAME, new ProtectedString(false, writer.ToString()));
```

(`KeePassHttp/Handlers.cs:690`.) The list is the user's own record of
what they have allowed and refused, and the reference shows it to them
for the reason a password is shown to no one: it is not a secret.

The user reads their database in KeePass — it is a KeePass file — and
KeePass masks a protected custom field. So the user is left looking at
asterisks, and the one thing the plugin asks them to keep an eye on is
the one thing they cannot see.

The interface now says how a value is to be held. The
`a-plugin-says-if-a-field-is-protected` change in keepass-rs fills a
reserved slot of the host's table with a write that names the
protection, and the interface's version goes to 8. The plugin can now
say that its list is not a secret.

## What Changes

- **The plugin's own seam to the database gains the choice.** The
  trait the handlers are written over says how a value is to be held,
  and the plugin says what each of its values is.

- **The list of allowed and denied hosts is written in the clear.** It
  is the user's record of their own decisions, and the reference shows
  it to them.

- **The key the plugin shares with a client is still protected.** It is
  a secret, and the reference writes it protected
  (`KeePassHttp/Handlers.cs:616`).

- **A host that is older than version 8 is written to as it was.** The
  plugin falls back to the write that protects what it writes, so it
  keeps working: the list is masked on such a host, and the plugin
  says so.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `access-control`: the decision the plugin remembers is kept where
  the user can read it.
- `configuration`: the key the plugin shares with a client is protected,
  and the names of the keys are not.

## Impact

- **The parts of the protocol this touches:** none. The wire format
  is untouched; what changes is how the plugin holds its own state in
  the database.
- **The interface:** the plugin uses the capability version 8 names,
  and falls back on a host that does not offer it.
- **The plugin's own crate:** the `Database` trait gains the choice,
  and the two implementations of it — the host's table and the map the
  tests use — are changed with it.

## Out of scope

- **The reference's protection of the URL.** The reference writes a
  saved credential's URL protected
  (`KeePassHttp/Handlers.cs:808`), and this port does not: the URL is
  one of the five fields every entry carries, and the host holds those
  as the model holds them. That is a divergence of its own, and it is
  not touched here.
- **Removing the list from an entry.** The interface cannot remove a
  field, so the plugin writes an empty value over the ones it wants
  gone. The field stays, and that is the same gap keepass-rs records.
- **The plugin's own settings.** They live in the application's
  configuration file, where they are in the clear, and this change does
  not touch them.
- **The interface itself.** The capability the plugin needs was added
  in keepass-rs, in the `a-plugin-says-if-a-field-is-protected`
  change. The plugin uses it; it does not change it.
