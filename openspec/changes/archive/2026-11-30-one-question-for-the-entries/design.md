# Design

## Context

The access control lives in `src/handlers.rs`. `the_entries` walks the
candidates a URL matches and asks `may_be_handed_over` about each one
in turn; that function decides about one entry and, when the decision
is not already made, asks the user about that entry alone.

Two handlers share `the_entries`: `get_logins`, which hands the entries
over, and `get_logins_count`, which counts them. The count therefore
asks the user too.

The interface's dialog is a title, a line of text and a list of
fields — a line of text, a choice, or a box that is ticked or not.
There is no list widget, and there is no way to ask a question about
one item of a list. The answer carries no identifier for the question
it answers, so the plugin asks one question at a time and pairs the
answer with the question by their order (`src/user.rs`).

The reference has a form of its own for this — `AccessControlForm` —
with a list of the entries, an **Allow** button, a **Deny** button
and a **Remember this decision** box.

## Goals / Non-Goals

**Goals:**

- The part of the access control that can be decided without the user
  is separate from the part that cannot.
- A request that needs a decision asks once, and the question is about
  every entry the decision is for.
- A request that hands nothing over asks nothing.

**Non-Goals:**

- The reference's rule that an entry whose *title is* the host needs no
  question. The plugin asks about every entry it has not been given
  permission for.
- The order of the checks that decide without the user. The realm, the
  deny list, the allow list and the always-allow option keep the order
  they have.
- Anything that needs a capability the interface does not have.

## Decisions

### The decision about an entry is made before the user is asked

The access control becomes a verdict per entry, and the verdicts are
taken before anything is asked:

```
enum Verdict { Allowed, Refused, Undecided }
```

`Allowed` means the entry may be handed over and the user need not be
asked — the host is in the entry's allow list, or the always-allow
option is on. `Refused` means the entry may not be handed over and the
user need not be asked — the realm does not match, or the host is in
the entry's deny list. `Undecided` means the user is to decide.

The verdicts are taken in the order the entries are found, and the
entries that come out `Undecided` are set aside. Only then is the
question asked, and it is asked once:

```
the_entries(...)
  │
  ├─ for each candidate that matches the URL:
  │      Allowed    ->  kept
  │      Refused    ->  dropped
  │      Undecided  ->  set aside
  │
  ├─ the set-aside entries, if there are any:
  │      one question, naming the client and listing them all
  │      allowed  ->  every one of them is kept
  │      denied   ->  none of them is kept
  │      remember ->  the decision is written on each of them
  │
  └─ sorted by the distance, and then by the key the user chose
```

**Alternative considered.** Keep `may_be_handed_over` as it is and
collect the questions as the loop goes. Rejected: the question stays
in the middle of the matching loop, so the count request would have to
be told to suppress it, and the flag would be threaded through the
loop rather than around it.

### The question lists the entries in its text

The interface's dialog has a line of text and fields, and no list
widget. The names of the entries go in the text, one to a line, which
is the shape the question already has — the reference's form shows the
same names, in a list that scrolls.

**Alternative considered.** Add a list field to the interface. Rejected
outright: the interface is frozen, and a capability the plugin needs
and the interface does not have is added to keepass-rs, in an OpenSpec
change there. This change needs no new capability.

**Alternative considered.** Keep one question per entry, with the names
of all of them in each. Rejected — that is N dialogs, which is the
thing being fixed.

### One answer covers every entry

The reference's form has one **Allow** button and one **Deny** button
for the whole list, so its one decision covers every entry it names.
The plugin's question is a choice between "Allow" and "Deny", so its
one answer covers every entry it names in the same way. The port
follows the reference here.

The entries that were already allowed are not the question's business,
and they are handed over whatever the answer is. The reference keeps
them too — it removes only the entries it asked about:

```csharp
if (!f.Allowed)
    items = items.Except(needPrompting);
```

**Alternative considered.** A choice per entry, all in one dialog.
Rejected: the interface's dialog has no per-item choice, and the
question would no longer be the reference's question.

### The decision is written on each of the entries

The reference writes the decision on each entry it asked about, and on
no other:

```csharp
foreach (var e in needPrompting)
{
    var c = GetEntryConfig(e.entry);
    var set = f.Allowed ? c.Allow : c.Deny;
    set.Add(host);
    SetEntryConfig(e.entry, c);
}
```

The plugin writes the host into the allow list, or the deny list, of
each entry the question was about. The entries that were already
allowed are not touched: the reference does not write on them either.

**Alternative considered.** Write the decision on the first entry only.
Rejected — the entries are independent of one another, and the next
request may well match a different one.

### A request that hands nothing over asks nothing

The reference's count handler calls `FindMatchingEntries`, which
filters by the allow list, the deny list, the realm and the URL, and
never asks. The question is only in `GetLoginsHandler`. The plugin's
own specification says the user is asked "before it hands a credential
over", and a count hands nothing over.

The count is therefore the number of the entries the request *would* be
given — the entries that are allowed, and the entries the user has not
decided about yet. It can be more than the list the user goes on to
allow, and the reference has the same property.

**Alternative considered.** Keep asking on the count, so that the count
and the list always agree. Rejected: it puts a dialog in front of the
user for a request that hands nothing over, and a client that polls
the count would do so on every poll.

### The matching loop computes what it needs about an entry once

Three things the loop needs are computed once, where they were computed
more than once:

- the **realm**, which was decrypted inside the loop, for every
  candidate. It is decrypted once, before the loop.
- the **URL**, which was lowercased inside the loop, for every
  candidate. It is lowercased once, before the loop.
- the **sort key**, the user name or the title. The comparator read it
  from the interface on every comparison, so a sort of *n* entries
  crossed the boundary *O(n log n)* times. It is read once per entry,
  when the entry is found.

None of these is a goal of the change. All of them fall out of the
restructure, and all of them are cheaper than they were.

## Risks / Trade-offs

- **The question's text grows with the number of entries.** The
  reference's form scrolls; the interface's dialog does not, so a URL
  that matches many entries makes a tall dialog. → The entries that
  need a decision are the ones for one host, and there are few of them
  in practice. The dialog grows with them and no further.

- **One decision for all the entries.** A user who would allow one
  entry and deny another cannot say so. → The reference is the same,
  and the alternative is a dialog per entry. The user is asked again on
  the next request, and a remembered decision is written on every entry
  the question was about, so the next request does not ask about them
  again.

- **The count and the list can now differ.** The count is what the
  request would be given; the list is what the user allowed. → The
  reference is the same, and the protocol does not say the two agree.

- **The verdict is a third state beside allowed and refused.** A caller
  that forgets the `Undecided` arm would hand over an entry the user
  never agreed to. → The verdicts are taken in one place, and the
  entries that come out `Undecided` are the only ones the question is
  asked about.

## Secret-handling impact

Nothing changes about the secrets, and nothing about them moves.

The key is the key it was: the same AES-256-CBC transform, the same
nonce for the request, a nonce of the answer's own for the answer.
The verifier is made and checked as it was.

The question names the entries by their **titles**. A title is not a
secret — it is in the database in the clear, and the reference's form
shows the same titles — and the question carries no password and no
user name. The entries that are decided without the user are not named
to the user at all, so fewer titles reach the question than before.

The notification that follows a handover is unchanged: it names the
client and the entries that were handed over, and it carries no
password.

Nothing is written to the database that was not written before: the
decision is still the host in the allow list or the deny list of the
entry, in the entry's own `KeePassHttp Settings` field, and the field
keeps its shape.
