# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
