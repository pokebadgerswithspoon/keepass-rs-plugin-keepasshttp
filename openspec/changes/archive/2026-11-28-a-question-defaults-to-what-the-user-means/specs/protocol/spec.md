# Spec Delta

## Purpose

Holds the KeePassHTTP exchange the plugin serves: the transport it
answers on, the shapes of the requests and the answers, the encryption
they carry, and the rule that decides which entries a request finds.

## ADDED Requirements

### Requirement: The questions about a client's key and password carry the answer the reference carries

The plugin SHALL ask the user whether a key whose name is already there
may be replaced, and whether a password that differs from the one the
entry carries may be written, and both questions SHALL carry the answer
"yes" by default, so that the user who answers them with the button
that says OK does the thing the question was about.

#### Scenario: The user answers the default about a key

- **WHEN** a client offers a key whose name is already there, and the
  user answers the question with the answer it carries by default
- **THEN** the plugin replaces the key, and answers that it did

#### Scenario: The user says that the key may not be replaced

- **WHEN** a client offers a key whose name is already there, and the
  user says that the key may not be replaced
- **THEN** the plugin keeps the old key, and answers that it did not

#### Scenario: The user answers the default about a password

- **WHEN** a client sends a password that differs from the one the entry
  carries, and the user answers the question with the answer it carries
  by default
- **THEN** the entry carries the password the request carried

#### Scenario: The user says that the password may not be written

- **WHEN** a client sends a password that differs from the one the entry
  carries, and the user says that the password may not be written
- **THEN** the entry keeps the password it had
