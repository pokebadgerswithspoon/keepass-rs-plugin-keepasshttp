# Spec Delta

## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: The codebase's version is a development version

**Reason**: the patch of the codebase's version is no longer required
to be zero. A version that carries a patch is on a patch line, and the
releases on it are the fixes of the version before it — so the version
the bump writes depends on the patch it finds.

**Migration**: nothing has to migrate. A version that carries no patch
is on the minor line, and the rule for it is the rule it was.

### Requirement: The repository has a main branch and a release branch

**Reason**: the release branch held nothing of its own. It was a copy
of the main branch, eight commits behind it, and a release that is
made by merging into a copy of the branch it comes from is a release
that has to be merged back by hand afterwards.

**Migration**: the release is made from the main branch, and the
release branch is deleted. Nothing else moves: the prerelease is still
published for a merge into the main branch.

### Requirement: A merge to the release branch publishes a release

**Reason**: the trigger was a merge into a branch that duplicated the
main branch, and the size of the release was decided by a label on
the pull request rather than by the person who made the release.

**Migration**: the release is made by a job that is started by hand,
from the main branch. The version, the assets and the tag are as they
were.

### Requirement: A release bumps the version in its source branch

**Reason**: the branch the bump landed on was the branch the release's
pull request came from, so which branch the version landed on depended
on which way the pull request had been opened.

**Migration**: the bump lands on the main branch, and the size of the
release is chosen when the release job is started.

## ADDED Requirements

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
