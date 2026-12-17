# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin does not offer the options the interface cannot carry

The plugin SHALL NOT offer the options the reference plugin offers that
the interface cannot carry: searching every open database.

#### Scenario: The options that are not offered

- **WHEN** the user looks at the plugin's options
- **THEN** the plugin offers none of the options the interface cannot
  carry

## ADDED Requirements

### Requirement: The plugin offers the options that answer with the entries' own fields

The plugin SHALL offer the user the options that answer with the
entries' own fields, and the option that narrows them, when the host
can say what fields an entry carries.

The option that answers with them SHALL be off by default, and the
option that narrows them SHALL be on by default, the way the
reference's two are.

#### Scenario: The options are offered

- **WHEN** the host can say what fields an entry carries
- **THEN** the plugin offers the option that answers with the entries'
  own fields, and the option that narrows them

#### Scenario: The host cannot say what fields an entry carries

- **WHEN** the host does not tell the plugin what fields an entry
  carries
- **THEN** the plugin offers neither of the options
