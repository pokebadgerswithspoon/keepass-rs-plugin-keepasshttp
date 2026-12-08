# Tasks

## 1. The package's metadata

- [x] 1.1 Write `contrib/keepass-rs-plugin-keepasshttp.control`, holding the package's name, its section, its maintainer, its homepage, its description and its dependency on the application — verify by reading the file back against the metadata the application's own control file carries, and that the dependency names `keepass-rs` at version 0.3.0 or later.

## 2. The script that makes the package

- [x] 2.1 Write `scripts/package-deb`, which takes the version and the platform suffix the plugin was built for, and which makes the package from the plugin in `dist/` — verify that it writes a package into `dist/`, that the package holds the plugin in `/usr/share/keepass-rs/plugins/keepasshttp.kpplugin`, and that it holds nothing else.
- [x] 2.2 Make the script refuse a plugin that carries the path of the machine that built it, the way the application's own packaging does — verify by building the plugin with `cargo build` instead of `scripts/build`, and seeing the script fail and say that the plugin is to be built with the build script.
- [x] 2.3 Make the package's version sort before the release it precedes when the version carries a pre-release — verify that a version of `0.1.0-dev.abc123` gives a package whose version sorts before `0.1.0`.
- [x] 2.4 Make the script create the folder it installs into with the system's own permissions, and not writable by anybody else — verify that the folder in the package is owned by the system's own users and that its mode is 755.

## 3. The release

- [x] 3.1 Make the release build the package on the runner for Linux, where the plugin for Linux is built, and attach it to the release beside the plugin files — verify by reading the workflow, and that the other two runners are not asked to make a package.

## 4. The documentation

- [x] 4.1 Write the packaging into the README — how the package is made, what it holds, and where it installs the plugin — verify by reading the section back against `scripts/package-deb`.
- [x] 4.2 Write the package into the README's "Installing" section, beside the way of installing by hand, and verify that the two ways say the same thing about where the plugin ends up.
