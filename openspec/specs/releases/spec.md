# releases Specification

## Purpose

Holds how the repository publishes what has been merged: the branches it
has, the prerelease that follows a merge to the main branch, the release
that follows a merge to the release branch, the version each of them
carries, and the interface a release is built against.

## Requirements

### Requirement: A merged pull request publishes a prerelease

A pull request merged into the main branch MUST publish a prerelease,
marked as one, whose description is made from the commits since the
previous release. A commit pushed to the main branch that no pull
request produced MUST NOT publish a prerelease.

A prerelease's version MUST be the version the codebase declares, with
the build's hash added. The version MUST sort before the release it
precedes, and every merge MUST produce a prerelease of its own.

#### Scenario: A merged pull request publishes a prerelease

- **WHEN** a pull request is merged into the main branch
- **THEN** a prerelease is published, marked as one

#### Scenario: A push to the main branch publishes nothing

- **WHEN** a commit is pushed to the main branch and no pull request
  produced it
- **THEN** no prerelease is published for it

#### Scenario: A pull request closed without a merge publishes nothing

- **WHEN** a pull request into the main branch is closed without being
  merged
- **THEN** no prerelease is published for it

#### Scenario: The description is the commits since the previous release

- **WHEN** a prerelease is published
- **THEN** its description is made from the commits since the previous
  release

#### Scenario: The prerelease's version sorts before the release

- **WHEN** a prerelease is published
- **THEN** its version sorts before the release of the same version

#### Scenario: Every merge has its own prerelease

- **WHEN** two merges land on the main branch
- **THEN** they publish two prereleases, each with its own version

### Requirement: A prerelease carries the plugin and the sources

A prerelease MUST carry the plugin for Linux on x86-64, as the file the
application loads, and the sources: the tree of the commit it was
published for, in a gzipped tar archive.

The plugin MUST carry the prerelease's own version, so that it says
which prerelease it was built from.

#### Scenario: The prerelease carries the Linux plugin

- **WHEN** a prerelease is published
- **THEN** it carries the plugin, built for Linux on x86-64, as the file
  the application loads

#### Scenario: The prerelease carries the sources

- **WHEN** a prerelease is published
- **THEN** it carries the sources of the commit it was published for, in
  a gzipped tar archive

#### Scenario: The plugin carries the prerelease's version

- **WHEN** a prerelease is published
- **THEN** the plugin it carries reports the prerelease's version

### Requirement: A release's version is the codebase's, without the suffix

A release's version MUST be the version the codebase declares at the
commit the release was made from, reduced to its MAJOR.MINOR.PATCH:
the development suffix and any build metadata MUST be dropped.

The release's tag, its assets and the plugin it carries MUST carry that
version.

#### Scenario: The version comes from the codebase

- **WHEN** a release is published
- **THEN** its version is the version the codebase declares at the
  commit the release was made from

#### Scenario: The development suffix is dropped

- **WHEN** the codebase's version carries a development suffix
- **THEN** the release's version does not carry it

#### Scenario: Build metadata is dropped

- **WHEN** the codebase's version carries build metadata
- **THEN** the release's version does not carry it

#### Scenario: The tag and the assets carry the version

- **WHEN** a release is published
- **THEN** its tag and its assets carry the version, and the plugin it
  carries is built with it

### Requirement: A release is built against the interface it pins

A release MUST be built against the interface it names, and NOT against
a checkout of the application beside it: the plugin's dependency on the
interface MUST be a git dependency pinned to a keepass-rs tag.

A release whose pinned tag is not there MUST NOT be published, and the
run MUST say which tag it was looking for.

#### Scenario: The release is built against the pinned interface

- **WHEN** a release is built
- **THEN** the plugin is built against the keepass-rs tag it pins, and
  not against a checkout beside it

#### Scenario: The pinned tag is not there

- **WHEN** a release is built and the keepass-rs tag it pins does not
  exist
- **THEN** the release fails, and names the tag it was looking for

#### Scenario: The release carries the interface it was built against

- **WHEN** a release is published
- **THEN** the plugin it carries was built against the keepass-rs tag it
  names

### Requirement: A stale prerelease is removed

The repository MUST remove a prerelease that has been published for more
than fourteen days, together with the tag it points at.

A prerelease is a candidate only when GitHub marks it as a prerelease
and its tag carries the development version the prerelease workflow
publishes. A draft MUST NOT be removed: it has never been published, and
so it is not stale.

#### Scenario: A prerelease older than a fortnight is removed

- **WHEN** the cleanup runs and a prerelease was published more than
  fourteen days ago
- **THEN** the prerelease is removed, and the tag it points at is
  removed with it

#### Scenario: A prerelease inside the fortnight is kept

- **WHEN** the cleanup runs and a prerelease was published less than
  fourteen days ago
- **THEN** the prerelease is kept, with its tag

#### Scenario: A draft is kept

- **WHEN** the cleanup runs and a release is a draft
- **THEN** it is not removed

### Requirement: A stable release is never removed

The cleanup MUST NOT remove a release that is not marked as a
prerelease, whatever its age. A release carries the plugin, and it is
what a user downloads.

#### Scenario: A release of any age is kept

- **WHEN** the cleanup runs and a release was published more than
  fourteen days ago
- **THEN** it is kept, with its tag

### Requirement: The removal keeps nothing back

The cleanup MUST judge a prerelease on its age alone. It MUST NOT hold
any prerelease back, the newest one included: a prerelease older than a
fortnight is stale, and the repository is left with whatever has been
published in the last fortnight.

#### Scenario: The newest prerelease goes when it is old enough

- **WHEN** the cleanup runs and the newest prerelease was published more
  than fourteen days ago
- **THEN** it is removed, and the repository is left with no prerelease at
  all

#### Scenario: Every stale prerelease goes

- **WHEN** the cleanup runs and every prerelease is older than a
  fortnight
- **THEN** every one of them is removed

### Requirement: The cleanup runs every day

The repository MUST remove the stale prereleases on a daily schedule.
The cleanup MUST be runnable by hand as well, so that it can be run on
demand.

#### Scenario: The cleanup runs daily

- **WHEN** a day passes
- **THEN** the cleanup runs, and the prereleases older than a fortnight
  are gone

#### Scenario: The cleanup can be run by hand

- **WHEN** the cleanup is started by hand
- **THEN** it runs as the schedule runs it, and removes the same
  prereleases

### Requirement: The codebase's version is a development version, and may carry a patch

The version the codebase declares MUST carry a development suffix, so
that a build of the codebase is never mistaken for a release.

The commit a release is made from is the one exception. It carries the
released version, and it is the commit the release is built from and
the commit the release's tag points at.

The patch of that version MAY be non-zero. A version that carries one
is on a patch line, and the releases on it are the fixes of the
version before it.

#### Scenario: The codebase's version carries a development suffix

- **WHEN** the version is read from the codebase
- **THEN** it carries a development suffix

#### Scenario: The release commit carries the released version

- **WHEN** the version is read from the commit a release was made from
- **THEN** it does not carry a development suffix, and it is the
  version the release carries

#### Scenario: A version may carry a patch

- **WHEN** the version is read from the codebase
- **THEN** its patch is not required to be zero, and a version that
  carries one is on a patch line of fixes

### Requirement: A release is published by a job started by hand

A job that is started by hand MUST publish a release of the commit the
main branch holds, whose description is made from the commits between
the previous release and that commit.

The release MUST carry the plugin for Linux on x86-64, for macOS on
Apple silicon and for Windows on x86-64, each as the file the
application loads, and the sources.

#### Scenario: A job started by hand publishes a release

- **WHEN** the release job is started by hand
- **THEN** a release is published, of the commit the main branch holds

#### Scenario: Nothing publishes a release on its own

- **WHEN** the main branch receives a commit
- **THEN** no release is published for it

#### Scenario: The description is the commits between releases

- **WHEN** a release is published
- **THEN** its description is made from the commits between the
  previous release and the commit the release was made from

#### Scenario: The release carries the three platforms

- **WHEN** a release is published
- **THEN** it carries the plugin for Linux on x86-64, for macOS on
  Apple silicon and for Windows on x86-64

#### Scenario: The release carries the sources

- **WHEN** a release is published
- **THEN** it carries the sources of the commit it was published for,
  in a gzipped tar archive

### Requirement: A release bumps the version on the main branch

A release MUST leave the main branch on the next development version
and MUST push it.

By default the bump MUST raise the MINOR and set the PATCH to zero.
If the version carries a patch, it MUST raise the PATCH and leave the
MINOR and MAJOR alone.

A patch bump MUST raise the PATCH and leave the MINOR and MAJOR
alone. A minor bump MUST raise the MINOR and set the PATCH to zero.
A major bump MUST raise the MAJOR and set the MINOR and PATCH to
zero.

The bump MUST keep the development suffix.

#### Scenario: The version is bumped by a minor by default

- **WHEN** a release is published and the codebase's version carries no
  patch
- **THEN** the version on the main branch is raised by one minor, and
  its patch is zero

#### Scenario: A version that carries a patch stays on its patch line

- **WHEN** a release is published and the codebase's version carries a
  patch
- **THEN** the version on the main branch is raised by one patch, and
  its minor is unchanged

#### Scenario: A patch bump raises the patch

- **WHEN** a release is published and the bump is asked for as a patch
- **THEN** the version on the main branch is raised by one patch, and
  its minor is unchanged

#### Scenario: A minor bump raises the minor

- **WHEN** a release is published and the bump is asked for as a minor
- **THEN** the version on the main branch is raised by one minor, and
  its patch is zero

#### Scenario: A major bump raises the major

- **WHEN** a release is published and the bump is asked for as a major
- **THEN** the version on the main branch is raised by one major, and
  its minor and patch are zero

#### Scenario: The development suffix is kept

- **WHEN** a release bumps the version on the main branch
- **THEN** the version still carries a development suffix

#### Scenario: The bump lands on the main branch

- **WHEN** a release is published
- **THEN** the bump is committed to the main branch, and pushed

### Requirement: The release's tag is on the release commit

The release's tag MUST point at the commit the release was made from:
the commit that carries the released version.

The tag MUST be made before the release is published, and the release
MUST be published for a tag that is already there. A release MUST NOT
make a tag of its own, and MUST NOT publish against a tag that points
at a commit other than the one the release was made from.

#### Scenario: The tag is on the release commit

- **WHEN** a release is published
- **THEN** its tag points at the commit that carries the released
  version

#### Scenario: The release does not make its own tag

- **WHEN** a release is published
- **THEN** it uses the tag that was made on the release commit, and it
  publishes nothing when that tag is not there

### Requirement: The main branch and the release's tag are pushed together

The main branch and the release's tag MUST be pushed in one
transaction, so that either both are updated or neither is.

A release MUST NOT leave a tag behind that the main branch does not
carry, and MUST NOT leave the main branch on a version the release was
not made from.

#### Scenario: The branch and the tag are pushed together

- **WHEN** a release's commits and its tag are pushed
- **THEN** the main branch carries the commits and the tag is there

#### Scenario: A push that fails leaves nothing behind

- **WHEN** the push of the main branch and the tag fails
- **THEN** the main branch does not carry the commits and the tag is
  not there
