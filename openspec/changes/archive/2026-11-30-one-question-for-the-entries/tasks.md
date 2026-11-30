# Tasks

## 1. The decision about an entry

- [x] 1.1 Replace the per-entry question with a verdict about the entry — allowed, refused, or the user is to decide — and keep the order of the checks that are made without the user. Verify: `cargo test` passes, and the verdict is what the old question answered for the entry it was asked about.
- [x] 1.2 Set the entries that need a decision aside as the candidates are walked, and ask the user **once** about all of them. Verify: a test asserts that a request matching three entries asks the user once, and that the question names all three.
- [x] 1.3 Apply the one answer to all of them: allowed keeps every one of them, denied keeps none of them. Verify: a test asserts that an allowance hands all of them over, and a denial hands none of them over.
- [x] 1.4 Keep the entries the user has already allowed out of the question, and hand them over whatever the answer is. Verify: a test asserts that the question names only the entry the user has not allowed, and that both entries are handed over when the user allows it.
- [x] 1.5 Write the decision on each of the entries the question was about, when the user says to remember it. Verify: a test asserts that every one of them carries the host, and that none of them carries it when the user does not say to remember.
- [x] 1.6 Draw the question so that it names every entry the decision is about, one to a line. Verify: a test asserts that the question's text names each of the entries.
- [x] 1.7 Say in the README that the question names every entry the request matched that the user has not already allowed, and that one answer covers all of them. Verify: the README says so.

## 2. A request that hands nothing over asks nothing

- [x] 2.1 Answer `get-logins-count` with the number of the entries the request would be given, without asking the user. Verify: a test asserts that the count request asks the user nothing, and that the number is the number of the entries that match.
- [x] 2.2 Keep the count and the list in step where the user allows everything. Verify: `the_count_and_the_list_agree` passes.
- [x] 2.3 Say in the README that a request for the number of the entries asks nothing. Verify: the README says so.

## 3. The matching loop

- [x] 3.1 Decrypt the request's realm once, before the candidates are walked, instead of once per candidate. Verify: `cargo test` passes, and a request with a realm still narrows what it is given.
- [x] 3.2 Read the sort key — the user name or the title — once per entry, when the entry is found, instead of on every comparison. Verify: `cargo test` passes, and the entries are still ordered as the user chose.

## 4. The checks

- [x] 4.1 `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets` all pass. Verify: they pass.

## Workflow follow-up

- Apply the change with `/opsx-apply`.
- Archive it with `/opsx-archive` when the tasks are done; the delta is applied to `openspec/specs/access-control/spec.md` on the way.
