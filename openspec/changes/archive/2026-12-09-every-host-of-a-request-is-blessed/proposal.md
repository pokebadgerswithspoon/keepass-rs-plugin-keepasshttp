# Proposal

## Why

The plugin's access control is looser than the reference's, in exactly
one case: a request that names two hosts, where the entry has blessed
one of them.

A request carries the host it is about, and — where the client sends
one — the host the form is submitted to. The plugin asks the user
unless the entry's allowed list carries *either* of them. The
reference asks unless it carries *both*.

The consequence is not a rule about hosts but a rule about **roles**.
The plugin's allowed list holds the hosts a form was submitted *to* —
the question names that host, and that is what is remembered. But the
plugin also reads the list as if a host blessed in one role were
blessed in the other:

```
  a form on example.com posted to accounts.example.com
  the user allows it, and "accounts.example.com" is remembered

  a form on example.com posts to evil.invalid
  the list carries "example.com" — blessed as a form destination
  the plugin hands the credential over, and nobody is asked
```

The reference cannot reach that: it requires the *pair* to be
blessed, and it remembers both hosts when the user answers, so the
question is asked once and then not again.

The plugin's own specification does not settle the case. It says the
entry is held against the host of the second URL "as well as" against
the host the request asked for, which reads like both, and then states
only the two cases where the second URL's host is allowed or denied.
What happens when the request's own host is allowed and the second
URL's host is not is not written down at all — and the code answers
it one way while the reference answers it another.

## What Changes

- **An entry is handed over without asking only when every host the
  request names is blessed.** A request names the host it is about,
  and the host the form is submitted to where it carries one. Each of
  them must be settled: the entry's allowed list carries it, or the
  entry's own title is it.
- **The entry's own title exempts it from that host.** The entries
  the plugin creates are titled with the host they are for, so they
  are settled for their own host without being blessed. The
  reference exempts them the same way, and without the exemption
  every entry the plugin creates would be put to the user again on
  every request.
- **A host the denied list carries is never settled.** An entry
  whose denied list carries either of the request's hosts is refused,
  whatever the allowed list carries — as it is today.
- **The answer blesses both hosts.** When the user allows a request
  and says to remember it, both the host the request asked for and the
  host the form is submitted to are remembered, in the allowed list or
  in the denied list as the case may be. The reference remembers both,
  and without that the question would be asked again on every request.
- **The wording of the access control is corrected.** The
  specification says the entry carries "the client" among the hosts it
  has allowed; the list carries hosts, and it is the host that is
  carried.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `access-control`: an entry is handed over without asking only when
  every host the request names is blessed; the entry's own title
  settles the host it is; the answer remembers both of a request's
  hosts; and the specification's wording of what the allowed and
  denied lists carry is corrected.

## Impact

- **`src/handlers.rs`** — `the_verdict` asks whether every host of
  the request is settled rather than whether any of them is, and
  `remember` takes both of a request's hosts.
- **`openspec/specs/access-control/spec.md`** — the requirements that
  describe when the user is asked and what is remembered are merged
  with the delta this change carries.
- **`tests/protocol.rs`** — the tests that drive the access control
  are extended to cover the case this change is about, and the ones
  that assert the old rule are corrected.
- **Nothing else.** The plugin, the protocol, the interface, the
  options and the database are all as they were. The change touches
  the parts of the protocol that decide whether a credential is handed
  over: the `get-logins` and `get-logins-count` requests, and the
  `set-login` request that creates an entry.

## Out of scope

- **The protocol.** No request type, no member of a request or an
  answer, and no cipher changes. The wire format is the reference's.
- **Which entries a request matches.** The entries are still the ones
  the request's own host matches, and the second URL still decides
  which of them matches best.
- **The question.** It still names the host the form is submitted to,
  as the reference's does.
- **A new entry.** It still carries the host the form is submitted to
  among the hosts it has allowed, and nothing else.
- **The denied list's precedence.** The plugin refuses an entry whose
  denied list carries a host before it looks at the allowed list; the
  reference looks at the allowed list first. The plugin's order is the
  stricter one, and it stays.
- **The realm.** The plugin refuses an entry that carries a realm when
  the request carries none; the reference gives it. The plugin's rule
  is the stricter one, and it stays.
- **The reference's other quirks in the same filter** — its
  comparison of a whole URL against a bare host, and its treatment of
  an entry whose title happens to be a host. Only the part that
  decides whether the user is asked is taken, and only where it is
  deliberate.
