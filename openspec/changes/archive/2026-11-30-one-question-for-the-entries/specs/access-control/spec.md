# Spec Delta

## MODIFIED Requirements

### Requirement: The question names the client and the entries

The question the plugin asks SHALL name the client, SHALL list the
entries the decision is about, and SHALL offer the user the choice to
allow or to deny.

#### Scenario: The question is asked

- **WHEN** the plugin asks the user about a credential
- **THEN** the question names the client and lists the entries the
  decision is about

### Requirement: The decision is remembered on the entry

The plugin SHALL keep the hosts it has allowed and the hosts it has
denied on the entry itself, so that the decision holds for the next
request and for the entry's other fields.

The plugin SHALL remember the decision on each of the entries the
question was about, and SHALL remember it only when the user has said
to remember it, and SHALL NOT remember it otherwise.

#### Scenario: The user remembers the decision

- **WHEN** the user allows a client and says to remember it
- **THEN** every entry the question was about carries the client among
  the hosts it has allowed

#### Scenario: The user remembers a refusal

- **WHEN** the user denies a client and says to remember it
- **THEN** every entry the question was about carries the client among
  the hosts it has denied

#### Scenario: The user does not remember the decision

- **WHEN** the user allows a client and does not say to remember it
- **THEN** no entry carries a record of the client

## ADDED Requirements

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
