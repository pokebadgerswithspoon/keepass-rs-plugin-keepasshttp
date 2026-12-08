# continuous-integration Specification

## Purpose

Holds what happens to a pull request: the checks that decide whether it
may be merged, the build artefact its labels ask for — if they ask for
one — and the comment that points at that artefact.

## Requirements

### Requirement: The checks run on every pull request

The repository MUST run the project's checks on every pull request and
on every update to one, and MUST report each check's outcome
separately, so that a failing check does not hide the checks after it.

The checks MUST be the ones the project documents: the formatting
check, the lint check, the test suite, the specification validation and
the specification-drift check, and they MUST run on Linux.

A check that fails MUST fail the run, and the run MUST name the check
that failed.

#### Scenario: A pull request runs the checks

- **WHEN** a pull request is opened
- **THEN** the checks run against it

#### Scenario: An update runs the checks again

- **WHEN** commits are pushed to a pull request
- **THEN** the checks run again against the pull request

#### Scenario: The checks are the ones the project documents

- **WHEN** the checks run
- **THEN** they are the formatting check, the lint check, the test
  suite, the specification validation and the specification-drift check

#### Scenario: The checks run on Linux

- **WHEN** the checks run
- **THEN** they run on Linux

#### Scenario: Every check reports its own outcome

- **WHEN** one of the checks fails
- **THEN** the checks after it still run, and each reports its own
  outcome

#### Scenario: A failing check fails the run

- **WHEN** one of the checks fails
- **THEN** the run fails, and names the check that failed

### Requirement: A warning fails the lint check

The lint check MUST fail when the compiler or the linter reports a
diagnostic, and the run MUST fail with it.

The check MUST treat a diagnostic as a failure rather than as a note,
because a lint that fires on every build is a lint nobody reads, and a
check that passes on a warning holds the code to nothing.

#### Scenario: The lint check fails on a warning

- **WHEN** the linter reports a warning
- **THEN** the lint check fails, and the run fails with it

#### Scenario: The lint check passes on a clean tree

- **WHEN** the compiler and the linter report no diagnostic
- **THEN** the lint check passes, and the run continues to the next
  check

### Requirement: The checks build the plugin against the application beside it

The plugin depends on the interface by path, so the checks MUST check
out the application beside the plugin, and MUST build the plugin
against the interface that checkout carries.

The checks MUST build the plugin's release profile, and MUST build
exactly what the application would load.

#### Scenario: The application is beside the plugin

- **WHEN** the checks run
- **THEN** the application is checked out beside the plugin, and the
  plugin is built against it

#### Scenario: The plugin is built for the application to load

- **WHEN** the checks build the plugin
- **THEN** they build the release profile, and the result is the
  library the application loads

### Requirement: A labelled pull request is built for one platform

A pull request MUST produce one build artefact, holding the plugin for
one platform, when one of its labels asks for that platform and its
checks have passed. A pull request whose labels ask for no platform
MUST produce none.

The labels MUST be read without regard to case, and in a fixed order:
`build:linux`, then `build:macos`, then `build:win`. They ask for
Linux on x86-64, for macOS on Apple silicon and for Windows on x86-64.

The build MUST run on a runner for that platform.

#### Scenario: A label asks for a platform

- **WHEN** a pull request carries a `build:linux` label
- **THEN** its build artefact is for Linux

#### Scenario: The labels are read without regard to case

- **WHEN** a pull request carries a `build:macOS` label
- **THEN** its build artefact is for macOS on Apple silicon

#### Scenario: The first label that asks wins

- **WHEN** a pull request carries a `build:macos` and a `build:win`
  label
- **THEN** its build artefact is for Windows

#### Scenario: No label asks for a platform

- **WHEN** a pull request carries none of the `build:` labels
- **THEN** it produces no build artefact

#### Scenario: The artefact holds the plugin

- **WHEN** a pull request's build artefact is produced
- **THEN** it holds the plugin for that platform, and nothing else

#### Scenario: The build runs on the platform's runner

- **WHEN** a pull request's build artefact is produced
- **THEN** it is built by a runner for the platform it is for

#### Scenario: A failed check produces no artefact

- **WHEN** a check fails on a pull request
- **THEN** no build artefact is produced for it

#### Scenario: The build waits for the checks

- **WHEN** a pull request's checks are still running
- **THEN** the pull request is not being built

### Requirement: The run says which platform it chose

The run MUST say which platform it chose for a pull request, and MUST
name the labels that ask for a platform when it chose none, so that the
person who opened the pull request knows which platform the plugin is
for, and how to ask for one.

#### Scenario: The chosen platform is named

- **WHEN** a pull request is built for a platform
- **THEN** the run says which platform it was built for

#### Scenario: The labels are named when none was chosen

- **WHEN** a pull request asks for no platform
- **THEN** the run names the labels that would ask for one

### Requirement: A pull request's build is named as a development build

The name of a pull request's build artefact MUST carry the version the
codebase declares, with its development suffix and the build's hash, so
that the name says which build it is and not only which version of the
codebase: a pull request's build is a development build and never a
release.

#### Scenario: The artefact is named as a development build

- **WHEN** a pull request's build artefact is produced
- **THEN** its name carries the codebase's version, with its development
  suffix and the build's hash

### Requirement: The artefact is mentioned on the pull request

A pull request's build artefact MUST be mentioned in a comment on that
pull request, and the comment MUST name the artefact and link to the
artefact itself, so that the link leads to the file and not to a page
that lists what the run produced. A pull request that produced no build
artefact MUST carry no comment about its builds.

When the artefact is rebuilt, the previous build's entry MUST be struck
through and the new one added, so that the comment shows which build is
the current one.

#### Scenario: The comment links to the artefact

- **WHEN** a pull request's build artefact is produced
- **THEN** the pull request carries a comment that links to the artefact
  itself

#### Scenario: The artefact is named

- **WHEN** a pull request's build artefact is mentioned
- **THEN** the comment names it the way it is downloaded

#### Scenario: A pull request without a build carries no comment

- **WHEN** a pull request produced no build artefact
- **THEN** it carries no comment about its builds

#### Scenario: A rebuild strikes the previous entry out

- **WHEN** a pull request's build artefact is rebuilt
- **THEN** the previous build's entry in the comment is struck through,
  and the new one is added

#### Scenario: The comment is not repeated

- **WHEN** a pull request's build artefact is rebuilt
- **THEN** the pull request carries one comment about the builds
