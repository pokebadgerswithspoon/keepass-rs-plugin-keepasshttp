# Tasks

## 1. The answer's encryption

- [x] 1.1 Make the answer's nonce before the fields the answer carries are encrypted, and encrypt those fields under it. Verify: a test asserts that a field of an answer decrypts, with the client's key and the answer's own nonce, to the text it carries.
- [x] 1.2 Put a verifier in every answer that reports the request was carried out, the `set-login` answer among them. Verify: a test asserts that the answer to a `set-login` carries a verifier that decrypts, with the client's key and the answer's nonce, to the answer's nonce.
- [x] 1.3 Drive the exchange the way a browser does — the association, the request for the entries, and the decryption of the answer — and assert that the entries come back readable. Verify: a test in `tests/protocol.rs` reads the title, the user name and the password of an entry out of the answer.

## 2. The status the plugin answers with

- [x] 2.1 Ask the host whether a database is open, over the seam the plugin keeps to it. Verify: a test asserts that the seam answers what the host says, and that the map can be made to have no database.
- [x] 2.2 Answer a request that arrives when no database is open with the status 503 and an error that says so. Verify: a test drives a request against a database that is not open and asserts the status and the error.
- [x] 2.3 Write the status the answer names into the answer the transport sends. Verify: a test speaks HTTP to the server and asserts the status line.
