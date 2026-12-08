# Design

## Context

The plugin is a single crate: a `cdylib` the application loads, with no
window, no daemon and nothing to install. Its only dependency outside
the crates.io registry is `keepass-plugin-api`, which is not published
there and is depended on by path while the plugin is developed.

What exists today is one workflow, `.github/workflows/pr.yml`. It runs
the formatting check, the lint check, the test suite, the specification
validation and the release build, and it checks the application out
beside the plugin so that the path dependency resolves. Two things
about it are wrong. It triggers on `push` to a branch named `main`, and
the repository has no such branch — it has `dev` — so that trigger is
dead. And it has no notion of a version: the crate says `0.1.0`, there
is no tag, and there is no release.

The application beside it has all of this. keepass-rs runs four
workflows — `pr.yml`, `prerelease.yml`, `prerelease-cleanup.yml` and
`release.yml` — over a `scripts/` directory of eleven helpers, and it
has a `releases` specification and a `continuous-integration`
specification of its own.

**The protocol reference has nothing to mirror.** pfn's C# plugin is
built by a `build.bat` that produces a `KeePassHttp.plgx`, with a
second build under `mono/` for the Mono runtime; it has no CI, no
version scheme and no releases. The machinery of this change is
therefore modelled on keepass-rs, not on the protocol reference, and the
protocol itself is untouched by it.

## Goals / Non-Goals

**Goals:**

- A pull request that says it is green is green: the checks are the
  ones the project documents, each reports its own outcome, and a
  warning fails the lint check.
- A person who wants the plugin can download a file for their platform,
  from a release, and can tell which build they hold.
- Every published artefact says what it is: its version, its platform,
  and the interface it was built against.
- The version in `Cargo.toml` is the only place a version is written.
  The tag, the assets and the plugin itself all follow from it.

**Non-Goals:**

- Changing the plugin's behaviour. No requirement of `protocol`,
  `access-control` or `configuration` changes.
- Publishing to a package repository, a store or a plugin directory.
  The release is a GitHub release and nothing else.
- Reproducing keepass-rs's Debian packages, its plugin-API header
  package, or its GTK4 dependency. The plugin has no header and no
  window.
- A Debian package for the plugin. It cannot be built yet: the
  application has no folder that a package could install a plugin into,
  and the change that gives it one is in keepass-rs. See the migration
  plan.
- Back-filling a `v0.1.0` release for the plugin. Nothing has been
  released; the first release is the first one.

## Decisions

### The model is keepass-rs's machinery, minus what a plugin does not have

keepass-rs's four workflows and its `scripts/` are the shape. The
plugin takes the version scheme, the prerelease, the release, the tag,
the bump, the cleanup, the path remapping and the label-driven pull
request build.

It drops three things, because the plugin has no counterpart to them.
There are no GTK4 development packages to install on the runner: the
plugin is a library with no window. There is no Debian package *in this
change*: the application has no folder that a package could install a
plugin into, and the change that gives it one is in keepass-rs — see
the migration plan. There is no header package: the plugin API's header
belongs to the application, which publishes it.

**Alternative considered** — a tag-triggered release, where a pushed
`vX.Y.Z` publishes. It is simpler, and it is what most repositories do.
It was rejected in favour of the merge-triggered release, so that the
plugin and the application are cut from the same shape and a reader who
knows one knows the other. The cost is the version-bump job, which
pushes back to the source branch; the benefit is that the version in
`Cargo.toml` and the tag can never disagree, because the workflow
creates the tag from the version.

### Two capabilities, because the two have different triggers

`continuous-integration` holds what happens to a pull request: the
checks, the label-driven build, the comment. `releases` holds the
publishing: the branches, the version, the prerelease, the release, the
tag, the interface pin, the cleanup.

They are separate because they fire on different events and have
different lifetimes. The pull request work can land — and be useful —
long before there is a release to publish. Merging them would also
force the pull request's requirements to be re-read every time the
release machinery moves.

### The branches are `main` and `release`, and `dev` is renamed

`main` is the branch the work is merged into; `release` is the branch a
release is prepared on. The repository's `dev` branch is renamed to
`main`.

The rename is not cosmetic. The existing workflow already names `main`,
so the repository already believes it has one; the branch it actually
has is `dev`. Renaming makes the workflow honest. The alternative — a
`release` branch beside a `dev` branch — was rejected because it would
leave the two repositories using different names for the same role,
and this repository is read side by side with the application.

The rename touches nothing in the history: `git branch -m dev main`,
`git push origin main`, `git push origin :dev`.

### The version lives in `[package] version`, and carries a development suffix

The crate is not a workspace, so the version is read from `[package]
version` rather than from keepass-rs's `[workspace.package]`. The same
script does the reading, with a different section name.

The version carries a `-dev` suffix while it is unreleased. The plugin
has never been released, so the codebase carries `0.1.0-dev` and the
first release is `0.1.0`. The patch of a development version is zero.

The version is not only bookkeeping. The protocol's `Version` member is
`env!("CARGO_PKG_VERSION")`, so a released plugin reports `0.1.0` in
its answers and a development build reports `0.1.0-dev`. That is worth
knowing when a user reports what they are running.

### A release is built against a pinned keepass-rs tag, and the pin is in the repository

The path dependency says "the interface in the checkout beside me". That
is right while the plugin is developed and wrong for a release: a
released plugin must say "the interface in *this* tag", or the build
that produced it cannot be reproduced.

So the release build rewrites the dependency to
`{ git = "https://github.com/pokebadgerswithspoon/keepass-rs", tag = "vX.Y.Z" }`,
regenerates the lock file — the `--locked` flag cannot be used, because
the lock file names a different source — and builds against that.

The tag is pinned in the manifest, beside the version it belongs with:

```toml
[package.metadata.keepasshttp]
interface-tag = "v0.2.0"
```

One line, in the file that already says what the plugin is. Changing it
is a reviewed change to a file, not an edit to a workflow.

Before the build the workflow checks that the tag exists, and fails
with a message naming it if it does not. There is no `v0.2.0` tag in
keepass-rs yet, so the first plugin release waits for the application
to publish one. That is a real coupling, and it is stated rather than
hidden: the plugin's release cannot be newer than the interface it
pins.

**Alternative considered** — a repository variable, so that the tag
could be changed without a commit. Rejected: a variable would let a
release claim an interface nobody reviewed against it, and the pin is
exactly the thing that should be reviewed.

### The plugin's asset is the file the application loads

keepass-rs's discovery takes any file whose extension is exactly
`kpplugin` and opens it with the platform's loader, so the name of the
file is ours to choose. The release asset is therefore the shared
object itself: `keepasshttp-<version>-<suffix>.kpplugin`, where the
suffix is `linux-x86_64`, `macos-arm64` or `windows-x86_64`.

keepass-rs wraps its binaries in a gzipped tar archive and forbids a
loose binary. The plugin does the opposite, and the reason is that
keepass-rs's rule exists for its own shape: it ships two binaries, a
README and, on Windows, the shared libraries the binaries were built
against, and those belong together in one archive. The plugin ships
exactly one file, with a fixed extension the application finds by
itself. Wrapping it in an archive would add a step between "download"
and "install" for no gain. The sources are still a gzipped tar
archive, because a tree of files is a tree of files.

### The Debian package of the plugin is the next change, not this one

The application has no folder that a package could install a plugin
into. Its default plugin folder is `./plugins`, relative to the
working directory, and the other two ways of naming one are the command
line and the configuration file. A package installed system-wide would
therefore put the plugin where the application does not look for it.

keepass-rs is changing that. Its
`the-application-looks-for-plugins-in-a-system-folder` change gives the
application a system plugin folder — `/usr/share/keepass-rs/plugins` on
Linux — which it searches in addition to the chosen one, and a plugin
that is in both folders is loaded once, from the chosen one.

Once that has shipped, a Debian package for the plugin is a change
here: a `package-deb` script that puts the `.kpplugin` into that
folder, and a release that carries it.

Until then a package would be worse than no package. The person would
install it, believe the plugin was there, and find that the
application does not look in the folder the package put it in.

### The build remaps the paths of the machine that built it

rustc writes the path of every source file into the binary, for the
messages of a panic, and the path of the registry the crates came from
is in there too. A plugin is loaded into the user's own keepass-rs
process: a panic message naming `/home/runner/work/...` is noise in the
user's bug report, and it tells the reader more about the build
machine than the user needs to know.

The build therefore carries `--remap-path-prefix` for the cargo home
and for the workspace, exactly as keepass-rs's build does. In a release
build the interface comes from the git checkout in the cargo home, so
the cargo-home remap covers it; in a pull request build it comes from
the checkout beside the plugin, so the workspace remap covers that.

### The Windows plugin is built with the toolchain the application is

keepass-rs builds Windows through MSYS2's UCRT64 environment, because
GTK4 is built with MinGW and the Rust toolchain has to agree with it.
The plugin has no GTK, but it is loaded into a MinGW-built host, and
two Rust runtimes in one process is a hazard worth not taking.

The boundary itself turns out to be benign, and it is worth saying why.
The host never frees memory the plugin allocated: the plugin keeps its
own strings alive in its own state and the host reads them, and there
is no `from_raw` on the host side. Nothing crosses the boundary that
one side allocated and the other released. The toolchains are still
made to match, because it costs one `choco install` and removes the
question.

The plugin's Windows build needs the UCRT64 Rust toolchain and a C
compiler. It does not need GTK4.

### The prerelease carries Linux only

A prerelease is a snapshot of one commit, superseded by the next within
hours, and the cleanup takes it away after a fortnight. Building three
platforms for every merge would triple the work for artefacts nobody
keeps. keepass-rs publishes its prereleases for Linux alone, and the
plugin does the same; the release carries all three.

### The specification-drift check is taken as it is

keepass-rs's `scripts/check-spec-sync` reads `openspec/changes/archive`
and `openspec/specs` relative to its own directory, so it is portable
without a line being changed. Run against this repository it passes:
42 requirements checked, the one rename in the history handled, and
`PASS: main specs match their archived deltas`.

So the script is copied rather than rewritten, and no drift-repair task
is needed. The plugin's archive commits already follow the pattern the
script expects.

### The scripts are the plugin's own, and each does one thing

`scripts/` holds the machinery, named for what it does:

| script | what it does |
| ------ | ------------ |
| `release-version` | reads and writes the version in `Cargo.toml` |
| `interface` | reads the pinned interface tag, and rewrites the dependency to it |
| `release-commits` | the commits between the previous release and here |
| `build` | builds the plugin, with the remapping flags |
| `build-flags` | the flags that remap the paths of the building machine |
| `package-plugin` | names and copies the built plugin |
| `package-sources` | the archive of the sources |
| `pr-build-comment` | keeps the pull request's build comment up to date |
| `prerelease-cleanup` | removes the stale prereleases |
| `check-spec-sync` | the specification-drift check, copied |

A script that does one thing is a script that can be run on its own,
which is what makes the workflows thin. The Windows build needs its own
step, because the build runs inside MSYS2 and the path conversion
between MSYS paths and the paths rustc sees has to happen there.

## Risks / Trade-offs

- **The plugin's release waits for keepass-rs.** The pin names a tag
  that does not exist yet, and the first plugin release is blocked on
  the application's own release. → The workflow checks the tag before it
  builds and fails with a message naming it, so the blockage is
  visible rather than mysterious. The pin is one line, and setting it
  is one commit.

- **The Windows runner is slow to set up.** MSYS2 and the UCRT64
  toolchain are installed on the runner, and `pacman` is not quick. →
  The platform build only runs when a label asks for it, and it needs
  the checks to have passed first, so the cost is only paid when
  someone wants a Windows build.

- **The version bump pushes to the source branch.** The release
  workflow needs write access to the repository's contents, and it
  pushes a commit to the branch the merge came from. → The bump is a
  separate commit that touches only `Cargo.toml`, it runs only in the
  release workflow, and the pull request workflow is given read-only
  access to the contents so that a fork's pull request can never reach
  it. The commit is made with the bot's own identity and says what it
  did.

- **Renaming `dev` to `main` breaks local clones and open pull
  requests.** → The rename is done first, before the workflows change,
  and it rewrites no history. A contributor re-points their remote with
  `git branch -u origin/main main`.

- **The path dependency makes the checks need a checkout of the
  application beside the plugin.** → This is already how the repository
  works, it is already how the checks run today, and it is what the
  plugin's AGENTS.md says. Nothing changes.

- **The prerelease and the release both build, and the release builds
  three platforms.** → The prerelease builds one, and the release
  builds three in parallel. The prerelease is a snapshot of one commit
  and the cleanup removes it after a fortnight.

- **Two repositories have to move together for a release.** The pin
  names a keepass-rs tag, and the application's own release has to
  publish it. → The coupling is explicit and one line wide.

## Secret-handling impact

None of the plugin's secrets move. The AES key a client shares with
the plugin lives in the open database and never in the binary, so a
published plugin carries no key and no credential; the build has no
secret to leak and takes none.

Two things are worth naming anyway.

The workflows hold privileges, and they are not equal. The pull
request workflow is given read-only access to the contents and write
access only to the pull requests, so that a pull request from a fork
cannot reach the repository's history. The release workflow is the one
that may write — it creates the release, its tag, and the version bump
— and it runs only on a merge in the repository itself. The prerelease
and the cleanup also write, and for the same reason they are separate
workflows with their own permissions.

The build embeds the paths of the machine that built it, which is not a
secret but is the runner's layout and the user's filesystem layout once
the plugin is loaded into their own session. The remapping flags take
the paths out, which is the same reason keepass-rs has them.

## Migration Plan

The change lands in this order, so that the repository is never in a
state where a workflow refers to a branch that does not exist.

1. **Rename the branch.** `git branch -m dev main`, `git push origin
   main`, `git push origin :dev`. The history is unchanged.
2. **Add the `release` branch**, from `main`.
3. **Change the version** to `0.1.0-dev`, and add the pinned interface
   tag to the manifest.
4. **Add the scripts**, and the copy of the specification-drift check.
5. **Replace the workflows**: the pull request workflow, and the three
   new ones.
6. **Write the documentation**: a section in the README on how the
   plugin is built and released, and the same in AGENTS.md, including
   the branch model.

The Debian package of the plugin is not part of this change. It waits
for keepass-rs's `the-application-looks-for-plugins-in-a-system-folder`
change to have shipped, because until the application has a system
plugin folder a package would install the plugin where the application
does not look for it.

**Rollback.** The workflows, the scripts and the documentation are
files: reverting them restores the previous behaviour, and the pull
request workflow as it was needs no scripts at all. The branch rename
is the only thing that is not a file, and it is undone by
`git push origin :main && git push origin dev:dev`. A release that has
been published is not rolled back — a release is what a user downloads,
and the next release corrects it.

## Open Questions

- **Which keepass-rs tag the first release pins.** The pin is `v0.2.0`,
  which does not exist yet. If the application's release is numbered
  differently, or if the plugin should pin an earlier tag that is
  already published, the one line in the manifest changes. It does not
  change the approach, the specifications or the tasks, so it is
  settled when the first release is prepared rather than now.
- **Whether the prerelease should carry the other two platforms.**
  keepass-rs carries Linux alone, and the plugin follows. If the
  prereleases turn out to be wanted on all three, the change is one
  line in the prerelease workflow and one requirement.
