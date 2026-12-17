# keepass-rs-plugin-keepasshttp

A [keepass-rs](https://github.com/pokebadgerswithspoon/keepass-rs) plugin
that serves the **KeePassHTTP** protocol: it lets a browser extension ask
the open database for the credentials of a site, over HTTP, on the
machine's own loopback interface.

It is a port of [pfn/keepasshttp](https://github.com/pfn/keepasshttp) — the
original C# plugin for KeePass 2.x — to the plugin interface keepass-rs
publishes.

---

## Status

The plugin is **implemented**. It serves the protocol's core against
the keepass-rs plugin interface as it stands.

| protocol request | what it needs | available today |
| --- | --- | --- |
| `test-associate` | the database's identity, to answer with a `Hash` | ✓ |
| `associate` | storing an AES key in the database, asking the user | ✓ |
| `get-logins` | searching by URL, reading entries | ✓ |
| `get-logins-count` | the same | ✓ |
| `get-all-logins` | the same | ✓ |
| `set-login` | writing an entry's fields | ✓ |
| `generate-password` | generating a password | ✓ — the plugin generates its own |

### The gaps that were closed

Three things the protocol wants that the interface did not have. All are
**host-side capabilities**, and all fit in the reserved slots the
interface froze for exactly this purpose — the shape does not change,
the interface version goes up, and no plugin is refused. Version 7
named them.

1. **The database's identity.** The protocol's `Hash` is what tells a
   client that the database changed underneath it. The original computes
   `sha1(root group UUID + recycle bin UUID)`; it has to be stable for one
   database and different for another. The host gives the plugin the
   root group's UUID, and the plugin hashes it.

2. **A notification.** The original shows a tray balloon when an entry is
   delivered, so that a user knows a credential left the database. This is
   a security behaviour, not a convenience.

3. **The creation of a group.** The plugin keeps its keys in an entry of
   its own, in a group of its own, so that the user can see what the
   plugin keeps at a glance.

Version 8 names a fourth:

4. **A write that says how a value is to be held.** The host protects
   every value a plugin writes into a custom field, because it cannot
   tell a plugin's secret from a plugin's policy. The plugin can now say
   which is which: the key the plugin shares with a client is written
   protected, and the list of the hosts the user has allowed is written
   in the clear, where the user can read it.

Version 11 names three more, and the plugin uses all of them:

5. **The unlock.** The protocol's requests carry a `TriggerUnlock`
   member, and the client that sets it wants the database opened. The
   host asks the user, on its own thread, and answers the request at
   once: the database is still locked, so the answer is the 503 that
   says so, and the client asks again.

6. **The expiry.** An entry can carry an expiry, and the reference
   plugin can hide the entries whose expiry has passed. The host says
   whether an entry has expired, and keeps the question of when "now"
   is to itself, so that the plugin and the window agree.

7. **The fields of an entry.** The reference plugin can answer with
   the fields a user added to an entry — a TOTP seed, a number the
   site shows. The host says what fields an entry carries; the values
   are read with the call that reads a field by name. The fields are
   answered with under the name the user gave them, and only the ones
   whose name begins with `KPH: ` unless the user says otherwise.

The interface has grown since, and not every version is one the plugin
uses: version 9 named the registry that hands a capability's table
over, and version 10 named three capabilities this plugin does not use
— the plugin's panel, the host's surface and the host's selection.

An option that needs one of the three is offered only by a host that
has it: on an older keepass-rs the plugin asks nothing, hides nothing
and answers with no fields, and it says so by not offering the
options.

A third gap was closed after the plugin was planned: a call the host
carries out on the window's thread used to leave a plugin's thread
waiting for it, and the plugin is unloaded on that same thread — the
two would wait for each other. The host now carries a plugin's write
out on the plugin's own thread, under the model's lock.

---

## The reference implementation

The original is a C# KeePass 2.x plugin. It is checked out **read-only**
next to this repository, at `../keepass2-plugin-keepasshttp`, and is the
authority on the protocol.

```
../keepass2-plugin-keepasshttp/
├── KeePassHttp/
│   ├── KeePassHttp.cs      the plugin: the HTTP listener, the menu item
│   ├── Handlers.cs         one handler per protocol request
│   ├── Protocol.cs          the request, response and entry shapes
│   ├── ConfigOpt.cs         the plugin's own options
│   └── OptionsForm.cs       the options dialog
└── README.md                the protocol, described in detail
```

Read `KeePassHttp/Protocol.cs` for the wire format and
`KeePassHttp/Handlers.cs` for what each request does. The protocol
documentation in the reference's `README.md` is the best single
description of the exchange.

**Licence.** The reference is GPL-3.0. This port is a derivative work, so
it is GPL-3.0. keepass-rs itself is GPL-2.0-or-later, which permits the
two to be combined and distributed under GPL-3.0.

---

## Building

The plugin is a `cdylib` that exports two symbols. The
`keepass_plugin_api::plugin!` macro writes both.

```toml
[package]
name = "keepass-rs-plugin-keepasshttp"
version = "0.1.0-dev"
edition = "2021"

[lib]
# The cdylib is what the application loads; the rlib is what the
# tests link against.
crate-type = ["cdylib", "rlib"]

[dependencies]
keepass-plugin-api = { path = "../keepass-rs/crates/keepass-plugin-api" }
```

```sh
scripts/build --release
```

The result is `target/release/libkeepass_rs_plugin_keepasshttp.so` — the
file name does not matter, only that it ends in `.kpplugin` and that the
platform's loader can open it.

`scripts/build` carries the flags that remap the paths of the machine
that built it, so that the plugin holds no path of it: a panic message
in a user's session should not name the machine that built the plugin.

`scripts/package-plugin` names it for the version and the platform it
was built for:

```sh
scripts/package-plugin 0.1.0-dev linux-x86_64
# keepasshttp-0.1.0-dev-linux-x86_64.kpplugin
```

That is the file the application loads, and it is the file a release
carries.

### The Debian package

The plugin is a Debian package as well, so that it is installed and
upgraded by the system's own package manager instead of being copied
into a folder by hand. `scripts/package-deb` makes it:

```sh
scripts/package-deb 0.1.0-dev linux-x86_64
# keepass-rs-plugin-keepasshttp_0.1.0~dev-1_amd64.deb
```

The package holds one file: the plugin, in
`/usr/share/keepass-rs/plugins/keepasshttp.kpplugin` — the folder the
application looks in for the plugins the system's own packages install.
The file is named without the version, because the version is in the
package's own name.

The package depends on the application, `keepass-rs (>= 0.3.0)`, and
that is not a formality: the application is what finds the plugin, and
0.3.0 is where it began to look in that folder. A package that
depended on nothing would install on a machine whose application never
looks there, and the plugin would sit in the folder doing nothing.

The folder is the system's own: the package creates it, and it is not
writable by anybody else. A plugin in it runs in the application's
process and can read the configuration file, which holds the stored
credentials — so a person who could write a file into that folder
could plant a plugin that reads another person's credentials.

The package is made of a plugin that carries no path of the machine
that built it. `scripts/build` remaps those paths, and the packaging
refuses to make a package of a plugin that carries one.

### Depending on the API

`keepass-plugin-api` is not published to crates.io. A path dependency
works while developing against a checkout of keepass-rs; a **git
dependency pinned to a tag** is what a released plugin uses:

```toml
keepass-plugin-api = { git = "https://github.com/pokebadgerswithspoon/keepass-rs", tag = "v0.2.0" }
```

The tag is pinned in the manifest, beside the version it belongs with:

```toml
[package.metadata.keepasshttp]
interface-tag = "v0.2.0"
```

`scripts/interface` reads it, rewrites the dependency to pin it, and
says whether the tag is there:

```sh
scripts/interface current   # v0.2.0
scripts/interface exists    # whether the tag is in keepass-rs
scripts/interface pin       # write the dependency that pins the tag
scripts/interface unpin     # write the path dependency back
```

A release is built against the tag the manifest names, and **fails**
when that tag is not there: a release built against another interface
is not the release its own tag says.

The interface version is frozen, so a plugin built against any version
from 6 up works with every later application. See `AGENTS.md`.

---

## The releases

The version in `Cargo.toml` is a **development** version: it carries a
`-dev` suffix, always, so that a build of the codebase is never
mistaken for a release.

There is one branch. `main` is where the work lands, and it is where
the release is made from.

```
+------------------------------------------+
|  main        the branch work lands on,   |
|              and the branch a release    |
|              is made from                |
+------------------------------------------+
        |                    |
        v                    v
   a prerelease          a release
   per merge             per hand
```

- **A merge into `main`** publishes a **prerelease**, marked as one.
  Its version is the codebase's version with the commit's hash added,
  so it sorts *before* the release it precedes, and every merge
  publishes one of its own. It carries the plugin for Linux on x86-64
  and the sources of the merged commit.

- **A job that is started by hand** publishes a **release**, of the
  commit `main` holds. Its version is the codebase's version reduced
  to `MAJOR.MINOR.PATCH` — the `-dev` suffix dropped, just clear
  semver — and its tag, its assets and the plugin it carries all
  carry it. It carries the plugin for Linux on x86-64, for macOS on
  Apple silicon and for Windows on x86-64, the Debian package of the
  plugin for Linux, and the sources.

A release leaves **two commits** on `main`. The first carries the
released version, and it is the commit the release is built from and
the commit the release's tag points at. The second carries the next
development version, so that `main` is a development branch again. The
tag and the branch are pushed together, in one transaction: either
both land or neither does.

How the version moves on is chosen when the job is started. By default
the **minor** is raised and the patch set to zero — but a version that
already carries a patch is on a patch line, and then the patch is
raised and the minor is left alone. The job offers a patch bump, a
minor bump and a major bump as well, and each raises what it names.

The prereleases are snapshots of one commit, superseded within hours,
and a cleanup removes the ones that have been published for more than a
fortnight. A release is never removed: it is what a user downloads.

### The checks on a pull request

Every pull request runs the project's checks: the formatting check, the
lint check, the test suite, the specification validation and the
specification-drift check. Each reports its own outcome, so that a
failing check does not hide the checks after it.

A pull request may also be built for one platform. The labels
`build:linux`, `build:macos` and `build:win` ask for a build; they
are read without regard to case, and the first one that asks wins. The
artefact is named as a development build, and it is mentioned in a
comment on the pull request, with the previous build's entry struck
through when it is rebuilt.

A pull request's build is a development build and never a release.

### What the CI needs

The application is private, so the checks cannot read it with the
run's own token. They read it with a token of the repository's own, if
there is one:

| secret | what it is |
| ------ | ---------- |
| `KEEPASS_RS_TOKEN` | a token that may read `pokebadgerswithspoon/keepass-rs` |

Without it the checks cannot check the application out, and the build
cannot fetch the interface a release is pinned to. When the application
is public, the run's own token is enough and no secret is needed.

---

## Installing

keepass-rs loads a plugin from a folder, and the file has to end in
`.kpplugin`. The folder is, in order of precedence:

1. `--plugin-dir` on the command line;
2. the `plugins` key in the configuration file;
3. `./plugins`, relative to the working directory.

### From the Debian package

The package installs the plugin where the application looks for the
plugins the system's own packages install, and it depends on the
application:

```sh
sudo apt install keepass-rs-plugin-keepasshttp
```

The plugin ends up in `/usr/share/keepass-rs/plugins/`, and the
application finds it there without being told where it is. Nothing has
to be copied and nothing has to be configured.

### By hand

A plugin can also be copied into a folder of the user's own, and the
application pointed at it:

```sh
mkdir -p ~/.local/share/keepass-rs/plugins
cp target/release/libkeepass_rs_plugin_keepasshttp.so \
   ~/.local/share/keepass-rs/plugins/keepasshttp.kpplugin
```

Then point the configuration file at that folder:

```json
{ "plugin_dir": "/home/you/.local/share/keepass-rs/plugins" }
```

A plugin in the user's own folder is searched before the system's own,
so a copy that was put there by hand is the one that is used — and the
packaged one is reported as a copy that was not needed.

`kp plugins` lists what was found, what loaded, and why the others did
not:

```
$ kp plugins
The plugins in /home/you/.local/share/keepass-rs/plugins:
  keepasshttp 0.1.0 (Serves the KeePassHTTP protocol)
    /home/you/.local/share/keepass-rs/plugins/keepasshttp.kpplugin
  ... and the ones that could not be loaded, with the reason ...
```

---

## Using it

The plugin listens on `http://localhost:19455/` by default — the port the
original uses, so that existing clients work without configuration.

The exchange has two phases.

**Associating** — the client asks for permission and the server answers
with a key id. This happens once per client.

```
client -> server   {"RequestType":"test-associate","TriggerUnlock":false}
server -> client   {"RequestType":"test-associate","Success":false, ...}
client -> server   {"RequestType":"associate","Key":"<base64 aes key>", ...}
                    <- the user is asked, and the key is stored in the database
server -> client   {"RequestType":"associate","Success":true,"Id":"<label>", ...}
```

**Using** — every later request is encrypted with the key that was
associated. The `Url` field is encrypted with it, and so is every field
of the response.

```
client -> server   {"RequestType":"get-logins","Id":"PHP",
                     "Nonce":"<base64 iv>","Verifier":"<base64>",
                     "Url":"<base64 encrypted url>", ...}
server -> client   {"RequestType":"get-logins","Success":true,"Count":1,
                     "Entries":[{"Name":"...","Login":"...","Password":"..."}], ...}
```

The `Nonce` is the AES IV, and the `Verifier` is the nonce encrypted with
the key — it proves to the client that the server holds the key it
thinks it does.

A request may carry a **second URL**, in the `SubmitUrl` field: the URL
the form on that page is posted to. It is encrypted like the `Url`. The
plugin uses it where the reference does — the entries are matched
against it, so that the entry whose URL is closest to where the form
goes is the one that is handed over; the host it names is held against
the entry in the access control, and has to be allowed for the entry
to be handed over without a question; the question names it; and an
entry the plugin creates records it among the hosts it has allowed.

### In a browser

The extensions that speak this protocol are
[KeePassHelper](https://webextension.org/listing/keepass-helper.html)
for Chrome and
[KeePassHttp-Connector](https://addons.mozilla.org/firefox/addon/keepasshttp-connector/)
for Firefox. Both of them work against this plugin.

The database has to be open: a request that arrives when there is none
is answered with the status 503, and the extensions read that as "the
database is not open" and say so.

A request may ask for the database to be unlocked, with the
`TriggerUnlock` member the protocol defines. The plugin then asks the
host to have the user unlock it, on the application's own thread, and
answers the request at once: the database is still locked, so the
answer is the 503 above, and the client asks again. The user can also
say that the plugin should always ask — the option is in the plugin's
own options, and it is off by default.

The first time a client asks, the plugin asks the user to name the key
it offers, and keeps the key in the open database. The client keeps
the name and the key on its own side, and the plugin keeps them in the
database — **so the database has to be saved**, or the key is lost when
the application closes and the client has to associate again. The plugin
cannot save the database itself, so it tells the user to save it when
it keeps a key. The keys are per database: a client that associated
against one database finds nothing in another, because the hash it
remembers is the identity of the database it associated against.

The plugin writes to the database only when it has something to write.
A request that only reads the keys — a browser asking whether the key
it holds is one the plugin knows — leaves the database alone.

Which entries a request is given is decided by the host of its URL. The
plugin looks for the entries of that host **and of every host above
it**, so a request for `login.mail.example.com` finds the entries of
`mail.example.com` and of `example.com`. A host only counts as above
another one at a domain boundary: `notexample.com` is not above
`example.com`.

Every request that hands a credential over asks the user first. A
request names the host it is about, and — where the client sends one —
the host the form is submitted to. The entry is handed over without a
question only when **every** host the request names has been allowed:
a host allowed for one is not allowed for the other. The question names
every entry the request matched that the user has not already allowed,
and one answer covers all of them: allowing hands every one of them
over, and denying hands none of them over. The answer is kept on each
of those entries when the user says to remember it, and it keeps both
of the request's hosts.

An entry is allowed for the host it is for when its own title is that
host, which is how the entries the plugin creates are.

The list of the hosts the user has allowed and denied is kept **in the
clear**, so that the user can read it in the database and see what
they have allowed. The key the plugin shares with a client is a secret
and is kept protected. The names of the keys are in the clear too, so
that the user can see which clients have one.

This needs keepass-rs **version 8** or later, which is the version
that lets a plugin say how a value is to be held. On an older
keepass-rs the list is masked instead, and the plugin says so when it
writes it.

A request that hands no credential over asks nothing. The request for
the number of the entries a URL matches is answered with that number
without asking the user, so a browser extension that polls it is not
interrupted.

---

## The layout of this repository

```
keepass-rs-plugin-keepasshttp/
├── README.md          this file
├── AGENTS.md          how to work in this repository
├── Cargo.toml
├── src/
│   ├── lib.rs         the Plugin implementation, the macro invocation, and the
│   │                  plugin's state
│   ├── handlers.rs    the handlers, and the access control
│   ├── protocol.rs    the request and response shapes
│   ├── crypto.rs      the AES-CBC transform the protocol uses, and the secrets
│   ├── database.rs    the seam to the database, the entry search, and the field
│   │                  reads
│   ├── settings.rs    the plugin's own options, kept by the host
│   ├── user.rs        the plugin's own way of asking the user something
│   ├── host.rs        the seams over the host's table
│   └── server.rs      the HTTP listener and the thread that runs it
└── tests/
    ├── protocol.rs    the exchange, without a database
    └── transport.rs   the transport, and the plugin's entry points
```

The split is by concern rather than by layer: `protocol.rs` knows the
wire format and nothing else, `database.rs` knows how to find an entry
and nothing else, and `server.rs` is the only place the two meet.
`host.rs` is the only module that knows the interface exists: the
plugin's own seams — the database, the settings and the user — are
implemented there over the table the host gives it, and over the
plugin's own doubles for the tests.

---

## Testing

Two kinds, and both should pass before a change is offered:

```sh
cargo test          # the plugin's own tests
cargo fmt --check
cargo clippy --all-targets
```

The plugin's own tests cover the protocol — the JSON shapes, the AES
transform, and the handlers — against a stub host. Nothing in the test
suite needs a database, a display, or a network.

To see the plugin in the real application, build it, copy it into a
plugin folder, and start keepass-rs with `--plugin-dir` pointing at it.
`kp plugins` says whether it loaded.
