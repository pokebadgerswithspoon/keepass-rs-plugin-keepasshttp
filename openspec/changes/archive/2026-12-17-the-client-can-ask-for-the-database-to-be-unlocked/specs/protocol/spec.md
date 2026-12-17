# Spec Delta

## ADDED Requirements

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
