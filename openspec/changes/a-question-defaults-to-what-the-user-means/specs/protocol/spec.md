# Spec Delta

## Purpose

Holds the KeePassHTTP exchange the plugin serves: the transport it
answers on, the shapes of the requests and the answers, the encryption
they carry, and the rule that decides which entries a request finds.

## MODIFIED Requirements

### Requirement: A client associates a key with the plugin

The `associate` request SHALL carry a key the client has chosen, and
the plugin SHALL ask the user to name it. The plugin SHALL keep the
key under that name, and SHALL answer with the name the user gave it.

A client that names a key the plugin already holds SHALL be asked
whether it may replace it, and the plugin SHALL NOT replace it unless
the user says so.

The question SHALL carry the answer "yes" by default, so that the user
who answers it with the button that says OK replaces the key, the way
the reference's own question does.

#### Scenario: The user names the key

- **WHEN** a client sends `associate`
- **THEN** the plugin asks the user to name the key, keeps it under
  that name, and answers with the name

#### Scenario: The user does not name the key

- **WHEN** a client sends `associate` and the user does not name the
  key
- **THEN** the plugin keeps no key, and answers that it failed

#### Scenario: The name is taken

- **WHEN** a client sends `associate` naming a key the plugin already
  holds
- **THEN** the plugin asks the user whether it may replace the key, and
  keeps the old one unless the user says so

#### Scenario: The user answers the question with its default

- **WHEN** a client sends `associate` naming a key the plugin already
  holds, and the user answers the question with the answer it carries
  by default
- **THEN** the plugin replaces the key, and answers that it did

### Requirement: The user is asked before a password is replaced

The plugin SHALL ask the user before it replaces a password that
differs from the one the entry carries, unless the user has said that
it need not ask, and SHALL NOT replace the password when the user says
no.

The question SHALL carry the answer "yes" by default, so that the user
who answers it with the button that says OK writes the password, the
way the reference's own question does.

#### Scenario: The user allows the replacement

- **WHEN** a client sends `set-login` for an entry whose password
  differs, and the user allows it
- **THEN** the entry carries the password the request carried

#### Scenario: The user does not allow the replacement

- **WHEN** a client sends `set-login` for an entry whose password
  differs, and the user does not allow it
- **THEN** the entry keeps the password it had

#### Scenario: The user answers the question with its default

- **WHEN** a client sends `set-login` for an entry whose password
  differs, and the user answers the question with the answer it
  carries by default
- **THEN** the entry carries the password the request carried
