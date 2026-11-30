# Spec Delta

## ADDED Requirements

### Requirement: The entries are matched against the request's second URL

A request MAY carry a second URL — the URL the form is submitted to.
Where it does, the plugin SHALL measure how well each entry matches
against that second URL, and where it does not, against the URL the
request asked for.

#### Scenario: The request carries a second URL

- **WHEN** a client asks for the entries of a URL and carries the URL
  the form is submitted to
- **THEN** the plugin measures how well each entry matches against
  that second URL, and answers with the entries that match it best

#### Scenario: The request carries no second URL

- **WHEN** a client asks for the entries of a URL and carries no second
  URL
- **THEN** the plugin measures how well each entry matches against the
  URL the request asked for
