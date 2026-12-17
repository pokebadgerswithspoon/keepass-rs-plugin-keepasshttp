# Design

## Context

The reference builds the entries of its answer in
`KeePassHttp/Handlers.cs:479`:

```csharp
if (configOpt.ReturnStringFields)
{
    fields = new List<ResponseStringField>();
    foreach (var sf in entryDatabase.entry.Strings) { ... }
    if (configOpt.ReturnStringFieldsWithKphOnly) {
        if (sf.Key.StartsWith("KPH: ")) fields.Add(new ResponseStringField(sf.Key.Substring(5), sfValue));
    } else {
        fields.Add(new ResponseStringField(sf.Key, sfValue));
    }
    ...
    fields = fields.OrderBy(e2 => e2.Key).ToList();
}
```

Three things are worth reading closely:

- `entry.Strings` holds **every** field of the entry — the title, the
  user name, the password, the URL, the notes and the ones the user
  added. With the "only the KPH fields" rule off, the reference
  answers with the password among them, a second time, under the name
  "Password".
- the "only the KPH fields" rule keeps the fields whose name begins
  with `"KPH: "` and strips those five characters from the name that
  is answered with.
- the fields are **encrypted**, both the key and the value, under the
  answer's own nonce (`Handlers.cs:419`).

The plugin's answer entry carries a name, a login, a password and a
UUID, and the plugin encrypts each of them under the nonce the answer
names (`src/handlers.rs:303`).

The interface now says what fields an entry carries
(`entry_field_count` and `entry_field_name`), and the values are read
with the `entry_field` the plugin already uses for the fields it
knows by name (`src/handlers.rs:616`). The capabilities were added in
keepass-rs by the change *the-host-offers-the-expiry-the-fields-and-the-unlock*.

## Goals / Non-Goals

**Goals:**

- The entries of an answer carry the fields of their own when the user
  has asked for that.
- The fields are encrypted under the answer's nonce, and the answer
  says nothing about them when there are none.
- The two gates the reference has — the option, and the rule that
  narrows the fields by their names — are the plugin's as well.

**Non-Goals**

- The password in the fields, and the standard fields.
- The references in a field's value. The reference compiles
  `{REF:…}` and the rest of KeePass's string language into the value
  it sends; the plugin sends the value as it is. That is a language of
  its own and a change of its own.
- The fields for `get-all-logins`. The reference answers that request
  with no fields, and so does the plugin.

## Decisions

### The fields are the ones the user added, and not the ones the answer already carries

The reference returns every field of the entry, the password among
them, when its narrowing rule is off. The plugin returns the entry's
own fields — the ones the user added — and not the title, the user
name, the password, the URL or the notes.

The alternative, exact fidelity, was considered and rejected. The
answer already carries the title, the user name and the password under
the names the protocol gives them, and the reference's mode sends the
password a second time, under the name "Password", inside a list the
client reads as extra fields. A client that reads the answer's
password and then the answer's "Password" field has the same secret
twice, and the second copy is one a client is more likely to log.

The narrowing costs nothing: the fields the user added are the ones
the reference's default rule returns too, since the standard fields
never begin with `"KPH: "`.

### The prefix is stripped, the way the reference strips it

The reference answers with the name the field has without its five
leading characters (`Substring(5)`). The plugin does the same, so a
client reads `KPH: TOTP` as `TOTP` and a field the user added under
another name is answered with under its own name.

### The fields are ordered by their name

The reference sorts the fields by their key before it answers with
them (`Handlers.cs:515`). The plugin does the same, so that two
clients that ask the same question get the same order.

### The fields are encrypted under the answer's nonce

The reference encrypts the key and the value with the answer's own
nonce, after the nonce is made (`Handlers.cs:412`). The plugin does
the same: the nonce is made before the entries are encrypted, and
every member of an entry — the name, the login, the password, the
UUID and the fields — is encrypted under it.

The fields are left out of the answer entirely when there are none,
the way every absent member is left out.

### Only the request that names a URL answers with fields

The reference builds the fields in `PrepareElementForResponseEntries`,
which only the handler for `get-logins` calls; `get-all-logins`
answers with the name, the login and the UUID and nothing else. The
plugin does the same: `get-all-logins` asks for every entry that
looks like a URL, and the answer carries no fields.

## Secret handling

A field of an entry can hold a secret — a TOTP seed is the one people
keep there — and the plugin treats it as one.

- **The value is not sent in the clear.** It is encrypted under the
  key the client holds, and only a client that has associated with the
  plugin and that the user has allowed the host for ever sees it.
- **The value is held no longer than the other members are.** The
  plugin reads a field's value into a string and encrypts it, exactly
  as it does the password, and drops it with the answer. It is not
  logged, not printed and not put in an error message.
- **The gates are the reference's.** The option is off by default, and
  the narrowing rule is on by default, so a field is answered with
  only when the user has turned the option on *and* has named the
  field with the `KPH: ` prefix. A field the user added without that
  prefix is not answered with unless the user has also turned the
  narrowing rule off — which is the user's own way of saying that
  this field may be shared.

## Risks / Trade-offs

- **A field the user did not mean to share is shared.** → The two
  gates, both off-by-default or on-by-default the reference's way, and
  the fact that the value is encrypted under the client's own key.
- **The plugin reads a secret it does not need.** → It reads only the
  fields of the entries it is answering with, and only when the
  option is on.
- **The reference's clients expect every field.** → The plugin's
  answer carries the fields the reference's default rule carries, and
  a client that wants the others can be given them by the user, who
  names them.
