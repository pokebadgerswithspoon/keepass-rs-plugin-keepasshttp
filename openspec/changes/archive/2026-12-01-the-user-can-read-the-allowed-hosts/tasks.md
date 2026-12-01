# Tasks

## 1. The seam says how a value is to be held

- [x] 1.1 The `Database` trait gains a write that names the protection, and the write that does not keeps its meaning: a custom field is written protected. Verify: a test asserts that a database which implements only the old write protects the value.
- [x] 1.2 The map the tests use implements the new write and holds the value the way it is told. Verify: a test asserts that the map holds a value written in the clear in the clear, and a value written protected protected.

## 2. The plugin says what each of its values is

- [x] 2.1 The list of allowed and denied hosts is written in the clear, and the names of the keys are written in the clear. Verify: a test asserts that the field the plugin writes the list into is not protected, and that the field the names are kept in is not protected.
- [x] 2.2 The key the plugin shares with a client is still written protected. Verify: a test asserts that the field the key is kept in is protected.
- [x] 2.3 The value written over a key when every key is removed is written protected. Verify: a test asserts that the field of a removed key is still protected and holds nothing.

## 3. The host's side

- [x] 3.1 The write over the host's table names the protection when the host speaks version 8 or later, and writes it as it was when the host is older. Verify: a test asserts that the host is given the protection the plugin said, and that a host that speaks an older version is given the write that does not name it.
- [x] 3.2 The user is told when the host is too old for the list to be readable. Verify: a test asserts that the notification is shown on such a host, and not on a host that speaks version 8.

## 4. The record

- [x] 4.1 The README says that the list of allowed and denied hosts is in the clear, and that a host that is too old masks it. Verify: the README says so.
- [x] 4.2 The plugin is whole: the tests pass, the code is formatted, and clippy is quiet. Verify: `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets` pass.
- [x] 4.3 The AGENTS.md and the README name the interface version the plugin is built against. Verify: both say version 8.
