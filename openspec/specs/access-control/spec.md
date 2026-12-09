# access-control Specification

## Purpose

Holds what the plugin does before it hands a credential over: the
decision it asks the user for, the answer it remembers, and what it
tells the user once the credential has gone.

## Requirements

### Requirement: The user is asked before a credential is handed over

The plugin SHALL ask the user before it hands a credential to a client,
unless the user has already said that the client may have it, or every
host the request names is settled.

The entries it found SHALL be handed over only if the user allows them,
and SHALL NOT be handed over if the user denies them or does not
answer.

#### Scenario: The user allows the client

- **WHEN** a client asks for a credential the user has not allowed it
  before
- **THEN** the plugin asks the user, and hands the credential over when
  the user allows it

#### Scenario: The user denies the client

- **WHEN** a client asks for a credential and the user denies it
- **THEN** the plugin hands no credential over

#### Scenario: The user has already allowed the client

- **WHEN** a client asks for a credential and every host the request
  names is settled
- **THEN** the plugin hands it over without asking

### Requirement: The question names the client and the entries

The question the plugin asks SHALL name the client, SHALL list the
entries the decision is about, and SHALL offer the user the choice to
allow or to deny.

#### Scenario: The question is asked

- **WHEN** the plugin asks the user about a credential
- **THEN** the question names the client and lists the entries the
  decision is about

### Requirement: The plugin asks the user one question at a time

The plugin SHALL ask the user at most one question at a time, so that
a question it asks is never confused with another.

#### Scenario: Two clients ask at once

- **WHEN** two clients ask for credentials while the user is answering
  the first
- **THEN** the plugin asks about the second only once the first has
  been answered

### Requirement: The decision is remembered on the entry

The plugin SHALL keep the hosts it has allowed and the hosts it has
denied on the entry itself, so that the decision holds for the next
request and for the entry's other fields.

The plugin SHALL remember the decision on each of the entries the
question was about, and SHALL remember it only when the user has said
to remember it, and SHALL NOT remember it otherwise.

Where a request names two hosts, the plugin SHALL remember both of
them.

#### Scenario: The user remembers the decision

- **WHEN** the user allows a client and says to remember it
- **THEN** every entry the question was about carries the host among
  the hosts it has allowed

#### Scenario: The user remembers a refusal

- **WHEN** the user denies a client and says to remember it
- **THEN** every entry the question was about carries the host among
  the hosts it has denied

#### Scenario: The user does not remember the decision

- **WHEN** the user allows a client and does not say to remember it
- **THEN** no entry carries a record of the host

#### Scenario: Both of the request's hosts are remembered

- **WHEN** the user allows a request that names two hosts and says to
  remember it
- **THEN** every entry the question was about carries both hosts among
  the hosts it has allowed

### Requirement: The list of allowed and denied hosts is in the clear

The plugin SHALL write the hosts it has allowed and the hosts it has
denied in the clear, so that the user can read them in the database.

The list is the user's own record of the decisions they have made, and
it is not a secret: the key the plugin shares with a client is the
secret, and that is held protected.

#### Scenario: The list is written in the clear

- **WHEN** the plugin remembers a decision on an entry
- **THEN** the list of allowed and denied hosts is written in the
  clear, and the user can read it in the database

#### Scenario: The list is read back

- **WHEN** the plugin reads the list of an entry
- **THEN** it reads the list it wrote

### Requirement: A host that is too old masks the list

A host that does not offer the choice SHALL be written to as it was,
and the list on such a host is protected, and the user SHALL be told
that the host is too old for the list to be readable.

#### Scenario: The host is too old

- **WHEN** the plugin remembers a decision on a host that does not
  offer the choice
- **THEN** the list is written protected, and the user is told that
  the host is too old for the list to be readable

### Requirement: A realm narrows what a request may be given

A request MAY carry a realm, and an entry MAY carry a realm of its own.
When both carry one, the plugin SHALL hand the entry over only if the
two realms are the same.

An entry that carries a realm SHALL NOT be handed to a request that
carries no realm.

#### Scenario: The realms are the same

- **WHEN** a client asks with a realm and the entry carries that realm
- **THEN** the plugin may hand the entry over

#### Scenario: The realms are not the same

- **WHEN** a client asks with a realm and the entry carries a different
  one
- **THEN** the plugin does not hand the entry over

### Requirement: The user is told when a credential has been handed over

The plugin SHALL tell the user when it has handed a credential to a
client, naming the client and the entries it handed over.

The plugin SHALL NOT tell the user when it handed nothing over.

#### Scenario: A credential is handed over

- **WHEN** the plugin hands a credential to a client
- **THEN** the user is told which client it was and which entries it
  was

#### Scenario: Nothing was handed over

- **WHEN** the plugin hands no credential over
- **THEN** the user is told nothing

### Requirement: The entries of a request are decided together

The plugin SHALL ask the user about every entry of a request that the
user has not already allowed, in one question, and SHALL NOT ask a
second question about the same request.

Where the user allows the entries, the plugin SHALL hand every one of
them over. Where the user denies them, the plugin SHALL hand none of
them over.

An entry the user has already allowed SHALL be handed over whatever
the user decides about the other entries.

#### Scenario: A request matches several entries

- **WHEN** a client asks for a URL that matches several entries the user
  has not allowed before
- **THEN** the plugin asks the user once, and the question lists every
  one of those entries

#### Scenario: The user allows the entries

- **WHEN** the plugin asks about several entries and the user allows
  them
- **THEN** every one of them is handed over

#### Scenario: The user denies the entries

- **WHEN** the plugin asks about several entries and the user denies
  them
- **THEN** none of them is handed over

#### Scenario: Some of the entries are already allowed

- **WHEN** a client asks for a URL that matches an entry the user has
  already allowed and an entry the user has not
- **THEN** the plugin asks about the entry the user has not, and hands
  both of them over when the user allows it

#### Scenario: A request that needs no question

- **WHEN** a client asks for a URL whose entries the user has already
  allowed
- **THEN** the plugin asks the user nothing, and hands them over

### Requirement: A request that hands nothing over asks the user nothing

The plugin SHALL NOT ask the user about a request that hands no
credential over. The request for the number of the entries a URL
matches hands nothing over, and the plugin SHALL answer it with the
number of the entries it would hand over, without asking.

#### Scenario: The number of the entries is asked for

- **WHEN** a client asks how many entries a URL matches
- **THEN** the plugin answers with the number, and asks the user
  nothing

#### Scenario: The entries a URL matches need a decision

- **WHEN** a client asks how many entries a URL matches, and the user
  has not allowed those entries before
- **THEN** the plugin answers with the number of the entries it would
  hand over, and asks the user nothing

### Requirement: A request's second URL narrows what it may be given

Where a request carries a second URL — the URL the form is submitted
to — the plugin SHALL hold the entry against the host of that URL as
well as against the host the request asked for.

An entry whose deny list carries either of the request's hosts SHALL
NOT be handed over.

#### Scenario: The second URL's host is allowed

- **WHEN** a request carries a second URL whose host the entry's allow
  list carries
- **THEN** that host is settled, and the entry is handed over without
  asking only when the host the request asked for is settled too

#### Scenario: The second URL's host is denied

- **WHEN** a request carries a second URL whose host the entry's deny
  list carries
- **THEN** the plugin hands the entry over to no one

#### Scenario: The request's host is denied

- **WHEN** a request carries no second URL and the entry's deny list
  carries the host the request asked for
- **THEN** the plugin hands the entry over to no one

### Requirement: The question names the host of the second URL

Where a request carries a second URL, the question the plugin asks
SHALL name the host of that second URL rather than the host the
request asked for.

#### Scenario: The question is asked

- **WHEN** the plugin asks the user about a credential and the request
  carries a second URL
- **THEN** the question names the host of that second URL

### Requirement: A new entry carries the host of the request's second URL

Where a client saves a password and the request carries a second URL
whose host is not the host the request asked for, the new entry SHALL
carry that host among the hosts it has allowed.

#### Scenario: A new entry is saved with a second URL

- **WHEN** a client saves a password for a URL and carries the URL the
  form is submitted to
- **THEN** the new entry carries the host of that second URL among the
  hosts it has allowed

#### Scenario: A new entry is saved without a second URL

- **WHEN** a client saves a password for a URL and carries no second
  URL
- **THEN** the new entry carries no host among the hosts it has allowed

### Requirement: A host of a request is settled

A request names the host it is about, and the host the form is
submitted to where it carries a second URL.

A host is settled when the entry's allow list carries it, or when the
entry's own title is that host.

An entry SHALL be handed over without asking only when every host the
request names is settled.

#### Scenario: The request names one host

- **WHEN** a request carries no second URL
- **THEN** it names only the host it is about

#### Scenario: The request names two hosts

- **WHEN** a request carries a second URL
- **THEN** it names the host it is about and the host the form is
  submitted to

#### Scenario: An allowed host is settled

- **WHEN** the entry's allow list carries a host the request names
- **THEN** that host is settled

#### Scenario: The entry's own title settles a host

- **WHEN** the entry's title is a host the request names
- **THEN** that host is settled, whether or not the allow list carries
  it

#### Scenario: A host that is neither is not settled

- **WHEN** the entry's allow list does not carry a host the request
  names and the entry's title is not that host
- **THEN** that host is not settled
