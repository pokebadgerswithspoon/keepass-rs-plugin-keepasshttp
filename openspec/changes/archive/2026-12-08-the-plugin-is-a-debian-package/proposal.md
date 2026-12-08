# Proposal

## Why

A plugin is a file the user copies into a folder by hand and points
the application at. The application now has a folder of its own for
the system's own packages — `/usr/share/keepass-rs/plugins` — and
nothing puts a plugin in it.

That makes the plugin a package of its own, the way the application is
a package of its own: the user installs it, the package manager
upgrades it, and the package manager takes it away again. A plugin
that is copied by hand is a plugin that is never upgraded and never
removed, and one that is left behind in the user's own folder keeps
running after the user has forgotten about it.

The application's own backlog says what this would take, in as many
words: *"a Debian package in the plugin's own repository, holding the
`.kpplugin` file and installing it into `/usr/share/keepass-rs/plugins`,
with the application's own version as a dependency."* The folder it
names exists now, so the package can be made.

## What Changes

- **The plugin is a Debian package.** It holds the plugin file, and
  nothing else, and it installs it into the folder the application
  looks in for the system's own plugins.
- **The package depends on the application.** A plugin in that folder
  is found by an application that looks there, and that application is
  0.3.0 and later. A package that depends on nothing else would
  install on a machine whose application never looks in the folder, and
  the plugin would sit there doing nothing.
- **The folder is the system's.** The package creates it, and the
  folder it creates is not writable by anybody but the system's own
  users: a person who could write a file into it could plant a plugin
  that reads another person's credentials.
- **The release carries the package.** The Debian package is built on
  the Linux runner, where the plugin for Linux is built, and it is
  attached to the release beside the plugin files themselves.
- **The package is not made of a binary that carries the builder's
  path.** The plugin is built with the flags that remap the paths of
  the machine that built it, and the packaging refuses to make a
  package of one that carries them.

**Out of scope:**

- **The protocol.** The change touches no part of it: no request, no
  response, no field, no setting, and no behaviour of the plugin
  itself. The plugin serves the protocol exactly as it does today, and
  the package holds the file that serves it.
- **The application's own package.** It is unchanged, and the plugin's
  package depends on it rather than replacing it.
- **A package for another system.** The package is Debian's, and it is
  built where the application is built. There is no package for
  another system, and none is planned.
- **The release machinery.** The plugin's release is made the way it
  is made today, on the branch it is made on. This change adds a
  package to that release; it does not change how the release is
  prepared.
- **The plugin's own version.** The package carries the plugin's
  version, and the version does not move because of it.

## Capabilities

### New Capabilities

- `linux-packaging`: the Debian package of the plugin — what it holds,
  where it installs it, what it depends on, and who may write in the
  folder it creates.

### Modified Capabilities

None.

## Impact

- **`scripts/package-deb`** — a new script that makes the package from
  the plugin that was built.
- **`contrib/keepass-rs-plugin-keepasshttp.control`** — a new file
  holding the package's metadata, in the repository so that it is
  reviewable.
- **`.github/workflows/release.yml`** — the Linux runner packages the
  plugin as well, and the release attaches the package beside the
  plugin files.
- **`README.md`** — the installation gains the package, and a section
  says how the package is made.
- **The plugin itself** — unchanged. It is the same file, built the
  same way, and it serves the same protocol.
