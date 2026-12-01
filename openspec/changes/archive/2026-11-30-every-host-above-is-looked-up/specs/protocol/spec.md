# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin looks for the entries of every host above

The plugin SHALL look for the entries of the request's host and of every
host above it, so that an entry for `example.com` is found by a request
for `login.mail.example.com`.

#### Scenario: A request finds the entry for the host above it

- **WHEN** a client asks for a URL whose host is `login.example.com`
- **THEN** the plugin finds the entry whose URL carries `example.com`

#### Scenario: A request finds the entry for the host above that

- **WHEN** a client asks for a URL whose host is `login.mail.example.com`
- **THEN** the plugin finds the entry whose URL carries `example.com`

## RENAMED Requirements

- FROM: `### Requirement: The plugin looks for the entries of the host above`
- TO: `### Requirement: The plugin looks for the entries of every host above`
