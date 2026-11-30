# Spec Delta

## ADDED Requirements

### Requirement: The plugin does not write to the database to read a key

The plugin SHALL make the entry it keeps its keys in when it keeps a
key in it, and SHALL NOT make it when it only reads a key.

A request that hands no credential over SHALL NOT write to the open
database.

#### Scenario: A client asks whether its key is known

- **WHEN** a client sends a request naming a key the plugin does not
  hold
- **THEN** the plugin reads the database and writes nothing to it

#### Scenario: A client offers a key

- **WHEN** a client associates and the user names the key
- **THEN** the plugin makes the entry it keeps its keys in, when it is
  not there already, and keeps the key in it

### Requirement: The user is told to save the database

The plugin SHALL tell the user, after it keeps a key, that the key is
in the open database and that the database has to be saved, or the
client will have to associate again.

The plugin SHALL name the client the key belongs to.

#### Scenario: A key is kept

- **WHEN** a client associates and the plugin keeps the key
- **THEN** the user is told that the database has to be saved, and
  which client the key belongs to

#### Scenario: A key is kept again

- **WHEN** a client associates again and the plugin keeps the key
- **THEN** the user is told again that the database has to be saved
