# protocol Specification

## Purpose

Holds the KeePassHTTP exchange the plugin serves: the transport it
answers on, the shapes of the requests and the answers, the encryption
they carry, and the rule that decides which entries a request finds.

## Requirements

### Requirement: The plugin serves the protocol on the loopback interface

The plugin SHALL answer the protocol on the loopback interface, on the
port the reference plugin uses unless the user has chosen another, and
SHALL NOT answer on any other interface.

A request SHALL be a JSON object in the body of an HTTP POST, and an
answer SHALL be a JSON object with the content type `application/json`.

#### Scenario: A client asks the plugin something

- **WHEN** a client sends a request in the body of a POST
- **THEN** the plugin answers with a JSON object, with the content type
  `application/json`

#### Scenario: The body is not a JSON object

- **WHEN** a client sends a body that is not a JSON object
- **THEN** the plugin answers with a failure, and no credential

#### Scenario: The listener is bound

- **WHEN** the plugin binds its listener
- **THEN** it binds the loopback interface, and no other

### Requirement: Every request names its type

A request SHALL carry the type of the request in a field named
`RequestType`, and the plugin SHALL serve the types the protocol
defines: `test-associate`, `associate`, `get-logins`,
`get-logins-count`, `get-all-logins`, `set-login` and
`generate-password`.

A request of a type the protocol does not define SHALL be answered with
an error, and the plugin SHALL NOT carry out what it asks for.

#### Scenario: A request of a type the protocol defines

- **WHEN** a client sends a request of a type the protocol defines
- **THEN** the plugin answers it

#### Scenario: A request of a type the protocol does not define

- **WHEN** a client sends a request of a type the protocol does not
  define
- **THEN** the plugin answers with an error, and carries out nothing

### Requirement: A request is verified against the client's key

A request that carries the identifier of a key SHALL be verified
against the key the plugin holds for that identifier: the plugin SHALL
decrypt the request's verifier with the key and the request's nonce,
and SHALL compare what comes out with the request's nonce. The
comparison SHALL take the same time whether it matches or not.

A request that does not verify SHALL be answered with a failure, and
the plugin SHALL NOT carry out what it asks for.

#### Scenario: A request that verifies

- **WHEN** a client sends a request whose verifier decrypts, with the
  key the plugin holds, to the request's nonce
- **THEN** the plugin carries out what the request asks for

#### Scenario: A request that does not verify

- **WHEN** a client sends a request whose verifier does not decrypt to
  the request's nonce
- **THEN** the plugin answers with a failure, and carries out nothing

#### Scenario: A request for a key the plugin does not hold

- **WHEN** a client sends a request naming a key the plugin does not
  hold
- **THEN** the plugin answers with a failure, and carries out nothing

### Requirement: The encrypted fields are encrypted with the client's key

The encrypted fields of a request SHALL be encrypted with the key the
plugin holds for the client, using the request's nonce as the
initialisation vector, and the plugin SHALL decrypt them before it acts
on them. The cipher SHALL be AES in CBC mode with PKCS#7 padding and a
256-bit key.

An answer SHALL carry a nonce of its own, different from the request's,
and every encrypted field in it SHALL be encrypted with that nonce and
the same key, so that the client can decrypt the answer.

#### Scenario: The plugin acts on the URL it decrypts

- **WHEN** a client sends a request whose URL was encrypted with the
  key the plugin holds
- **THEN** the plugin acts on the URL it decrypts

#### Scenario: The client decrypts the answer

- **WHEN** the plugin answers a request
- **THEN** every encrypted field in the answer decrypts with the
  client's key and the answer's own nonce, and the answer's nonce
  differs from the request's

### Requirement: An answer carries the fields it has

An answer SHALL carry the type of the request it answers, whether the
request was carried out, the identifier of the key it was carried out
with, the plugin's own version, and the identity of the database. It
SHALL carry the number of entries it found, and the entries themselves,
for the request types that return them.

A field the answer does not have SHALL NOT be written, so that a client
that reads an absent field reads it as absent rather than as an empty
value.

#### Scenario: The answer names the request it answers

- **WHEN** the plugin answers a request
- **THEN** the answer carries the request's type

#### Scenario: An answer that found nothing

- **WHEN** the plugin answers a request that found no entry
- **THEN** the answer carries no entries, and the number of entries it
  found is absent

#### Scenario: The answer carries the database's identity

- **WHEN** the plugin answers a request
- **THEN** the answer carries the identity of the database the plugin
  is serving

### Requirement: A request's URL is matched against the entries' hosts

The plugin SHALL find the entries a request's URL matches by comparing
the request's host with the host of each entry's URL, and with the host
of the entry's title when the title carries a URL. An entry matches
when the request's host is the entry's host, or when it ends with the
entry's host preceded by a dot.

The plugin SHALL NOT find an entry the request's host does not end with
at a domain boundary, so that a request for `notexample.com` does not
find the entry for `example.com`.

#### Scenario: A request finds the entry for its host

- **WHEN** a client asks for a URL whose host is `example.com`
- **THEN** the plugin finds the entry whose URL carries that host

#### Scenario: A host that only ends in the same letters

- **WHEN** a client asks for a URL whose host is `notexample.com`
- **THEN** the plugin does not find the entry whose URL carries
  `example.com`

### Requirement: The plugin looks for the entries of every host above

The plugin SHALL look for the entries of the request's host and of every
host above it, so that an entry for `example.com` is found by a request
for `login.mail.example.com`.

#### Scenario: A request finds the entry for the host above it

- **WHEN** a client asks for a URL whose host is `login.example.com`
- **THEN** the plugin finds the entry whose URL carries `example.com`

#### Scenario: A request finds the entry for the host above that

- **WHEN** a client asks for a URL whose host is `login.mail.example.com`
- **THEN** the plugin finds the entry whose URL carries `example.com`

### Requirement: A client tests a key it holds

The `test-associate` request SHALL be answered with the key's
identifier and the plugin's success when the client holds a key the
plugin knows, and with the plugin's failure otherwise.

#### Scenario: The client holds a key the plugin knows

- **WHEN** a client sends `test-associate` with a key the plugin holds
- **THEN** the plugin answers that the key is good, and names it

#### Scenario: The client holds no key

- **WHEN** a client sends `test-associate` with a key the plugin does
  not hold
- **THEN** the plugin answers that the key is not good

### Requirement: A client associates a key with the plugin

The `associate` request SHALL carry a key the client has chosen, and
the plugin SHALL ask the user to name it. The plugin SHALL keep the
key under that name, and SHALL answer with the name the user gave it.

A client that names a key the plugin already holds SHALL be asked
whether it may replace it, and the plugin SHALL NOT replace it unless
the user says so.

#### Scenario: The user names the key

- **WHEN** a client sends `associate`
- **THEN** the plugin asks the user to name the key, keeps it under
  that name, and answers with the name

#### Scenario: The user does not name the key

- **WHEN** a client sends `associate` and the user does not name the
  key
- **THEN** the plugin keeps no key, and answers that it failed

#### Scenario: The name is taken

- **WHEN** a client sends `associate` naming a key the plugin already
  holds
- **THEN** the plugin asks the user whether it may replace the key, and
  keeps the old one unless the user says so

### Requirement: A client asks for the entries a URL matches

The `get-logins` request SHALL be answered with the entries the
request's URL matches, and the `get-logins-count` request with the
number of them.

An entry SHALL carry the title, the user name, the password and the
entry's identifier, and the plugin SHALL answer with the entries it is
allowed to hand over.

#### Scenario: A client asks for logins

- **WHEN** a client sends `get-logins` for a URL
- **THEN** the plugin answers with the entries that URL matches and
  that the user has allowed

#### Scenario: A client asks how many there are

- **WHEN** a client sends `get-logins-count` for a URL
- **THEN** the plugin answers with the number of entries that URL
  matches

#### Scenario: A URL that matches nothing

- **WHEN** a client sends `get-logins` for a URL that matches no entry
- **THEN** the plugin answers with no entries, and carries out the
  request

### Requirement: The entries that have expired are not answered with

The plugin SHALL NOT answer with an entry that has expired, when the
option that hides them is on.

An entry SHALL be hidden before the user is asked about it, so that an
expired entry is never part of the question, and it SHALL NOT be
counted among the entries a request would be given.

The plugin SHALL hide the entries that have expired only when the host
can say which have.

#### Scenario: An entry that has expired

- **WHEN** the option that hides the expired entries is on and an entry
  a request matches has expired
- **THEN** the plugin does not answer with that entry, and does not
  count it

#### Scenario: The user is not asked about an expired entry

- **WHEN** the option that hides the expired entries is on and an entry
  a request matches has expired
- **THEN** the question the user is asked does not name that entry

#### Scenario: The option is off

- **WHEN** the option that hides the expired entries is off
- **THEN** the plugin answers with the expired entries as it does with
  the others

#### Scenario: The host cannot say which entries have expired

- **WHEN** the host does not tell the plugin whether an entry has
  expired
- **THEN** the plugin hides nothing, and does not offer the option

### Requirement: A client lists every entry that looks like a URL

The `get-all-logins` request SHALL be answered with the entries whose
title or URL looks like a domain or a URL, and each of them SHALL
carry the title, the user name and the entry's identifier. The answer
SHALL NOT carry any entry's password.

#### Scenario: A client asks for all logins

- **WHEN** a client sends `get-all-logins`
- **THEN** the plugin answers with the entries whose title or URL looks
  like a domain or a URL, and with no password

### Requirement: An answer carries the entries' own fields

The plugin SHALL answer with an entry's own fields when the option
that answers with them is on.

The fields SHALL be the ones the user added to the entry, and not the
ones the answer already carries under the names the protocol gives
them. Each field SHALL be reported as a key and a value, and both
SHALL be encrypted under the nonce the answer names, the way the
other members of the answer are.

#### Scenario: The fields of an entry

- **WHEN** the option that answers with the entries' own fields is on
  and an entry the answer carries has fields of its own
- **THEN** the answer carries those fields, as a key and a value, and
  both are encrypted under the nonce the answer names

#### Scenario: The fields of the standard fields

- **WHEN** the option that answers with the entries' own fields is on
- **THEN** the answer does not carry the title, the user name or the
  password a second time, under the names of the fields

#### Scenario: The option is off

- **WHEN** the option that answers with the entries' own fields is off
- **THEN** the answer carries no fields

### Requirement: The request that asks for every entry carries no fields

The plugin SHALL answer with no fields for the request that asks for
every entry that looks like a URL, whatever the option says.

The plugin SHALL answer with no fields when the host cannot say what
fields an entry carries, and SHALL NOT offer the option then.

#### Scenario: The request that asks for every entry

- **WHEN** a client asks for every entry that looks like a URL
- **THEN** the answer carries no fields, whatever the option says

#### Scenario: The host cannot say what fields an entry carries

- **WHEN** the host does not tell the plugin what fields an entry
  carries
- **THEN** the plugin answers with no fields, and does not offer the
  option

### Requirement: The fields that are answered with are narrowed by their names

The plugin SHALL answer only with the fields whose name begins with
`KPH: ` when the option that narrows them is on, and the prefix
SHALL be stripped from the name that is answered with.

The fields that are answered with SHALL be ordered by their name.

#### Scenario: The fields are narrowed

- **WHEN** the option that narrows the fields is on
- **THEN** the plugin answers only with the fields whose name begins
  with `KPH: `, and the name is answered with without the prefix

#### Scenario: The fields are not narrowed

- **WHEN** the option that narrows the fields is off
- **THEN** the plugin answers with every field of its own that the
  entry carries

### Requirement: A client saves a password

The `set-login` request SHALL be answered with the plugin's success
when the password was written, and with its failure when it was not.
The plugin SHALL write the user name and the password the request
carries onto the entry the request names, or into a new entry when the
request names none.

#### Scenario: A client saves a password

- **WHEN** a client sends `set-login` for a URL
- **THEN** the plugin answers that it succeeded, and the entry holds
  the user name and the password the request carried

#### Scenario: The user does not allow the replacement

- **WHEN** a client sends `set-login` and the user does not allow the
  password to be replaced
- **THEN** the entry keeps the password it had, and the plugin answers
  that it failed

### Requirement: The user is asked before a password is replaced

The plugin SHALL ask the user before it replaces a password that
differs from the one the entry carries, unless the user has said that
it need not ask, and SHALL NOT replace the password when the user says
no.

#### Scenario: The user allows the replacement

- **WHEN** a client sends `set-login` for an entry whose password
  differs, and the user allows it
- **THEN** the entry carries the password the request carried

#### Scenario: The user does not allow the replacement

- **WHEN** a client sends `set-login` for an entry whose password
  differs, and the user does not allow it
- **THEN** the entry keeps the password it had

### Requirement: A new entry is put in a group of the plugin's own

A new entry SHALL carry the user name and the password the request
carries and the URL the request carries, and SHALL be put in a group of
the plugin's own.

#### Scenario: A client saves a password that is not there yet

- **WHEN** a client sends `set-login` naming no entry
- **THEN** the plugin creates an entry in its own group, carrying the
  user name, the password and the URL the request carried

### Requirement: A client asks for a password to be generated

The `generate-password` request SHALL be answered with one entry,
carrying the generated password, the number of bits the password is
worth, and the request's type as the entry's title.

#### Scenario: A client asks for a password

- **WHEN** a client sends `generate-password`
- **THEN** the plugin answers with one entry carrying a generated
  password, and the number of bits it is worth

### Requirement: An answer carries a verifier

An answer that reports that the request was carried out SHALL carry a
verifier: the answer's own nonce encrypted with the client's key, so
that the client can tell that the answer came from the plugin that
holds its key.

An answer that reports a failure SHALL NOT carry a verifier.

#### Scenario: The answer proves the plugin holds the key

- **WHEN** a client sends a request it has signed, and the plugin
  carries the request out
- **THEN** the answer carries a verifier that decrypts, with the
  client's key and the answer's nonce, to the answer's nonce

#### Scenario: The answer reports a failure

- **WHEN** the plugin answers that it could not carry out the request
- **THEN** the answer carries no verifier

### Requirement: The plugin says that the database is closed

The plugin SHALL answer a request that arrives when no database is open
with the status 503, and with an error that says the database is not
open, so that a client can tell a closed database from a server that is
not there.

#### Scenario: No database is open

- **WHEN** a client sends a request and no database is open
- **THEN** the plugin answers with the status 503, and with an error
  that says the database is not open

#### Scenario: A database is open

- **WHEN** a client sends a request and a database is open
- **THEN** the plugin answers with the status 200

### Requirement: A client can ask for the database to be unlocked

The plugin SHALL ask the host to have the user unlock the database
when a request arrives while no database is open and the request asks
for it, and SHALL ask when the user has said the plugin should always
ask.

The plugin SHALL NOT wait for the user: it SHALL answer the request at
once, with the status that says the database is not open, and the
client asks again.

A host that cannot be asked SHALL be left alone: the plugin answers
the request as it would have without the unlock.

#### Scenario: The client asks for the unlock

- **WHEN** a client sends a request that asks for the database to be
  unlocked and no database is open
- **THEN** the plugin asks the host to have the user unlock the
  database, and answers with the status that says the database is not
  open

#### Scenario: The user has said the plugin should always ask

- **WHEN** a client sends a request, no database is open, and the
  option that asks for the unlock is on
- **THEN** the plugin asks the host to have the user unlock the
  database

#### Scenario: The client does not ask for the unlock

- **WHEN** a client sends a request that does not ask for the unlock
  and the option is off
- **THEN** the plugin asks nothing, and answers with the status that
  says the database is not open

#### Scenario: The host cannot be asked

- **WHEN** a client sends a request that asks for the unlock and the
  host does not offer the unlock
- **THEN** the plugin asks nothing, and answers with the status that
  says the database is not open

### Requirement: The questions about a client's key and password carry the answer the reference carries

The plugin SHALL ask the user whether a key whose name is already there
may be replaced, and whether a password that differs from the one the
entry carries may be written, and both questions SHALL carry the answer
"yes" by default, so that the user who answers them with the button
that says OK does the thing the question was about.

#### Scenario: The user answers the default about a key

- **WHEN** a client offers a key whose name is already there, and the
  user answers the question with the answer it carries by default
- **THEN** the plugin replaces the key, and answers that it did

#### Scenario: The user says that the key may not be replaced

- **WHEN** a client offers a key whose name is already there, and the
  user says that the key may not be replaced
- **THEN** the plugin keeps the old key, and answers that it did not

#### Scenario: The user answers the default about a password

- **WHEN** a client sends a password that differs from the one the entry
  carries, and the user answers the question with the answer it carries
  by default
- **THEN** the entry carries the password the request carried

#### Scenario: The user says that the password may not be written

- **WHEN** a client sends a password that differs from the one the entry
  carries, and the user says that the password may not be written
- **THEN** the entry keeps the password it had

### Requirement: The entries are matched against the request's second URL

A request MAY carry a second URL — the URL the form is submitted to.
Where it does, the plugin SHALL measure how well each entry matches
against that second URL, and where it does not, against the URL the
request asked for.

#### Scenario: The request carries a second URL

- **WHEN** a client asks for the entries of a URL and carries the URL
  the form is submitted to
- **THEN** the plugin measures how well each entry matches against
  that second URL, and answers with the entries that match it best

#### Scenario: The request carries no second URL

- **WHEN** a client asks for the entries of a URL and carries no second
  URL
- **THEN** the plugin measures how well each entry matches against the
  URL the request asked for
