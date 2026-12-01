# Design

## Context

The plugin keeps two kinds of value in the open database:

| value | what it is | how the reference holds it |
| ----- | ---------- | ------------------------- |
| the key the plugin shares with a client | a secret | protected (`Handlers.cs:616`) |
| the names of the keys the plugin keeps | the labels the user gave | the field's *name* is visible in KeePass anyway |
| the list of allowed and denied hosts | the user's record of their own decisions | in the clear (`Handlers.cs:690`) |

The port wrote all three through the same seam, and the seam wrote
every custom field protected — because the host protects every value
a plugin writes into a custom field, and the plugin had no way to say
otherwise.

The interface now has a way to say otherwise. The
`a-plugin-says-if-a-field-is-protected` change in keepass-rs fills the
host's next reserved slot with a write that names the protection:

```c
int32_t (*entry_set_field_with_protection)(void *state, const char *uuid,
    const char *field, const char *value, int32_t protected);
```

and the interface's version goes to 8.

## Goals / Non-Goals

**Goals:**

- The list of allowed and denied hosts is written in the clear, so that
  the user can read it in KeePass and in the application.
- The key the plugin shares with a client is written protected.
- The plugin keeps working on a host that does not offer the
  capability.

**Non-Goals:**

- The plugin learning what the host thinks of its values. The host
  believes the plugin.
- The reference's protection of a saved credential's URL. That is a
  divergence of its own.
- Removing a field. The interface cannot.

## Decisions

### The seam says how a value is to be held

The `Database` trait gains a method that takes the protection, and the
method that does not take it keeps its meaning: a custom field is
written protected.

```rust
/// Write a field of an entry.
fn set_field(&self, uuid: &Uuid, name: &str, value: &str) -> Result<(), Error>;

/// Write a field of an entry, and say whether the value of a custom
/// field is protected.
fn set_field_with_protection(
    &self,
    uuid: &Uuid,
    name: &str,
    value: &str,
    protected: bool,
) -> Result<(), Error> {
    let _ = protected;
    self.set_field(uuid, name, value)
}
```

*Why a new method and not a parameter on the old one.* The old method
is used for the five fields every entry carries, and the protection
says nothing about them: the host holds the password protected and
the other four in the clear, whatever the plugin says. A parameter
every call site has to answer for a field it has no say over is a
parameter that gets answered carelessly.

*Why the default protects.* The same answer as the host's: a value
whose nature nobody has said is protected is protected. The map the
tests use implements the default, so a test that does not care about
the protection sees the safe one.

### The plugin says what each of its values is

| what the plugin writes | protected? |
| ---------------------- | ---------- |
| the key it shares with a client | yes |
| the names of the keys it keeps | no |
| the list of allowed and denied hosts | no |
| the value written over a key when every key is removed | yes |

*Why the names of the keys are not protected.* They are the labels
the user gave, and the reference keeps them where the user can see
them: the reference's key is a field *named* after the label, and a
field's name is never masked in KeePass. Protecting the list of names
would protect nothing that the reference does not protect.

*Why the value written over a removed key is protected.* Removing a
key leaves the field there with nothing in it — the interface cannot
remove a field. The field was a key's field, and it stays protected:
the plugin removes the key, and it does not also change what the field
looks like.

### A host that is older than version 8 is written to as it was

The host's table carries the interface version it speaks, and the
plugin reads it. When the version is 8 or later, the plugin names the
protection; when it is older, the plugin writes through the seam that
does not, and the host protects the value.

```rust
fn names_the_protection(&self) -> bool {
    // The capability that names the protection is version 8's. A host
    // that is older does not offer it.
    self.api.api().abi_version() >= 8
}
```

*Why the version and not the failure.* A host that does not offer the
capability reports the call as a failure, and a failure is also what
a host that refuses the write reports. Falling back on the failure
would hide a refusal behind a different write. The version names the
capability, and the interface's rule is that the version is what says
which capabilities there are.

*Why the plugin keeps working at all.* The list is the only thing
that is masked on such a host. Everything else the plugin does —
answering the protocol, keeping the key, asking the user — works the
same. A plugin that refused to start would take the whole protocol
away over a masked list.

### The user is told when the host is too old

The plugin cannot write the list in the clear on a host that is older
than version 8, and the user would be left looking at asterisks
without knowing why. The plugin says so when it writes the list.

*Why then, and not at the start.* The list is written when the user
makes a decision, and the plugin is asking the user about it at that
moment. A notification then reaches the user who is looking at the
entry.

*Why not at the start.* The plugin cannot know at the start whether it
will ever write the list: a user who never allows a client is never
shown a masked list, and a notification about a masked list they never
got is a nuisance.

### The rule is in one place

The plugin's seam to the database is a trait of its own, and it is
implemented twice: over the host's table, and over the map the tests
use. The rule about what happens on a host that cannot be told how a
value is to be held is therefore written once, over the trait, and not
twice — once in each implementation:

```rust
pub fn write_field(
    database: &dyn Database,
    uuid: &Uuid,
    name: &str,
    value: &str,
    protected: bool,
) -> Result<(), Error> {
    if database.names_the_protection() {
        return database.set_field_with_protection(uuid, name, value, protected);
    }
    if !protected {
        database.notify("KeePassHTTP", "...");
    }
    database.set_field(uuid, name, value)
}
```

*Why the trait asks whether the host can be told.* The trait is the
seam, and the seam is what knows about the host: only the
implementation over the host's table can answer, and it answers from
the version the table carries.

*Why the notification is raised by the rule and not by the handler.*
The handler says "this value is not a secret"; it does not know what
the host can do about it. The rule knows both, and the user is told
once, in one place.

## Risks / Trade-offs

**[The list of allowed hosts is in the clear in the file]** → It is in
the clear in the reference, and it is the user's record of their own
decisions. The *key* is protected, and the key is the secret.

**[A plugin can now write a secret in the clear]** → The plugin is the
one that says, and the plugin is the one that knows. The host believes
it, and the host cannot tell a plugin's secret from a plugin's policy.

**[The fallback writes the list protected]** → On a host that is older
than version 8, the user cannot read the list. That is the state the
plugin is in today, and the plugin says so rather than pretending.

**[The interface's version moves again]** → It went to 8, and the floor
stays at 6. A plugin built against version 7 is loaded by an
application that speaks version 8.

## Secret-handling impact

The key the plugin shares with a client is written **protected**, in
secret-bearing bytes on the host's side that are zeroized when the
field is dropped, and in the protected form in the file. The list of
allowed and denied hosts and the names of the keys are written **in
the clear**, and neither is a secret: they are the labels the user
gave and the decisions the user made. No secret is printed, logged, or
put in an error message, and the change adds none.
