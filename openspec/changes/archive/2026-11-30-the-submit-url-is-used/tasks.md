# Tasks

## 1. The second URL

- [x] 1.1 Read the request's second URL beside its own URL, and treat one that does not decrypt as one that is not there. Verify: a test asserts that a request carrying a second URL that does not decrypt is answered as it would have been without one.
- [x] 1.2 Measure how well each entry matches against the second URL where the request carries one, and against the request's URL where it does not. Verify: a test asserts that the entry that matches the second URL best is the one that is handed over, and that the request's own URL is used where there is no second URL.

## 2. The access control

- [x] 2.1 Hold the entry against the second URL's host in the access control: a host in the deny list is never given, and a host in the allow list is given without asking. Verify: tests assert that a denied second URL's host keeps the entry from being handed over, and that an allowed one spares the user the question.
- [x] 2.2 Name the host of the second URL in the question. Verify: a test asserts that the question names the second URL's host.
- [x] 2.3 Record the second URL's host among the hosts a new entry has allowed, where it is not the host the request asked for. Verify: a test asserts that the new entry carries the host, and that an entry created without a second URL carries none.

## 3. The checks

- [x] 3.1 `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets` all pass. Verify: they pass.

## Workflow follow-up

- Apply the change with `/opsx-apply`.
- Archive it with `/opsx-archive` when the tasks are done; the delta is applied to `openspec/specs/protocol/spec.md` and to `openspec/specs/access-control/spec.md` on the way.
