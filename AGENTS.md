# AGENTS.md

Guidance for agents working in this repository. The plan and the protocol
live in [`README.md`](./README.md); this file covers how the work is done.

## What this repository is

A keepass-rs plugin, in its own repository, built against the plugin
interface keepass-rs publishes. The reference implementation — pfn's
C# KeePassHttp plugin — is checked out read-only beside it, at
`../keepass2-plugin-keepasshttp`.

Two repositories, and the difference matters:

- **keepass-rs** (`../keepass-rs`) — the application, and the owner of
  the plugin interface. A change to the interface happens *there*, in an
  OpenSpec change, and is released with the application.
- **this repository** — the plugin. It depends on the interface; it does
  not change it.

## The branches

- **`main`** is the branch the work is merged into, and the branch a
  release is made from. There is no other branch.

A merge into the main branch publishes a **prerelease**, and a job
that is started by hand publishes a **release**. A push to the main
branch publishes neither: a prerelease is published for a merge, and a
merge is a pull request that was merged.

A release leaves two commits on the main branch: the first carries the
released version and is the commit the release's tag points at, and the
second carries the next development version. How the version moves on
is chosen when the job is started.

The version in `Cargo.toml` is a **development** version: it carries a
`-dev` suffix, so that a build of the codebase is never mistaken for a
release. A release drops the suffix, and its tag carries the plain
version.

A release is built against the keepass-rs tag that
`[package.metadata.keepasshttp] interface-tag` names, and fails when
that tag is not there. See the README for the machinery.

## The boundary

The plugin runs **in the application's process**. It can read what the
application can read: the open database, the configuration file, and the
credentials the configuration file holds. That is the price of an
in-process plugin, and the user knows it — the application says so when
it lists the plugins.

Three rules follow, and they are not negotiable:

1. **A secret is never printed, logged, or put in an error message.** A
   password is a `Secret`; it is not a `String` that wanders.
2. **A secret is cleared when it is done with.** The protocol's AES key
   and the passwords it carries live in the plugin's memory for the
   length of a request and no longer.
3. **The plugin asks; it does not reach.** The database is *queried*
   through the interface, never passed. There is no handle into the
   application's data that could go stale.

## The interface's version

The interface version is **10**, and its *shape* is **frozen**:

- the *shape* of every table that crosses the boundary is fixed — the
  size, the offsets, the order of the fields;
- a capability added later fills one of the **reserved slots** that are
  already there, and the shape does not change;
- the version number goes up when the interface *names* a capability, not
  when the shape changes;
- an application refuses a plugin built against a version below the
  freeze — but it **loads** a plugin built against a *later* version, and
  that plugin simply finds the capabilities it wants absent.

So a plugin built against version 10 keeps working when the interface
grows. That is the promise the interface makes, and it is why the plugin
does not have to be rebuilt for every new feature of the application.

### Adding a capability

A capability the plugin needs and the interface does not have is **not**
added here. It is added to keepass-rs, in an OpenSpec change, by claiming
one of the reserved slots in the host's table. The shape does not change,
the version goes up, and every existing plugin keeps working.

The database's identity, a notification, the creation of a group, and a
write that says how a value is to be held are four capabilities the
interface grew that way, and the plugin uses all four.

Version 9 named the registry — the slot that hands a capability's table
over — and version 10 named three capabilities that are reached through
it: the plugin's panel, the host's surface and the host's selection.
The plugin uses none of them.

Until then, work around the gap and say so in a comment. Do not fork the
interface, and do not reach around it.

### Depending on it

`keepass-plugin-api` is not published to crates.io. Use a path
dependency while developing against a checkout:

```toml
keepass-plugin-api = { path = "../keepass-rs/crates/keepass-plugin-api" }
```

and a git dependency pinned to a tag in a release:

```toml
keepass-plugin-api = { git = "https://github.com/pokebadgerswithspoon/keepass-rs", tag = "v0.2.0" }
```

`keepass_plugin_api::ABI_VERSION` is the version the crate speaks. A
plugin built against a crate whose version is 8 or later works with every
application from version 8 on. A plugin built against an earlier crate
still works with every application from the freeze on: it simply finds
the capabilities it does not know about absent, and the plugin says so
when it needs one.

## Writing the plugin

The plugin is a `cdylib` that exports two symbols:
`keepass_rs_plugin_manifest` and `keepass_rs_plugin_vtable`. The
`keepass_plugin_api::plugin!` macro writes both, so the plugin's own code
is the trait:

```rust
impl Plugin for KeepassHttp {
    fn initialize(&mut self, host: &Host) -> bool {
        let Some(api) = host.owned_api() else {
            return false;   // a host with no table is a host we cannot work with
        };
        // ... start the server ...
        true
    }
}
```

**`initialize` returns `false` when the plugin cannot work here.** The
application drops it and carries on — the rule the original KeePass
plugins follow, and a good one.

**The macro invocation is what exports the symbols.** The plugin's own
code is the trait; the macro writes the two exported symbols around it:

```rust
keepass_plugin_api::plugin!(
    KeepassHttp,
    contributions(),          // the items the plugin contributes to the menus
    c"keepasshttp",
    c"0.1.0",
    Some(c"Serves the KeePassHTTP protocol")
);
```

**`terminate` stops everything the plugin started.** The application
closes the plugin's library right after `terminate` returns, so a
background thread still running at that point is a crash. The server's
thread is joined there, and nothing may call the host after it.

**The host's table may be called from any thread.** It is `Send + Sync`,
and it stays valid for as long as the plugin holds it. The application
takes its own lock for the duration of a call, so the plugin's threads
and the window cannot deadlock each other — as long as the plugin does
not wait for the window while holding something the window needs.

**A dialog is asked for, not waited on.** `show_dialog` returns at once
and the answer comes back through the plugin's own table, on the
application's thread. A handler that needs the user's answer blocks on a
channel; it does not spin the application's loop.

**A question asked on the application's thread is not waited for.** A
plugin's own menu item must not block the window's thread while it waits
for the user: the window would not answer, and the application would not
close. A plugin that asks a question from a request it is serving waits
on its own thread, and the window answers on its own thread — the two
are different threads, and neither waits for the other.

**A write goes through the application.** `entry_set_field` and
`create_entry` are carried out on the thread that asked for them, under
the model's lock, and they mark the database as changed. The window's
thread is not waited for: a plugin's thread that waits for the window's
thread cannot be stopped when the plugin is unloaded, and the unload
happens on the window's thread. The file is not written until the user
saves it.

## Conventions

- Rust, edition 2021, stable toolchain.
- `cargo fmt --check` and `cargo clippy --all-targets` are clean.
- `#![deny(unsafe_code)]` in this crate. The plugin writes no `unsafe`:
  the boundary's `unsafe` is inside `keepass-plugin-api`, and the safe
  wrapper over it is what a plugin uses.
- `thiserror` for errors, `anyhow` at the binary boundary.
- Errors name what went wrong and never carry a secret.
- Documentation comments say *why*, not what the signature already says.
- GPL-3.0-or-later. This is a derivative of pfn's GPL-3.0 plugin, and it
  is combined with keepass-rs, which is GPL-2.0-or-later.

## Commit attribution

Every commit an agent makes in this repository is co-authored by
opencode and by the model that wrote it:

```
Co-Authored-By: opencode (minimax/minimax-m3.1-flash) <noreply@opencode.ai>
```

The trailer is the last line of the message, after one blank line.

- `opencode` is the tool that made the commit.
- The parenthesised name is the model actually in use in the current
  session, provider prefix included where the provider is given
  (`minimax/minimax-m3.1-flash` rather than a bare product name).
- Never take the name from an earlier commit, from another project, or
  from memory. A trailer naming a model that did not write the commit
  is a false attribution, which is worse than no trailer at all.

Do not name a vendor or model that contributed nothing to the commit.

## Testing

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
```

The plugin's own tests cover the protocol: the JSON shapes, the AES
transform, and the handlers, against a stub host. **Nothing in the test
suite needs a database, a display, or a network** — if a test needs one,
it is testing the wrong thing.

To see the plugin in the real application, build it, copy it into a
plugin folder as a `.kpplugin` file, and start keepass-rs with
`--plugin-dir` pointing at it. `kp plugins` says whether it loaded, and
why the ones that did not load did not.

## The reference implementation

`../keepass2-plugin-keepasshttp` is **read-only**. It is the authority
on the protocol — read `KeePassHttp/Protocol.cs` for the wire format and
`KeePassHttp/Handlers.cs` for what each request does.

Do not edit it, and do not copy it verbatim: this is a port, and the
code should read like Rust written for this interface, not like C#
translated. Where the original's behaviour is deliberate, keep it and say
why in a comment; where it is an artefact of WinForms or of KeePass's
plugin host, leave it behind.
