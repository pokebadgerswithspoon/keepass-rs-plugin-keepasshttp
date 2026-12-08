# Proposal

## Why

The plugin has nothing to install and nothing to trust: there is no
release, no prerelease, and no tag, and the one workflow the repository
has runs the checks on a branch that does not exist — it names `main`,
and the repository's only branch is `dev`. A user who wants the plugin
has no file to download and no way to tell which build of it they hold.

The application beside it already answers all of this, and the two
repositories are read side by side. This change gives the plugin the
same machinery, shaped for a plugin: one shared object rather than a
command line tool and a window, and a dependency on an interface that
is released separately.

## What Changes

- **The pull request checks** become the ones the project documents —
  the formatting check, the lint check, the test suite, the
  specification validation and the specification-drift check — and each
  reports its own outcome, so that a failing check does not hide the
  checks after it. The lint check fails on a warning.
- **A labelled pull request is built for one platform.** The labels
  `build:linux`, `build:macos` and `build:win` ask for a build; they
  are read without regard to case, and the first one that asks wins.
  The build artefact is named as a development build, and it is
  mentioned in a comment on the pull request, with the previous build's
  entry struck through when it is rebuilt.
- **The branches are `main` and `release`.** `main` is the development
  branch and `release` is the branch a release is prepared on; the
  repository's `dev` branch is renamed to `main`.
- **The codebase's version is a development version**, carrying a `-dev`
  suffix, so that a build of the codebase is never mistaken for a
  release.
- **A merge into `main` publishes a prerelease**, marked as one, whose
  version is the codebase's version with the commit's hash added, so
  that it sorts before the release it precedes. It carries the plugin
  for Linux on x86-64 and the sources of the merged commit.
- **A merge into `release` publishes a release**, whose version is the
  codebase's version reduced to `MAJOR.MINOR.PATCH`. It carries the
  plugin for Linux on x86-64, for macOS on Apple silicon and for
  Windows on x86-64, and the sources. The workflow creates the tag
  `vX.Y.Z` and points it at the merge.
- **A release builds the plugin against the interface it pins.** The
  path dependency is rewritten to a git dependency pinned to a keepass-rs
  tag, and the release fails with a message that names the missing tag
  when that tag is not there.
- **A release bumps the version** in the branch it came from: the minor
  by one by default, the major by one when the pull request carries the
  `release:major` label, with the patch zeroed and the development
  suffix kept.
- **A stale prerelease is removed** by a cleanup that runs every day and
  can be run by hand: a prerelease published more than a fortnight ago
  goes, with its tag. A release is never removed.

## Capabilities

### New Capabilities

- `continuous-integration`: the checks that decide whether a pull
  request may be merged, the build artefact a labelled pull request
  asks for, and the comment that points at it.
- `releases`: the branches the repository has, the version the codebase
  declares, the prerelease and the release that are published from it,
  the tags they carry, the interface a release is built against, and the
  cleanup that takes the stale prereleases away.

### Modified Capabilities

None. No requirement of `protocol`, `access-control` or `configuration`
changes: this change alters how the plugin is built and published, not
what it answers.

## Impact

- **New** — `.github/workflows/pr.yml`, `.github/workflows/prerelease.yml`,
  `.github/workflows/prerelease-cleanup.yml` and
  `.github/workflows/release.yml`, together with the `scripts/` the
  workflows call: the version, the commits, the build, the packaging
  and the cleanup.
- **`Cargo.toml`** — the version gains the `-dev` suffix, and the
  dependency on `keepass-plugin-api` is rewritten for a release.
- **`README.md` and `AGENTS.md`** — a section on how the plugin is built
  and released, and which branch is which.
- **The repository's branches** — `dev` is renamed to `main`, and
  `release` is added.
- **keepass-rs** — a release of the plugin needs the keepass-rs tag it
  pins to exist. There is no `v0.2.0` tag yet, so the first plugin
  release waits for one.

## Out of scope

- **The protocol.** No part of it is touched: no request type, no
  member of a request or an answer, no cipher and no file in the
  database. The change is about the build and the publishing.
- **The plugin's own behaviour.** The divergences from the reference
  implementation that the review turned up — the case-sensitive host
  matching, the access control around a request's second URL, the wait
  that a kept-alive connection makes on shutdown, and the question
  flag that stays set when a dialog cannot be shown — are each a
  change of their own.
- **The interface version in the documentation.** The README and
  AGENTS.md say the interface is at version 8; it is at 10. That is a
  documentation fix, and it is not this change.
- **A package repository or a store.** The plugin is published as a
  GitHub release, and nowhere else.
- **The Debian packages and the header package** that the application
  publishes. The plugin has no header to package.
- **A Debian package for the plugin.** The application has no folder a
  package could install a plugin into, and the change that gives it one
  is in keepass-rs. A package is a change of its own, once that has
  landed; the design says what it would take.
