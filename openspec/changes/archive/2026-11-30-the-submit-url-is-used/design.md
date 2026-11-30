# Design

## Context

The protocol's request has two URL members. The reference's README
names them:

> KeePassHttp can receive 2 different URLs, called URL and SubmitURL.

`Url` is the page the client is on. `SubmitUrl` is the URL the form on
that page is posted to. Both are encrypted under the request's key.

The plugin reads `SubmitUrl` (`src/protocol.rs`) and no handler looks
at it. The four places the reference uses it are the matching, the
question, the access control and the entry the plugin creates.

The reference's matching is the Levenshtein distance between the
entry's URL and the *compare URL*:

```csharp
string compareToUrl = null;
if (r.SubmitUrl != null)
{
    compareToUrl = CryptoTransform(r.SubmitUrl, true, false, aes, CMode.DECRYPT);
}
if (String.IsNullOrEmpty(compareToUrl))
    compareToUrl = CryptoTransform(r.Url, true, false, aes, CMode.DECRYPT);
compareToUrl = compareToUrl.ToLower();
```

The access control holds the entry against the submit host as well as
the form host:

```csharp
if (c.Allow.Contains(formHost) && (submitHost == null || c.Allow.Contains(submitHost)))
    return true;
if (c.Deny.Contains(formHost) || (submitHost != null && c.Deny.Contains(submitHost)))
    return false;
```

and the question names the submit host:

```csharp
f.Host = submithost != null ? submithost : host;
```

and a created entry records it:

```csharp
if ((submithost != null && urlHost != submithost) || realm != null)
{
    var config = new KeePassHttpEntryConfig();
    if (submithost != null)
        config.Allow.Add(submithost);
    ...
}
```

## Goals / Non-Goals

**Goals:**

- The entries are matched against the request's second URL, where it
  carries one.
- The second URL's host is held against the entry, in the access
  control, in the question and in the entry the plugin creates.

**Non-Goals:**

- The reference's ordering of the allow list and the host match. The
  reference checks the allow list before it matches the host, so an
  allowed entry is handed over even when its own URL does not match.
  The plugin matches the host first, and keeps that: its host match
  is the stricter one, with the domain boundary the reference lacks.
- The reference's rule that an entry whose *title is* the host needs
  no question.
- The entry's own URL, which the reference stores truncated at its
  last slash.

## Decisions

### The compare URL is the second URL, and the request's URL otherwise

The plugin's matching computes a distance for each candidate entry and
orders by it. The text it measures against becomes the request's
second URL where there is one:

```rust
let compare = submit_url.as_deref().unwrap_or(url);
let lower = compare.to_lowercase();
```

**Alternative considered.** Measuring against both and taking the
better. Rejected: the reference measures against one of them, and the
client knows which one it meant.

### The second URL's host is a second axis of the access control

The plugin's verdict is three-armed — allowed, refused, undecided —
and the second URL's host is now read in two of them:

- A host in the **deny list** is never given. That holds for the
  second URL's host as well as the request's.
- A host in the **allow list** is given without asking. That holds for
  the second URL's host as well as the request's.

The reference's rules are the same, read across its two filters. Its
matching filter asks for *both* hosts to be allowed before it hands an
entry over without the URL match, and its asking filter asks for
*either* of them to be allowed before it puts the entry to the user.
The plugin has one verdict, so it takes the reading that matches what
the user sees: **either** host being allowed spares the question, and
**either** host being denied refuses the entry.

**Alternative considered.** The deny list checked against the second
URL's host and the allow list against the request's host only. That
is simpler, but it leaves the second URL's host half a rule: a client
denied for the host it posts to would still be asked about, and an
entry allowed for that host would still be put to the user.

### The question names the second URL's host

The question says which host the credentials are wanted for. When the
form is posted somewhere else, that is where they are wanted:

```rust
let host = submit_host.unwrap_or(host);
```

### A created entry records the second URL's host

The reference records the submit host among the entry's allowed hosts,
where it is not the host the request asked for. The plugin does the
same, and writes the entry's configuration where the reference writes
it — when there is a realm or a second URL to record:

```rust
let mut config = the_config(context, uuid);
let mut changed = false;
if let Some(realm) = realm {
    config.realm = Some(realm);
    changed = true;
}
if let Some(submit_host) = submit_host {
    if submit_host != url_host && !config.allow.iter().any(|a| a == submit_host) {
        config.allow.push(submit_host.to_string());
        changed = true;
    }
}
if changed {
    context.database.set_field(&uuid, ENTRY_CONFIG, &the_config_text(&config));
}
```

The entry the plugin creates is then handed over without a question
when the same client asks again for the same form, because the allow
list carries the second URL's host.

**Alternative considered.** Recording the host only, and not the
realm. Rejected: the realm is already recorded, and the two are the
same field.

### The second URL is decrypted beside the request's URL

Both are encrypted under the request's key, and both are needed by the
handlers, so the second one is read where the first one is read:

```rust
fn the_submit_url(request: &Request, key: &Secret, nonce: &str) -> Option<String> {
    request
        .submit_url
        .as_deref()
        .and_then(|url| decrypted(key, nonce, url))
}
```

A request that carries a second URL that does not decrypt is treated
as one that carries none: the request's own URL is then what the
entries are matched against, and the plugin goes on.

## Risks / Trade-offs

- **A client that carries a second URL the plugin cannot read falls
  back to the request's URL.** → The request is answered as it would
  have been without a second URL, which is what the client would get
  from the reference for a second URL that does not decrypt either.

- **The second URL's host now decides whether the user is asked.** →
  That is the point of the feature: a client that has been allowed for
  the host it posts to is not asked again.

- **The question names a host the client did not ask about.** → The
  host is the one the credentials are wanted for, which is where the
  form goes. The reference names it too.

## Secret-handling impact

Nothing moves and nothing is added to the wire.

The second URL is decrypted under the request's key, exactly as the
request's URL is, and it is held for the length of the request like
every other field. It is a URL: it names a site, and it says nothing
that is not already in the database's own URLs.

The question names the second URL's **host**, and the created entry
records it among the allowed hosts — a host, not a URL, and not a
secret. The password the request carries is written to the entry as it
was before, and is never in a question or a notification.
