# Tasks

## 1. The levels the plugin looks up

- [x] 1.1 Look for the entries of every host above the request's host, and not only of the one above it. Verify: a test asserts that a request for a host with three labels finds the entry of the host at the top.
- [x] 1.2 Keep the host match that decides which of the candidates the request is given. Verify: a test asserts that a request for a host with three labels is given the entry of the host at the top, and that an entry whose host only ends in the same letters is not given.

## 2. The documentation

- [x] 2.1 Say in the README that the plugin looks for the entries of every host above the request's host. Verify: the README says so.

## 3. The checks

- [x] 3.1 `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets` all pass. Verify: they pass.

## Workflow follow-up

- Apply the change with `/opsx-apply`.
- Archive it with `/opsx-archive` when the tasks are done; the delta is applied to `openspec/specs/protocol/spec.md` on the way.
