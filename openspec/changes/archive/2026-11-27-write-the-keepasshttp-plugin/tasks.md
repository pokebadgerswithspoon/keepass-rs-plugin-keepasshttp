# Tasks

## 1. The crate and the seam to the database

- [x] 1.1 Lay the crate out: a `cdylib` that depends on `keepass-plugin-api` by path, with `#![deny(unsafe_code)]`, and the modules the plan describes — the protocol's shapes, the cipher, the handlers, the entry search, the options, the listener. Verify: `cargo build --release` produces the library, and `cargo clippy --all-targets` reports nothing.
- [x] 1.2 Declare the trait the plugin needs of the database, and implement it over the host's table: the identity, the search, the fields, the writes, the group's creation and the notification. Verify: a test drives the implementation against a stub host and asserts it reaches each of them.
- [x] 1.3 Implement the same trait over a map, for the tests. Verify: a test asserts the map holds what was written to it, and reports what it does not hold as absent.

## 2. The shapes and the cipher

- [x] 2.1 Write the request and answer shapes with the member names the protocol uses, and write the answers so that a member the answer does not have is left out. Verify: a test asserts an answer that failed carries the request's type, the version and the identity and nothing else, and that an answer with no entries carries no count.
- [x] 2.2 Read the requests leniently: a member's name is matched exactly and then case-insensitively, a member the plugin does not know is ignored, and a field the reference declares as a string may arrive as a boolean. Verify: a test for each of the three.
- [x] 2.3 Write the cipher: AES in CBC mode with PKCS#7 padding and a 256-bit key, the nonce as the initialisation vector, and the verifier built by encrypting the base64 text of the nonce. Verify: a test asserts the bytes the plugin produces for a fixed key, nonce and value, with the expected bytes written out in the test.
- [x] 2.4 Verify a request's verifier against the key it names, and compare in constant time. Verify: a test asserts a verifier that decrypts to the request's nonce is accepted, and one that decrypts to anything else is refused.

## 3. The handlers

- [x] 3.1 Write the `test-associate` and `associate` handlers: the first answers whether the key the client names is one the plugin holds, and the second asks the user to name the key, keeps it, and answers with the name. Verify: tests drive both against the map, asserting the answers and the state each leaves behind.
- [x] 3.2 Write the matching: find the candidates by searching for the request's host and for the host above it, and decide entry by entry whether each one matches, with the domain boundary. Verify: a test asserts a request for `login.example.com` finds the entry for `example.com`, and a request for `notexample.com` does not.
- [x] 3.3 Write the `get-logins` and `get-logins-count` handlers: the entries the URL matches, each with its title, user name, password and identifier, and the number of them. Verify: a test drives both against the map and asserts the answers carry the same entries and the same count.
- [x] 3.4 Write the `get-all-logins` handler: the entries whose title or URL looks like a domain or a URL, with no password among them. Verify: a test drives it against the map and asserts no answer carries a password.
- [x] 3.5 Write the `set-login` handler: write the user name and the password onto the entry the request names, or into a new entry in the plugin's own group, and answer whether it was written. Verify: a test drives it against the map and asserts the entry carries what the request carried, and that a new entry lands in the plugin's group.
- [x] 3.6 Write the `generate-password` handler: one entry carrying the generated password and the number of bits it is worth. Verify: a test drives it against the map and asserts the answer carries a password and a number of bits.

## 4. The access control

- [x] 4.1 Ask the user before a credential is handed over, naming the client and the entries the plugin found, and hand them over only if the user allows. Verify: a test drives the handler with a stub that allows, and one that denies, and asserts what each was given.
- [x] 4.2 Keep the allowed and the denied hosts on the entry itself, and keep them only when the user has said to remember them. Verify: a test asserts the entry carries the hosts, and that it carries none when the user does not say to remember them.
- [x] 4.3 Narrow what a request may be given by the realm it carries and the realm the entry carries. Verify: a test asserts an entry is not handed to a request with a different realm, nor to one with no realm.
- [x] 4.4 Tell the user when a credential has been handed over, naming the client and the entries, and tell the user nothing when nothing was handed over. Verify: a test asserts the notification is made in the first case and not in the second.

## 5. The state and the options

- [x] 5.1 Keep the options through the host under the plugin's own name, and give each of them the default the reference plugin uses. Verify: a test asserts an option that was written reads back, and that an option that was not written has its default.
- [x] 5.2 Keep the keys in one entry of the open database, one protected field per key, named by the label the user gave. Verify: a test asserts the entry carries the key under its label, and that the field is protected.
- [x] 5.3 Find the settings entry by its title with an anchored search, and find the key by its field name. Verify: a test asserts the plugin finds the entry it wrote, and that an entry whose title merely mentions the settings entry is not found.
- [x] 5.4 Keep the keys per database: a key shared against one database is not found against another. Verify: a test asserts the key is not found when the identity of the database has changed.

## 6. The transport and the shutdown

- [x] 6.1 Bind the listener on the loopback interface and the port the options name, and refuse to bind anywhere else. Verify: a test asserts the listener is bound to the loopback interface.
- [x] 6.2 Read a request with `httparse` and its body by its content length, and refuse a body that has no content length or that is chunked. Verify: a test on the loopback interface asserts each of the three.
- [x] 6.3 Handle each connection on a thread of its own, and answer with the content type `application/json`. Verify: a test on the loopback interface asserts the answer's content type and that two connections are answered at once.
- [x] 6.4 Stop the listener and join the threads when the plugin is dropped, and let a thread that is waiting for the user to answer give up. Verify: a test asserts the drop returns while a question is outstanding.

## 7. The plugin's entry points

- [x] 7.1 Implement the plugin's trait: start the listener, keep the host's table, and report that the plugin cannot work here when the host has no table. Verify: a test asserts the plugin refuses a host with no table.
- [x] 7.2 Contribute the items the plugin offers to the window's menus, and answer for them: the options, the removal of every key, and the start and stop of the listener. Verify: a test asserts the items are contributed and that choosing one runs the thing it names.
- [x] 7.3 Write the two exported symbols through the interface's macro, and check that the library exports them. Verify: a test asserts the library carries both symbols, and `kp plugins` lists the plugin.
- [x] 7.4 The workspace is clean. Verify: `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test` report nothing.
