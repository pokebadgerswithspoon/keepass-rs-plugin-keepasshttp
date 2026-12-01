# Design

## Context

The plugin's lookup of the candidates a request might be given lives in
`src/database.rs`:

```rust
pub fn candidates(database: &dyn Database, host: &str) -> Vec<Uuid> {
    let mut found = database.search(host, false);
    if let Some(parent) = parent_host(host) {
        for uuid in database.search(parent, false) {
            if !found.contains(&uuid) {
                found.push(uuid);
            }
        }
    }
    found
}
```

Two hosts are looked for: the request's, and the one above it. The
helper that finds the one above already steps one label at a time and
stops when what is left has no label left:

```rust
pub fn parent_host(host: &str) -> Option<&str> {
    let (_, above) = host.split_once('.')?;
    if above.contains('.') {
        Some(above)
    } else {
        None
    }
}
```

`parent_host("login.mail.example.com")` is `mail.example.com`,
`parent_host("mail.example.com")` is `example.com`, and
`parent_host("example.com")` is nothing. So the helper answers the
question the lookup asks; the lookup just does not keep asking it.

The reference asks it over and over:

```csharp
while (listResult.Count == listCount && (origSearchHost == searchHost || searchHost.IndexOf(".") != -1))
{
    parms.SearchString = String.Format("^{0}$|/{0}/?", searchHost);
    var listEntries = new PwObjectList<PwEntry>();
    db.RootGroup.SearchEntries(parms, listEntries);
    foreach (var le in listEntries)
        listResult.Add(new PwEntryDatabase(le, db));
    searchHost = searchHost.Substring(searchHost.IndexOf(".") + 1);
    if (searchHost == origSearchHost)
        break;
}
```

## Goals / Non-Goals

**Goals:**

- The entries of every host above the request's host are looked for.

**Non-Goals:**

- The reference's stop at the first level that found something. The
  plugin keeps the entries of every level it looks at, and its
  specification says so. This change extends that rule upwards; it
  does not turn it into the reference's rule.
- How each level is searched. The plugin searches with the host as
  literal text and decides with the host match afterwards.
- The realm rule, and the order of the allow list and the host match.

## Decisions

### The lookup walks up until there is no label left

The change is to keep asking the question the helper already answers:

```rust
pub fn candidates(database: &dyn Database, host: &str) -> Vec<Uuid> {
    let mut found = database.search(host, false);
    let mut above = parent_host(host);
    while let Some(parent) = above {
        for uuid in database.search(parent, false) {
            if !found.contains(&uuid) {
                found.push(uuid);
            }
        }
        above = parent_host(parent);
    }
    found
}
```

The entries of every level are kept, as they were for the one level
the plugin looked at before.

**Alternative considered.** A helper that returns every host above the
one given, and a loop over it. Rejected: `parent_host` already answers
the question one step at a time, and a second helper would answer the
same question in a different shape.

### The host match still decides which of them the request is given

The lookup is only the recall; the rule that decides is the host
match, and it is unchanged:

```rust
pub fn matches_host(request_host: &str, entry_host: &str) -> bool {
    if entry_host.is_empty() {
        return false;
    }
    request_host == entry_host
        || request_host
            .strip_suffix(entry_host)
            .is_some_and(|head| head.ends_with('.'))
}
```

`login.mail.example.com` ends with `.example.com`, so the entry for
`example.com` is one the request may be given ✓ — the rule already
said so, and the lookup now finds it.

### The search of each level is not narrowed as the walk goes up

The reference searches each level with a regular expression that
anchors the host — `^example.com$|/example.com/?` — and the plugin
searches with the host as literal text. The plugin's candidates are
therefore broader at every level, and the host match decides.

Narrowing the search as the walk goes up would change which entries
are considered, and the host match would still have the last word. The
search stays as it is.

## Risks / Trade-offs

- **More searches for a request.** A host with three labels is three
  searches where there was one, and a host with four is four. Each is
  a search over the database's titles and URLs.

- **More candidates to decide about.** The entries found at the higher
  levels are read and matched like any other candidate, and each read
  crosses the interface's boundary. The entries of a host and of its
  parents are few in practice — a site has a handful of login
  endpoints — so the cost is small, and it is paid only for a host
  with more than two labels.

- **An entry of a parent host is now offered for a deeper host.** That
  is the point: the host match has always said that
  `login.mail.example.com` is `example.com` as far as the rule is
  concerned. The lookup now agrees with the rule.

## Secret-handling impact

Nothing changes.

The lookup reads the entries' titles and URLs, and the host match
compares them. No secret is read, copied, printed or written, and the
key, the nonce and the cipher are exactly as they were.
