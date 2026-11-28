# Proposal

## Why

A browser that speaks the protocol could not read what the plugin
answered it.

The answer carries a nonce of its own, and the fields the answer
carries are encrypted under that nonce: the client reads the nonce from
the answer and decrypts the fields with it. The plugin made the
answer's nonce *after* it had encrypted the fields, so the fields were
encrypted under the *request's* nonce while the answer named another
one. Every client decrypted garbage, and the extensions that speak the
protocol — KeePassHelper and KeePassHttp-Connector — threw the garbage
away instead of showing it to the user.

Two smaller things stood in the way as well.

The `set-login` answer carried no verifier at all, so a client could
not tell that the answer came from the plugin that holds its key. The
reference puts a verifier in every answer that reports the request was
carried out.

The plugin answered with the status 200 when no database was open, so a
client could not tell a closed database from a server that is not
there. The reference answers 503 when the database is closed, and the
extensions read that status as "the database is not open" and say so
to the user.

## What Changes

- **The fields an answer carries are encrypted under the answer's own
  nonce.** The nonce is made before the fields are encrypted, so that
  the two agree, and a client can decrypt what it is given. The
  specification already says this; the code did not do it.

- **Every answer that reports the request was carried out carries a
  verifier.** The verifier is the answer's nonce encrypted with the
  client's key.

- **The plugin says that the database is closed.** A request that
  arrives when no database is open is answered with the status 503 and
  an error that says so.

## Capabilities

### Modified Capabilities

- `protocol`: the answer's encryption, the verifier every answer
  carries, and the status the plugin answers with when no database is
  open.

## Impact

- **The handlers change.** The nonce an answer is encrypted under is
  made before the answer's fields are encrypted, and the `set-login`
  handler gains the verifier the other handlers already carry.
- **The answer carries a status.** The transport writes the status the
  answer names, and the answer names 503 when no database is open.
- **The seam to the database grows by one method.** The plugin asks
  the host whether a database is open, which the interface already
  answers.
- **Nothing else changes.** The protocol's shapes, the cipher, the
  access control and the options are as they were.
