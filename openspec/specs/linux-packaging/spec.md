# linux-packaging Specification

## Purpose

Holds how the plugin is packaged for Debian: the package that carries
it, where that package installs it, what it depends on, and who may
write in the folder it creates.

## Requirements

### Requirement: The project builds a Debian package

The project MUST build a Debian package of the plugin, and the package
MUST carry the version of the build it is made from.

The package MUST be for the architecture it was built for. A version
that carries a pre-release MUST sort before the release it precedes,
so that the package of a pre-release does not look newer than the
release.

#### Scenario: The package carries the build's version

- **WHEN** a Debian package is built
- **THEN** it carries the version of the build it is made from, and
  the packaging revision behind it

#### Scenario: The package is for the architecture

- **WHEN** a Debian package is built
- **THEN** it is for the architecture it was built for

#### Scenario: A package that is not a release sorts first

- **WHEN** the version carries a pre-release
- **THEN** the package's version sorts before the release of the same
  version

### Requirement: The package holds the plugin where the application looks

The package MUST hold the plugin file, and nothing else, and MUST
install it into the folder the application looks in for the plugins
the system's own packages install: `/usr/share/keepass-rs/plugins`.

The plugin file in the package MUST be named `keepasshttp.kpplugin`.
The name in the package MUST NOT carry the version: the version is in
the package's own name.

#### Scenario: The plugin is in the folder

- **WHEN** a Debian package is built
- **THEN** it holds the plugin file in
  `/usr/share/keepass-rs/plugins/keepasshttp.kpplugin`, and nothing
  else

#### Scenario: The name carries no version

- **WHEN** a Debian package is built
- **THEN** the plugin file in it is named `keepasshttp.kpplugin`, and
  the version is in the package's name and not in the file's

### Requirement: The package needs the application

The package MUST depend on the application, and on a version of it
that looks in the folder the package installs the plugin into.

The application looks in that folder from version 0.3.0, and a
package that depends on nothing would install on a machine whose
application never looks there, and the plugin would sit in the folder
doing nothing.

#### Scenario: The package depends on the application

- **WHEN** a Debian package is built
- **THEN** it depends on `keepass-rs` at version 0.3.0 or later

#### Scenario: The dependency names the version that looks in the folder

- **WHEN** the version of the application that looks in
  `/usr/share/keepass-rs/plugins` changes
- **THEN** the package's dependency names it

### Requirement: The folder the package creates is the system's

The package MUST install the plugin into a folder that only the
system's own users may write in. A person who could write a file into
that folder could plant a plugin that reads another person's
credentials, and the application loads what is in it for every person
using the machine.

#### Scenario: The folder is not writable by others

- **WHEN** a Debian package is built
- **THEN** the folder it installs the plugin into is created with the
  system's own permissions, and is not writable by anybody else

### Requirement: The release carries the package

The release MUST carry the Debian package beside the plugin files
themselves, and the package MUST be built on the runner the plugin for
Linux is built on.

#### Scenario: The release carries the package

- **WHEN** a release is published
- **THEN** it carries the Debian package as well as the plugin files

#### Scenario: The package is built where the Linux plugin is built

- **WHEN** a release is published
- **THEN** the Debian package is built on the runner for Linux, and
  not on the runners for the other platforms

### Requirement: The package is not made of a binary that carries the builder's path

The package MUST NOT hold a plugin that carries the path of the
machine that built it. The path says where the maintainer builds, and
a package that carries it tells every user of it where to write to.

The plugin is built with the flags that remap the paths of the machine
that built it, and the packaging MUST refuse to make a package of one
that carries them.

#### Scenario: A plugin that carries the builder's path is not packaged

- **WHEN** the plugin carries the path of the machine that built it
- **THEN** the packaging fails, and says that the plugin is to be
  built with the build script

#### Scenario: A plugin that carries no path of the builder is packaged

- **WHEN** the plugin carries no path of the machine that built it
- **THEN** the package is made of it
