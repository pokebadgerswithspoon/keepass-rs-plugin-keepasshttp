# Spec Delta

## ADDED Requirements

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
