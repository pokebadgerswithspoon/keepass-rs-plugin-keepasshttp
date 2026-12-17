# Design

## Context

The reference filters the expired entries out of the result
(`KeePassHttp/Handlers.cs:238`):

```csharp
Func<PwEntry, bool> hideExpired = delegate(PwEntry e) {
    DateTime dtNow = DateTime.UtcNow;
    if (e.Expires && (e.ExpiryTime <= dtNow)) return false;
    return true;
};
```

and applies it to the entries a URL matched, after the scheme filter
and before the user is asked about them (`Handlers.cs:250`). The
filter belongs to `FindMatchingEntries`, so it applies to `get-logins`
and to `get-logins-count`, and not to `get-all-logins`, which asks for
every entry that looks like a URL and answers with all of them.

The plugin's own pipeline for a request that names a URL
(`src/handlers.rs:772`) is: the candidates come from a search, the
rule says which of them are about the host, the scheme filter takes
the ones whose scheme is not the scheme of the request away, the
verdict says whether an entry may be handed over, and the user is
asked about the ones that are undecided.

The interface now tells a plugin whether an entry has expired; the
capability was added in keepass-rs by the change
*the-host-offers-the-expiry-the-fields-and-the-unlock*. The host keeps
"now" to itself and answers a yes or a no.

## Goals / Non-Goals

**Goals:**

- The entries that have expired are not answered with, and are not
  counted, when the user has asked for that.
- The filter sits where the reference's sits, so that an expired entry
  never reaches the question.
- The option is offered only when the host can say which entries have
  expired.

**Non-Goals:**

- The expiry time. The plugin is not given a clock and does not
  compare times.
- Hiding the expired entries by default.
- Hiding them from `get-all-logins`.
- The other options the interface cannot carry — each has a change of
  its own.

## Decisions

### The plugin asks the host about each entry it has matched

The host answers "has this entry expired", and the plugin asks once
for each candidate entry it has matched. The alternative — a host that
filters the search, so that the expired entries never come back — was
considered and rejected on two counts. It would change the shape of
the `search` that is already in the table, and the table's shape is
frozen; and the plugin needs to know about an entry anyway, because
it reads its title and its URL to decide whether it matches.

The cost is one call per candidate entry, on top of the calls the
plugin already makes for each of them.

### The filter sits after the scheme filter and before the verdict

The reference filters after the schemes are compared and before the
user is asked. The plugin does the same: the filter is in the loop
over the candidates, next to the scheme filter, and before the verdict
is taken.

That order has two consequences worth naming. An expired entry is
never part of the question, so the user is never asked about a
credential that will not be handed over. And the verdict is never
taken for an expired entry, so an expired entry's access control is
not consulted and its hosts are not settled by a request that will
not be answered with it.

### The count follows the same filter

The reference's count is taken from the same list the entries are
taken from (`Handlers.cs:267`), so an expired entry is not counted
either. The plugin's count is taken from the same matched entries
(`src/handlers.rs:746`), and the filter is in the path both take, so
the two agree.

### `get-all-logins` is not touched

The reference's expiry filter belongs to the matching of a URL.
`get-all-logins` asks for every entry that looks like a URL and is
answered with all of them, expired or not. The plugin does the same,
and the proposal says so, so that the difference from `get-logins` is
not read as an oversight.

### The option is off by default, and is offered only when it can be

`hide-expired` is the reference's `KeePassHttp_HideExpired`, and it is
off by default there. The plugin offers it only when the host can say
which entries have expired — the plugin's own rule that it does not
offer an option the interface cannot carry.

## Secret handling

The expiry is not a secret: it is a fact about an entry that the user
put there. What crosses the boundary is a yes or a no, and nothing
about the entry's contents.

The plugin asks about every candidate entry it has matched, including
the ones it will not answer with. The host therefore learns that a
plugin asked about an entry, and nothing more: the answer carries no
value, no name and no password.

The plugin reads nothing it did not read before on this path, and it
holds nothing longer than it did: the call is made and its answer is
dropped.

## Risks / Trade-offs

- **The plugin asks about entries it will not answer with.** → The
  host learns nothing about the entries, and the alternative — a
  search that filters — is not available without changing the table's
  shape.
- **The host's clock decides.** A user whose clock is wrong has the
  wrong entries hidden. → The host owns "now" for the whole
  application, so the plugin and the window agree.
- **The option is a per-host setting.** → The options are read with
  the capabilities in hand, which the change for the unlock needs
  anyway.
