# Proposal

## Why

The plugin reads the request's **second URL** and throws it away.

```rust
/// The URL the form is submitted to, encrypted.
pub submit_url: Option<String>,
```

The reference calls it the *submit URL*, and it is one of the two URLs
a request may carry: the URL the page is on, and the URL its form is
posted to. The plugin parses the second one and no handler ever reads
it.

The reference uses it in four places, and the first is the one it
documents at length:

> KeePassHttp can receive 2 different URLs, called URL and SubmitURL.
>
> CompareToUrl = SubmitURL if set, URL otherwise
>
> For every entry, the Levenshtein Distance of his Entry-URL to the
> CompareToURL is calculated.

So the reference measures how well an entry matches against the URL the
form is **submitted to**, and answers with the entries that match that
best. The plugin measures against the URL the page is on, and so ranks
the entries differently whenever the two differ — which is exactly the
case the submit URL exists for.

The reference's own example:

```
Submit-Url: http://www.host.com/subdomain1/login

Entry-URL|Distance
http://www.host.com/|16
http://www.host.com/subdomain1|6
http://www.host.com/subdomain2|7

Result: second entry is returned
```

A site with several login endpoints — a personal account on one, a
work account on another — sends the form to one of them. The plugin
ranks those entries against the wrong URL and hands over the wrong one.

The other three uses follow from the same idea. The question the
plugin asks names the host the credentials are wanted for, which is
the submit host. The access control holds an entry against the submit
host as well, so a client that has been allowed there is not asked
again. And an entry the plugin creates for a client records the submit
host among the hosts it has allowed, so that the next request for it
is not asked about either.

## What Changes

- **The entries are matched against the request's second URL**, where
  the request carries one, and against the URL it asked for where it
  does not.

- **The question names the host of the second URL**, where the request
  carries one.

- **The access control holds an entry against the second URL's host as
  well.** A host in the entry's deny list is never given, whatever URL
  it came with; a host in its allow list spares the user the question.

- **An entry the plugin creates records the second URL's host** among
  the hosts it has allowed, where that host is not the host the
  request asked for.

The parts of the protocol the change touches are **`get-logins`**,
**`get-logins-count`** and **`set-login`** — the three requests that
may carry a second URL.

## Out of scope

- **The reference's rule that an entry whose allow list carries the
  host is handed over even when its own URL does not match that
  host.** The reference checks the allow list before it matches the
  host; the plugin matches the host first, and keeps it that way — the
  host match is the plugin's stricter one, with the domain boundary
  the reference lacks.

- **The reference's rule that an entry whose *title is* the host needs
  no question.** The plugin asks about every entry it has not been
  given permission for.

- **The entry's own URL.** The reference stores the URL truncated at
  its last slash; the plugin stores the URL as it was given. The
  distance is measured against the same text in both.

- **`SubmitUrl` in the answer.** The protocol has no member for it,
  and the change adds none.

## Capabilities

### New Capabilities

None. The plugin already claims what it matches and what it allows.

### Modified Capabilities

- `protocol`: the entries are matched against the request's second URL
  where it carries one.
- `access-control`: the second URL's host is held against the entry
  as well, the question names it, and an entry the plugin creates
  records it.

## Impact

- **`src/handlers.rs`.** The second URL is decrypted beside the
  request's URL, and its host is carried into the matching, the
  access control, the question and the entry the plugin creates.

- **`src/protocol.rs`.** Nothing. The member is already read.

- **`tests/protocol.rs`.** Tests for the ranking, the access control,
  the question and the created entry.

- **The interface, the cipher and the protocol's shapes** are as they
  were. Nothing is added to the wire.
