# Spec Delta

## ADDED Requirements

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
