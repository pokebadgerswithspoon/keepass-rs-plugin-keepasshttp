# Spec Delta

## ADDED Requirements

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
