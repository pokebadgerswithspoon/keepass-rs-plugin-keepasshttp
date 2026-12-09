# Tasks

## 1. The verdict

- [x] 1.1 Make `the_verdict` in `src/handlers.rs` ask whether **every**
  host the request names is settled, rather than whether any of them
  is: the host the request asked for, and the host the form is
  submitted to where the request carries one — verify with a test that
  an entry whose allowed list carries the request's own host and not
  the second URL's host is now put to the user, and that one whose
  allowed list carries both is not.

- [x] 1.2 Make a host settled when the entry's allowed list carries it
  **or** when the entry's own title is that host — verify with a test
  that an entry whose title is the host the request asked for is
  handed over without a question even when its allowed list does not
  carry that host.

- [x] 1.3 Keep the denied list ahead of the allowed list, and keep a
  host in it refusing the entry whatever else is settled — verify with
  a test that an entry whose denied list carries the request's own
  host is handed to no one, and that the denied list still wins over
  the allowed list for the same host.

## 2. The remembering

- [x] 2.1 Give `remember` in `src/handlers.rs` both of a request's
  hosts, and have it write both of them — into the allowed list when
  the user allowed, into the denied list when the user denied, each
  taken out of the other list as the plugin does today — verify with a
  test that an allowed request that names two hosts leaves both of
  them in the entry's allowed list, and that a refused one leaves
  both in the denied list.

- [x] 2.2 Pass both hosts from `the_entries`, where the question is
  asked and the answer is remembered, and keep the question naming
  the host the form is submitted to — verify by reading the call site
  back, and by a test that the question still names that host.

## 3. The tests

- [x] 3.1 Correct the test that asserts the second URL's host alone
  spares the user the question, so that its entry carries both hosts
  in its allowed list — verify that the test suite passes, and that
  the test still fails when the rule is the old one.

- [x] 3.2 Add the test for the case the change is about: an entry
  whose allowed list carries the request's own host and not the second
  URL's host — verify that the user is asked, and that the credential
  is handed over only when the user allows it.

- [x] 3.3 Add the test for the entry the plugin creates: an entry
  whose title is its host and whose allowed list carries the form's
  host is handed over without a question — verify by driving the
  `set-login` request and then the `get-logins` request that follows
  it, and asserting that the second one asks nothing.

- [x] 3.4 Add the test for the remembering: an allowed request that
  names two hosts puts both of them in the entry's allowed list, and
  the next request for the same pair asks nothing — verify by
  asserting the entry's list and then asking the user again.

## 4. The documentation

- [x] 4.1 Rewrite the README's paragraph on the access control so that
  it says a request is only handed over without a question when every
  host it names has been allowed, and that the answer allows both of
  them — verify by reading the paragraph back against the handlers,
  and by checking that it no longer says the second URL's host alone
  spares the question.
