# Tasks

## 1. The answer's shape

- [x] 1.1 Give the answer's entry a member that carries a list of a
  key and a value, and leave it out when the answer carries no
  fields; verify with a test that the member is absent when there are
  no fields, and that it is present, and named as the reference names
  it, when there are.
- [x] 1.2 Encrypt the key and the value under the nonce the answer
  names, the way the other members of an entry are encrypted; verify
  with a test that the fields decrypt with the client's key and the
  answer's nonce, and that they are not in the clear.

## 2. The fields of an entry

- [x] 2.1 Ask the host what fields an entry carries — the
  `entry_field_count` and `entry_field_name` capabilities — and read
  each of their values with the call that reads a field by name;
  verify with a test that the fields of an entry are read, and that
  the answer carries the entry's own fields and not the title, the
  user name or the password a second time.
- [x] 2.2 Give the double for the database the fields of an entry, so
  that the tests can have an entry that carries fields of its own;
  verify with a test that the double reports the fields it was given.

## 3. The rules

- [x] 3.1 Narrow the fields to the ones whose name begins with
  `KPH: ` and strip the prefix, when the option that narrows them is
  on; verify with a test that a field with the prefix is answered
  with under its name without the prefix, and that a field without it
  is not answered with.
- [x] 3.2 Order the fields by their name, and answer with no fields
  for the request that asks for every entry that looks like a URL;
  verify with a test that the fields come in the order of their
  names, and that the request for every entry answers with no fields.

## 4. The options

- [x] 4.1 Add the two options, read them with the capabilities in
  hand, and offer them only when the host can say what fields an
  entry carries; verify with a test that the options are offered by a
  host that can and are not offered by a host that cannot, and that
  the option that answers with the fields is off by default and the
  option that narrows them is on by default.

## 5. The documentation

- [x] 5.1 Name the options, the rules and the member in the plugin's
  own documentation, and record that the capabilities come from the
  interface's version 11; verify that the crate's documentation builds
  without warnings.
