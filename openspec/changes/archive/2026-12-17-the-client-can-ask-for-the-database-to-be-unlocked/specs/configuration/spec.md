# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin does not offer the options the interface cannot carry

The plugin SHALL NOT offer the options the reference plugin offers that
the interface cannot carry: searching every open database, hiding the
entries that have expired, and answering with the entries' own fields.

#### Scenario: The options that are not offered

- **WHEN** the user looks at the plugin's options
- **THEN** the plugin offers none of the options the interface cannot
  carry

## ADDED Requirements

### Requirement: The plugin offers the option that asks for the unlock

The plugin SHALL offer the user the option that asks the host to have
the user unlock the database, when the host can be asked.

The option SHALL be off by default, and the plugin SHALL ask the host
only while no database is open.

#### Scenario: The option is on

- **WHEN** the option that asks for the unlock is on
- **THEN** the plugin asks the host to have the user unlock the
  database while no database is open

#### Scenario: The host cannot be asked

- **WHEN** the host does not offer the unlock
- **THEN** the plugin does not offer the option
