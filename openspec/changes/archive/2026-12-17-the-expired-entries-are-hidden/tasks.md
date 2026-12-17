# Tasks

## 1. The call

- [x] 1.1 Ask the host over its table — the `entry_is_expired`
  capability — whether an entry has expired, and verify with a test
  that the answer the host gives is the one the plugin acts on, and
  that an entry the database does not hold is not treated as expired.
- [x] 1.2 Give the double for the database an expiry, so that the
  tests can have an entry that has expired and one that has not;
  verify with a test that the double reports the expiry it was given.

## 2. The filter

- [x] 2.1 Hide the entries that have expired in the loop over the
  candidates, next to the scheme filter and before the verdict is
  taken, when the option is on; verify with a test that an expired
  entry is not answered with, that the question the user is asked does
  not name it, and that it is not counted.
- [x] 2.2 Leave the entries alone when the option is off, and when
  the host cannot say which entries have expired; verify with a test
  that an expired entry is answered with in both cases.

## 3. The option

- [x] 3.1 Add the option, read it with the capabilities in hand, and
  offer it only when the host can say which entries have expired;
  verify with a test that the option is offered by a host that can
  and is not offered by a host that cannot.
- [x] 3.2 Leave `get-all-logins` alone; verify with a test that it
  answers with the expired entries among the ones that look like a
  URL.

## 4. The documentation

- [x] 4.1 Name the option and the behaviour in the plugin's own
  documentation, and record that the capability comes from the
  interface's version 11; verify that the crate's documentation
  builds without warnings.
