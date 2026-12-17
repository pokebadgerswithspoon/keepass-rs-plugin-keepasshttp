# configuration Specification

## Purpose

Holds the plugin's own options, and the state it keeps: the keys it
shares with clients, and the identity of the database it is serving.

## Requirements

### Requirement: The plugin's options are kept by the host

The plugin SHALL keep its options through the host, under its own name,
so that they live in the application's configuration file and no other
plugin can reach them.

An option that has not been set SHALL have the default the reference
plugin uses, and the plugin SHALL NOT write an option it was not
asked to change.

#### Scenario: An option is kept

- **WHEN** the plugin writes an option and reads it back
- **THEN** it is given the value it wrote

#### Scenario: An option that was never set

- **WHEN** the plugin reads an option that was not set
- **THEN** it is given the default

#### Scenario: Another plugin's options

- **WHEN** the plugin asks for an option under another plugin's name
- **THEN** the host reports that it is not set

### Requirement: The plugin offers the options that decide how it answers

The plugin SHALL offer the user the options that decide how it answers:
the port it listens on, whether it matches the scheme of the URL it is
asked for, whether it answers with the entries that match the URL best
or with all of them, and whether it sorts the entries it answers with
by the user name or by the title.

#### Scenario: The port is chosen

- **WHEN** the user chooses the port the plugin listens on
- **THEN** the plugin listens on that port

#### Scenario: The schemes are matched

- **WHEN** the option that matches schemes is on
- **THEN** the plugin answers only with the entries whose scheme is the
  scheme of the URL it was asked for

#### Scenario: The best matches only

- **WHEN** the option that answers with the best matches only is on
- **THEN** the plugin answers with the entries that match the URL best,
  and not with the others that match it

### Requirement: The plugin offers the options that decide what it allows

The plugin SHALL offer the user the options that decide what it allows:
whether it always allows access to an entry, whether it always allows
an entry's password to be replaced, and whether it tells the user when
it has handed a credential over.

#### Scenario: Access is always allowed

- **WHEN** the option that always allows access is on
- **THEN** the plugin hands an entry over without asking the user

#### Scenario: The user is told

- **WHEN** the option that tells the user is on
- **THEN** the plugin tells the user when it has handed a credential
  over

### Requirement: The plugin does not offer the options the interface cannot carry

The plugin SHALL NOT offer the options the reference plugin offers that
the interface cannot carry: searching every open database.

#### Scenario: The options that are not offered

- **WHEN** the user looks at the plugin's options
- **THEN** the plugin offers none of the options the interface cannot
  carry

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

### Requirement: The plugin keeps the keys it shares with clients

The plugin SHALL keep the key it shares with each client in the open
database, in an entry of its own, one protected field per key, named by
the label the user gave the key.

The plugin SHALL keep the key in the database that is open, so that a
key shared with a client against one database is not found against
another. The plugin SHALL be able to find the key again by its label,
and SHALL be able to remove every key it keeps.

#### Scenario: A key is kept and found again

- **WHEN** a client associates and the user names the key
- **THEN** the plugin keeps the key in the open database under that
  name, and finds it again on the next request that names it

#### Scenario: The key is not found in another database

- **WHEN** a client sends a request naming a key, and another database
  is open
- **THEN** the plugin does not find the key, and answers that it failed

#### Scenario: Every key is removed

- **WHEN** the user asks the plugin to remove every key it keeps
- **THEN** the plugin removes them from the open database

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

### Requirement: The plugin knows which database it is serving

The plugin SHALL know the identity of the database that is open, so
that it can keep its state apart per database, and SHALL answer every
request with that identity.

The identity SHALL be the same for as long as the same database is
open, and SHALL differ when another database is open.

#### Scenario: The plugin answers with the identity

- **WHEN** the plugin answers a request
- **THEN** the answer carries the identity of the database that is
  open

#### Scenario: The database changes

- **WHEN** the plugin answers a request with one database open, and
  again with another open
- **THEN** the two answers carry different identities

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
