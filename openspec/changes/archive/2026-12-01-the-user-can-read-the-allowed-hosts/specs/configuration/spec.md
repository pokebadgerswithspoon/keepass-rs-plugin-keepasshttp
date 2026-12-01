# Spec Delta

## ADDED Requirements

### Requirement: The names of the keys are in the clear

The plugin SHALL keep the names of the keys it holds in the clear, so
that the user can read which clients have a key.

The names are the labels the user gave, and the reference keeps them
where the user can see them: there the key is a field named after the
label, and a field's name is never masked.

#### Scenario: The names are written in the clear

- **WHEN** the plugin keeps a key
- **THEN** the name of the key is written in the clear, and the user
  can read which clients have a key
