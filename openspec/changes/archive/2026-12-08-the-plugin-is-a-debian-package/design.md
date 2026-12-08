# Design

## Context

The plugin is a `cdylib` the application loads. It is built by
`scripts/build`, named by `scripts/package-plugin`, and the release
carries the named file for each of the three platforms.

The application now looks in a folder of its own for the plugins the
system's own packages install:
`/usr/share/keepass-rs/plugins`. The application is the one that
looks there; nothing puts anything in it. The application's own
packaging is the model: `scripts/package-deb` makes two packages out
of `contrib/*.control`, and the metadata is in the repository so that
it is reviewable.

The reference implementation — pfn's C# KeePassHttp plugin — has no
packaging at all. It is a Windows program that is dropped into
KeePass's own plugin folder by hand, and it has no notion of a system
folder, of a package manager, or of a distribution. Nothing in the
reference is a guide to this, and nothing in it is contradicted by it.

## Goals / Non-Goals

**Goals:**

- A Debian package that holds the plugin and installs it where the
  application looks for the plugins the system's own packages install.
- A package that says what it needs: the application, and a version
  of it that looks in that folder.
- A folder the system's own users own, and nobody else.
- A package in the release, beside the plugin files.

**Non-Goals:**

- The protocol, the plugin's behaviour, and the plugin's settings.
  The package holds the file; it does not change what the file does.
- The application's own package. The plugin's package depends on it.
- A package for another system, and a package that carries the plugin
  for another platform. The Debian package is Debian's and Linux's.
- The release machinery. The release is made the way it is made
  today; the package is added to it.

## Decisions

### The package holds one file

The package holds the plugin file and nothing else: no sources, no
documentation, no configuration. The application loads a plugin file
and nothing more, and a package that carried the sources would carry
them twice — once in the package and once in the release's own source
archive.

**Alternative considered** — the package holds the plugin and the
README, as the application's package holds its README. The
application's README is the user's guide to the whole program; the
plugin's README is the guide to a plugin that is one file in a folder.
The plugin's guide belongs in its own repository, where it is.

### The file in the package is named `keepasshttp.kpplugin`

The release's artefact is named for its version and its platform:
`keepasshttp-0.1.0-linux-x86_64.kpplugin`. A file in a package does
not carry a version: the version is in the package's own name, and a
file that carried it would be a second copy of the version. The
extension is exactly `kpplugin`, which is what the application looks
for, and the name before it says which plugin it is.

### The package depends on the application

The plugin is found by an application that looks in the folder the
package installs it into, and that application is 0.3.0 and later. A
package with no dependency would install on a machine whose
application never looks there, and the plugin would sit in the folder
doing nothing — which is worse than not being installed, because the
user would think it was installed and would not look for it.

The dependency is on the application's *version*, not on the interface
the plugin is built against. The plugin is built against the interface
at the tag `interface-tag` names, and that tag is 0.2.0 — an
application that has no folder of its own for plugins. The interface is
frozen, so a plugin built against it works in every later
application, and the folder it is installed into is the later
application's business.

**Alternative considered** — depend on the version the plugin was
built against. That would refuse to install the plugin on an
application that works with it perfectly well, and would need the
dependency raised at every release.

**Alternative considered** — no dependency at all. Considered above.

### The folder is created by the package, and it is the system's

The folder is not in the application's package: the application's
package holds the application's own files, and a plugin's package
holds its plugin. The folder is created by the package that installs
into it, the way a package creates the directories it holds.

Its permissions are the system's: root owns it, and it is not
writable by anybody else. A plugin in it runs in the application's
process and can read the configuration file, which holds the stored
credentials — so a person who could write a file into that folder
could plant a plugin that reads another person's credentials. The
application does not check the folder's permissions, and neither does
the package: the package creates the folder the way packages create
folders, and the system's own packaging is what makes it safe.

### The package is made on the runner the Linux plugin is built on

The Debian package holds a Linux plugin, so it is made where the Linux
plugin is built. The runners for macOS and Windows have no `dpkg-deb`,
and the package would be made on one of them by accident if the step
were not told which platform it is for.

**Alternative considered** — make the package in the publish job, from
the artefacts the three runners uploaded. The publish job runs on
Linux, so it could do it — but it would hold three plugins and have to
pick the Linux one, and the check that the plugin carries no path of
its builder would then run against a file it did not build.

### The package refuses a plugin that carries the builder's path

`scripts/build` remaps the paths of the machine that built the plugin,
so that the built file holds neither the workspace's path nor the
cargo home's. The packaging checks the same two paths and refuses to
make a package of a plugin that carries one — the application's
packaging does the same, and a package that carries the path of the
machine that built it tells every user of it where to write to.

**Alternative considered** — trusting the build script to have done
it. The check is two lines, and it is the check that catches a build
that was made with `cargo build` instead of `scripts/build`.

## Risks / Trade-offs

- **The package cannot be installed until the application 0.3.0 is
  released.** → It is the honest dependency: the plugin is found by an
  application that looks in the folder. The package is built and
  published with the plugin's release, and a machine that has an older
  application is told why it cannot have it.

- **A folder that only root may write is a folder that the user
  cannot put a plugin of their own in.** → That is the point of the
  folder: it is the system's, and the user's own folder is
  `~/.local/share/keepass-rs/plugins`, which is theirs.

- **The package is made of a file the build made, and the build is
  the one that knows the file is clean.** → The packaging checks the
  two paths itself, and refuses rather than warns.

- **The plugin file in the package is the same file the release
  carries.** → It is built once, on the Linux runner, and the package
  holds it under the name it has in the package. The release's own
  artefact keeps its version and its platform in its name, because it
  is a file a user downloads by hand.

## Secret-handling and zeroize impact

Nothing about a secret changes. The package holds the plugin file and
no configuration, no setting, and no database: the plugin reads its
settings through the host, as it does today, and it holds no secret of
its own that the packaging could touch.

The plugin file is a binary, and the packaging copies it as it is. The
build already remaps the paths of the machine that built it, so the
file holds no path of the build, and the packaging checks that it
does not.

One thing the package changes is who can put a plugin in front of
another person: the folder is the system's, and only the system
writes in it. That is the trust the application's own design named
when it made the folder, and this change is the other side of it.

## Migration Plan

Nothing has to migrate. A plugin that was copied into the user's own
folder by hand keeps working, and the package installs a second copy
in the system's folder. The application's rule is that the folder the
person named is searched first, so the user's own copy is the one that
is used, and the packaged one is reported as a copy that was not
needed — the same report the application gives for two copies of the
same plugin in one folder.

A user who wants the packaged one to be the one that is used removes
their own copy, and the packaged one is found.

## Open Questions

- **Whether the package should be built for other architectures.**
  The plugin is built for x86-64 on Linux, and the package is built
  for the architecture it was built for. A package for another
  architecture is a build of the plugin for that architecture, and
  nothing else.
