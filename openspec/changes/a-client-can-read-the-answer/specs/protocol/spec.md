# Spec Delta

## Purpose

Holds the KeePassHTTP exchange the plugin serves: the transport it
answers on, the shapes of the requests and the answers, the encryption
they carry, and the rule that decides which entries a request finds.

## ADDED Requirements

### Requirement: An answer carries a verifier

An answer that reports that the request was carried out SHALL carry a
verifier: the answer's own nonce encrypted with the client's key, so
that the client can tell that the answer came from the plugin that
holds its key.

An answer that reports a failure SHALL NOT carry a verifier.

#### Scenario: The answer proves the plugin holds the key

- **WHEN** a client sends a request it has signed, and the plugin
  carries the request out
- **THEN** the answer carries a verifier that decrypts, with the
  client's key and the answer's nonce, to the answer's nonce

#### Scenario: The answer reports a failure

- **WHEN** the plugin answers that it could not carry out the request
- **THEN** the answer carries no verifier

### Requirement: The plugin says that the database is closed

The plugin SHALL answer a request that arrives when no database is open
with the status 503, and with an error that says the database is not
open, so that a client can tell a closed database from a server that is
not there.

#### Scenario: No database is open

- **WHEN** a client sends a request and no database is open
- **THEN** the plugin answers with the status 503, and with an error
  that says the database is not open

#### Scenario: A database is open

- **WHEN** a client sends a request and a database is open
- **THEN** the plugin answers with the status 200
