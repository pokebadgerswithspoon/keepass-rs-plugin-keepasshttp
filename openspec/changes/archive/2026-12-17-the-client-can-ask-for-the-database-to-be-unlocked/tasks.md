# Tasks

## 1. The options the host can carry

- [x] 1.1 Read the host's interface version in the plugin's own code,
  and carry the capabilities it names — the unlock, and the two the
  other changes need — in one place, so that the options and the
  handlers agree on what the host can do; verify with a test that the
  capabilities are read from the version and that a host of the older
  version has none of them.
- [x] 1.2 Make the plugin's options conditional on those
  capabilities: the options are read with the capabilities in hand,
  and the dialog lists the options the host can carry; verify with a
  test that the options of a host that cannot be asked are not
  offered, and that the options of a host that can are.

## 2. The ask

- [x] 2.1 Ask the host over its table — the `unlock_database`
  capability — and verify with a test that the call is made when the
  database is closed, and that it is made once for one request.
- [x] 2.2 Ask when the request asks for it, and when the option is
  on, and not otherwise; verify with a test that a request that asks
  for the unlock gets one, that a request that does not and the option
  that is off gets none, and that the option that is on gets one for
  every request.

## 3. The answer

- [x] 3.1 Answer the request that arrives while the database is
  closed with the status that says the database is not open, whether
  the unlock was asked for or not; verify with a test that the status
  and the error are the ones the plugin answers today, and that the
  plugin does not wait for the user.

## 4. The documentation

- [x] 4.1 Name the option and the behaviour in the plugin's own
  documentation, and record that the capability comes from the
  interface's version 11; verify that the crate's documentation
  builds without warnings.
