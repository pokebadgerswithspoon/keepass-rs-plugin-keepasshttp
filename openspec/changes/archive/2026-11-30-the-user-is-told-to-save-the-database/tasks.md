# Tasks

## 1. The entry the keys are kept in

- [x] 1.1 Split the lookup of the entry the plugin keeps its keys in into a lookup that finds it and a lookup that finds it and makes it. Verify: `cargo test` passes, unchanged.
- [x] 1.2 Make the lookup that only finds it the one the key lookup, the key names and the removal of every key use, so that a request that only reads the keys writes nothing to the database. Verify: a test asserts that a request naming a key the plugin does not hold leaves the database with no entry of the plugin's own.
- [x] 1.3 Keep the lookup that makes the entry the one keeping a key uses. Verify: `a_client_associates_and_the_key_is_kept` passes.

## 2. The user is told to save the database

- [x] 2.1 Tell the user, after the plugin keeps a key, that the database has to be saved, and which client the key belongs to. Verify: a test asserts that the notification names the client and says that the database has to be saved.
- [x] 2.2 Tell the user again when a key is kept again. Verify: a test asserts that a second association makes a second notification.

## 3. The documentation

- [x] 3.1 Say in the README that the plugin tells the user to save the database when it keeps a key, and that a request that only reads the keys writes nothing to the database. Verify: the README says so.

## 4. The checks

- [x] 4.1 `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets` all pass. Verify: they pass.

## Workflow follow-up

- Apply the change with `/opsx-apply`.
- Archive it with `/opsx-archive` when the tasks are done; the delta is applied to `openspec/specs/configuration/spec.md` on the way.
