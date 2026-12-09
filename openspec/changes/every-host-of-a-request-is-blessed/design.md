# Design

## Context

A request carries the host it is about, and — where the client sends
one — the host the form is submitted to. The plugin's access control
decides, for each entry a request matched, whether the user is asked
about it (`the_verdict`, `src/handlers.rs:905`).

The reference's rule is in its *second* filter. `FindMatchingEntries`
(`Handlers.cs:180-192`) decides which entries are candidates at all;
the rule that decides whether to ask is the `needPrompting` filter at
`Handlers.cs:283-292`:

```csharp
return title != host && entryUrl != host && !c.Allow.Contains(host)
    || (submithost != null && !c.Allow.Contains(submithost)
        && submithost != title && submithost != entryUrl);
```

Read as a disjunction, that is: the entry needs a question when the
request's own host is not allowed, **or** the second URL's host is not
allowed. So the reference hands an entry over without asking only when
*both* hosts are allowed — or when the entry's title is one of them,
which is the second half of each conjunct.

The plugin's rule is the other shape (`src/handlers.rs:932-940`): the
entry is allowed when *either* host is in the allowed list.

Two things about the plugin's own data make the difference matter.

**The allowed list holds form destinations.** The question names the
host the form is submitted to (`handlers.rs:696`), and that is what
`remember` writes into the list (`handlers.rs:712`). The list is not a
list of clients and it is not a list of page hosts — it is a list of
the hosts a form was submitted to.

**The entries the plugin creates are titled with their host.**
`create_an_entry` sets the title to the host of the URL
(`handlers.rs:520`), and the reference does the same
(`Handlers.cs:805`). Such an entry is for one host by construction.

Together those two facts are what the reference's exemption is for. An
entry the plugin created has the host in its *title* and the form's
host in its *allowed list*, so both of the request's hosts are settled
and the user is never asked about it again. Measured, on the plugin as
it stands:

```
the entry's title  : Some("example.com")
the entry's config : Some("{\"Allow\":[\"evil.invalid\"],\"Deny\":[],\"Realm\":null}")

the next request hands over : 1
questions asked about it    : 0
```

A rule of "both hosts must be allowed" would break that: the created
entry's *title* is the host, but its allowed list does not carry it,
so every request for an entry the plugin created would be put to the
user again. The reference's exemption is what keeps the created-entry
flow quiet, and this change takes it.

## Goals / Non-Goals

**Goals:**

- The entry is handed over without asking only when every host the
  request names is settled.
- The plugin's created entries stay quiet: an entry that is for a host
  is settled for that host.
- The question is asked once for a pair of hosts, not once per request.
- The specification says what the allowed and denied lists carry, and
  says it about hosts.

**Non-Goals:**

- The protocol. No request type, no member, no cipher.
- Which entries a request matches. The candidates are still the ones
  the request's own host matches, and the second URL still decides
  which of them matches best.
- The question's text. It still names the host the form is submitted
  to, as the reference's does.
- A new entry's allowed list. It still carries the host the form is
  submitted to, and nothing else.
- The realm, and the denied list's precedence. Both are places where
  the plugin is already the stricter of the two, and both stay.

## Decisions

### Every host of the request must be settled

A host is *settled* when the entry's allowed list carries it, or when
the entry's own title is that host. The entry is handed over without
asking only when every host the request names is settled.

This is the reference's rule, and it is the rule the change is for: a
host blessed in one role is not a host blessed in the other.

**Alternative considered** — keep the plugin's disjunction and write
it down. The specification is silent on the case, so it could be
closed in either direction, and closing it here would be a
one-line change with no behaviour change at all. It leaves the
conflation open: a host the user blessed as a form destination is
read as if it had been blessed as a page. The reference asks in that
case, and the reference is the authority on the protocol.

**Alternative considered** — require only the *second URL's* host to
be settled, and never the request's own. That closes the dangerous
direction and needs no change to what is remembered, and it is what
the allowed list's own meaning suggests: the list holds form
destinations. It is not the reference's rule, and it leaves the other
direction open — an entry whose allowed list carries a form host would
be handed over to a request for a page that was never blessed.

### The entry's own title settles that host

An entry whose title is a host the request names is settled for that
host, whether or not the allowed list carries it.

This is the reference's `title != host` exemption, and it is what
keeps the entries the plugin creates quiet. It is also the rule that
makes the allowed list's meaning safe: the list holds form
destinations, and the title holds the host the entry is for.

**Alternative considered** — make the plugin's created entries carry
the host in their allowed list as well, and drop the exemption. That
would keep them quiet too, and it would change what a created entry
carries — the specification says a new entry carries the host the form
is submitted to "and nothing else", and the reference records only
that host too. It would also change the plugin's own entries, which
the reference does not.

**Alternative considered** — exempt the entry whose *URL* is the host
as well as the one whose title is. The reference compares the entry's
URL field against a bare host (`entryUrl != host`), which is almost
never equal — a URL is not a host — so in practice the reference
exempts on the title alone. The plugin's entries are titled with
their host, and taking the wider exemption would let a user's own
entry, titled "GitHub" and pointing at `github.com`, be handed over
without ever being asked about. The reference asks about that entry
the first time, and the answer puts `github.com` in the allowed list.

### Both of the request's hosts are remembered

When the user allows a request and says to remember it, both the host
the request asked for and the host the form is submitted to are
remembered, in the allowed list or in the denied list as the case may
be. The reference does this (`Handlers.cs:323-326`).

Without it the question would be asked on every request: the answer
blesses the form's host, and the request's own host is still not
settled. With it, the pair is settled by one answer.

**Alternative considered** — remember only the host the question
named. That is what the plugin does today, and it is what the
question says — but it is not enough under the new rule, and the
reference remembers both for the same reason.

The question still names the form's host, as the reference's does
(`Handlers.cs:314`): the question is about the host the credential is
wanted for, and the entries it lists are the ones the request matched.

### A host in the denied list is never settled

The plugin checks the denied list before the allowed list, and a host
in it refuses the entry whatever else is settled. The reference checks
the allowed list first, so a host that is in both lists is allowed by
it.

The plugin's order is the stricter one, and the change keeps it. It
also keeps the plugin's own arrangement, which the reference does not
have: `remember` takes a host out of the other list
(`handlers.rs:1001`, `handlers.rs:1006`), so the two lists are never
both carrying the same host, and the order of the checks cannot
matter. That is worth keeping under the new rule, where both lists
are consulted for two hosts rather than one.

The reference's order would be a change in the other direction, and
it is not part of this change.

### The specification's wording is corrected

The access control's requirements say that the entry carries "the
client" among the hosts it has allowed. The list carries hosts. The
requirement's description is rewritten to say what is carried, and the
two scenarios that repeated the slip now say "the host".

The scenario *names* keep their wording, because a modified
requirement has to keep the scenarios the current specification has —
the archive refuses a block that drops one. The names read correctly
once the expectation beside them is right: what the user has allowed
is this client, for these hosts.

## Risks / Trade-offs

- **The user is asked again for every pair that was answered before
  the change** → the allowed lists hold one host per remembered
  decision, so the first request after the change finds the pair
  unsettled and asks. The answer records both hosts, and the pair is
  settled for good after that. It is one extra question per entry, and
  it heals itself.

- **A browser extension that fills many forms will ask more often** →
  it asks once per pair of hosts, and the pairs are few: a page's
  host and the one or two places its forms post to. The reference
  behaves the same way, and a user of the original plugin already
  lives with it.

- **The entry's own title settles its host, and titles are the user's
  to choose** → an entry the user has titled with a host is settled
  for that host without being blessed. That is the reference's rule,
  and the entries that matter are the plugin's own, whose titles the
  plugin writes.

- **The allowed list grows** → a remembered pair adds two hosts where
  it added one. The list is the user's own record, it is written in
  the clear, and it is read back the same way.

## The secret-handling impact

None of the cryptography, the keys or the secrets' handling is
touched. The change decides *whether* a credential is handed over, not
what it is or how it is held.

The allowed and denied lists are the user's own record of their
decisions, and they are written in the clear — they hold host names,
never a secret, and the change adds a host name to a list that
already holds host names. The key the plugin shares with a client is
held protected, and the change does not touch it.

The change makes the plugin *stricter*: it hands over less, and it
asks where it used not to. A credential that used to reach a client
without a question now reaches it only after the user has answered
for the pair of hosts it is asked about.
