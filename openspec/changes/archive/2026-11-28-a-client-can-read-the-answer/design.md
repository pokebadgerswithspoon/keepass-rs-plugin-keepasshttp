# Design

## The nonce the answer is encrypted under

The protocol has one nonce in a request and one in an answer, and the
two are not the same field: the request's nonce is the initialisation
vector of the fields the *client* encrypts, and the answer's nonce is
the initialisation vector of the fields the *plugin* encrypts.

The reference makes the answer's nonce when it seals the answer, and
encrypts the answer's fields afterwards:

```csharp
SetResponseVerifier(resp, aes);   // aes.GenerateIV(); resp.Nonce = ...
foreach (var entry in resp.Entries)
{
    entry.Name = CryptoTransform(entry.Name, false, true, aes, CMode.ENCRYPT);
    ...
}
```

The order is the whole of it. The plugin sealed the answer after it had
encrypted the fields, so the fields were encrypted under the request's
nonce and the answer named another one. The client reads the nonce from
the answer and decrypts with it, so it decrypted noise.

The fix is to make the nonce first and to hand it to the code that
encrypts. The seal therefore gives the nonce back.

## The verifier

The reference seals every answer that reports the request was carried
out, and the seal carries the verifier: the answer's nonce encrypted
with the client's key. The plugin did the same for every handler but
`set-login`, which answered with a success and no verifier. A client
that checks the verifier before it trusts an answer — both extensions
do — cannot read such an answer at all.

## The status

The reference answers 503 when the database is not open, and the
extensions read that status:

- KeePassHttp-Connector answers the user "KeePass database is not
  opened.";
- KeePassHelper answers the user that it cannot connect.

The plugin answered 200 with an answer that carried no hash, and the
client read that as a database without an identity rather than as a
closed database.

The plugin asks the host whether a database is open. The interface
answers that already: `database_is_open`. The plugin's seam to the
database grows a method for it, and the map — the plugin's double —
can be made to have no database.

The status travels with the answer, and the transport writes it. The
status is not part of the answer's JSON: the protocol has no member
for it, and the reference puts it in the HTTP answer only.
