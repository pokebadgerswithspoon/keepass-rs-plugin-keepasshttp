# Spec Delta

## ADDED Requirements

### Requirement: A request's second URL narrows what it may be given

Where a request carries a second URL — the URL the form is submitted
to — the plugin SHALL hold the entry against the host of that URL as
well as against the host the request asked for.

An entry whose deny list carries the host of the second URL SHALL NOT
be handed over. An entry whose allow list carries the host of the
second URL SHALL be handed over without asking the user.

#### Scenario: The second URL's host is denied

- **WHEN** a request carries a second URL whose host the entry's deny
  list carries
- **THEN** the plugin hands the entry over to no one

#### Scenario: The second URL's host is allowed

- **WHEN** a request carries a second URL whose host the entry's allow
  list carries
- **THEN** the plugin hands the entry over without asking the user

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
