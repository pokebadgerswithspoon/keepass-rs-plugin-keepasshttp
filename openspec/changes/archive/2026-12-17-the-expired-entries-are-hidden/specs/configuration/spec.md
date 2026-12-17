# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin does not offer the options the interface cannot carry

The plugin SHALL NOT offer the options the reference plugin offers that
the interface cannot carry: searching every open database, and
answering with the entries' own fields.

#### Scenario: The options that are not offered

- **WHEN** the user looks at the plugin's options
- **THEN** the plugin offers none of the options the interface cannot
  carry

## ADDED Requirements

### Requirement: The plugin offers the option that hides the expired entries

The plugin SHALL offer the user the option that hides the entries that
have expired, when the host can say which have.

The option SHALL be off by default, the way the reference's option is.

#### Scenario: The option is on

- **WHEN** the option that hides the expired entries is on
- **THEN** the plugin does not answer with the entries that have
  expired

#### Scenario: The host cannot say which entries have expired

- **WHEN** the host does not tell the plugin whether an entry has
  expired
- **THEN** the plugin does not offer the option
