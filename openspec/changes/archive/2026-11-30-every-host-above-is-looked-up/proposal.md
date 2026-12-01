# Proposal

## Why

A request for `login.mail.example.com` never finds the entry for
`example.com`.

The plugin looks for the entries of the request's host and of the host
**above it** — one level:

```rust
pub fn candidates(database: &dyn Database, host: &str) -> Vec<Uuid> {
    let mut found = database.search(host, false);
    if let Some(parent) = parent_host(host) {
        for uuid in database.search(parent, false) {
            ...
        }
    }
    found
}
```

So the entries of `login.mail.example.com` are looked for, and then
those of `mail.example.com`. The entries of `example.com` — two levels
up — are not, and the request is not given them.

The reference looks up **every** level. It strips a label at a time and
searches each host it arrives at, until there is no label left:

```csharp
while (listResult.Count == listCount && (origSearchHost == searchHost || searchHost.IndexOf(".") != -1))
{
    parms.SearchString = String.Format("^{0}$|/{0}/?", searchHost);
    ...
    searchHost = searchHost.Substring(searchHost.IndexOf(".") + 1);
}
```

A site that hosts a login form on a subdomain of a subdomain — which
is what a country domain or a staging host looks like — is a site the
plugin does not serve.

The plugin's own rule already says what it means to look "above" the
host: the request's host ends with the entry's host at a domain
boundary, so `login.mail.example.com` *is* `example.com` as far as the
rule is concerned. The lookup simply never got that far.

## What Changes

- **The plugin looks for the entries of every host above the request's
  host**, and not only of the one above it.

The parts of the protocol the change touches are **`get-logins`** and
**`get-logins-count`** — the two requests that look for the entries of a
URL.

## Out of scope

- **The reference's stop at the first level that found something.** The
  reference searches one level, and if that level found entries it
  stops. The plugin keeps the entries of every level it looks at, and
  its specification says so: *"the request's host and of the host above
  it"*. This change extends that rule to every level; it does not
  change it into the reference's rule.

- **How each level is searched.** The reference searches each level
  with a regular expression that anchors the host; the plugin searches
  with the host as literal text and decides with the host match
  afterwards. The host match is the plugin's stricter one, with the
  domain boundary the reference lacks.

- **The realm rule's other half.** The reference drops an entry when
  the *request* carries a realm and the entry carries another; the
  plugin keeps it. The plugin's half of the rule is a deliberate
  tightening and stays.

- **The order of the allow list and the host match.** The reference
  checks the allow list before it matches the host; the plugin matches
  the host first, and keeps it.

## Capabilities

### New Capabilities

None. The plugin already claims the rule that decides which entries a
request finds.

### Modified Capabilities

- `protocol`: the plugin looks for the entries of every host above the
  request's host, and not only of the one above it.

## Impact

- **`src/database.rs`.** The lookup of the candidates walks up every
  level instead of stepping up once. `parent_host` already steps one
  label at a time and does not change.

- **`tests/protocol.rs`.** A test for a host with three labels.

- **The interface, the cipher, the protocol's shapes and the options**
  are as they were.
