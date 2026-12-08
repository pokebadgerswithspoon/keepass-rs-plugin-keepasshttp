# Tasks

## 1. The branches

- [x] 1.1 Rename the development branch to `main` and push it, and take the old `dev` branch off the remote — verify with `git branch -a` that the local branch is `main`, that `origin/main` exists, and that `origin/dev` does not.
- [x] 1.2 Create the `release` branch from `main` and push it — verify with `git ls-remote --heads origin` that both `main` and `release` are there, and that `release` points at the same commit as `main`.
- [x] 1.3 Write the branch model into `AGENTS.md` — that `main` is the branch work lands on, that `release` is the branch a release is prepared on, that a merge into the main branch publishes a prerelease and a merge into the release branch publishes a release — verify by reading the section back and checking each claim against the workflows of groups 6 and 7.

## 2. The version and the interface the plugin is built against

- [x] 2.1 Give the crate a development version and pin the interface it is built against: set `version = "0.1.0-dev"` in `Cargo.toml` and add a `[package.metadata.keepasshttp]` section carrying `interface-tag = "v0.2.0"` — verify with `cargo metadata --format-version 1` that the package version is `0.1.0-dev` and that the metadata carries the tag.
- [x] 2.2 Write `scripts/release-version`, which reads the version from `[package] version` and offers `current`, `release`, `build`, `prerelease`, `bump` and `set` — verify that `scripts/release-version current` prints `0.1.0-dev`, that `release` prints `0.1.0`, that `build <sha>` and `prerelease <sha>` print a version that sorts before `0.1.0`, that `bump minor` prints `0.2.0-dev`, and that `set` writes a version that `current` reads back.
- [x] 2.3 Write `scripts/interface`, which prints the pinned interface tag and rewrites the dependency on `keepass-plugin-api` into the git dependency that pins it — verify that it prints `v0.2.0`, that the rewrite replaces the path dependency with the git dependency and pins it to that tag, and that the script reports the tag it was looking for when the tag is not there.
- [x] 2.4 Document the version scheme and the pinned interface in `README.md` — that the codebase carries a development version, that a release drops the suffix, and that a released plugin is built against the keepass-rs tag the manifest names — verify by reading the section back against `scripts/release-version` and `scripts/interface`.

## 3. Building and packaging the plugin

- [x] 3.1 Write `scripts/build-flags`, which prints the flags that remap the paths of the machine that built the plugin — verify that the flags name the cargo home and the workspace, and that `cargo build` accepts them when they are given through `CARGO_ENCODED_RUSTFLAGS`.
- [x] 3.2 Write `scripts/build`, which builds the plugin with those flags — verify that `scripts/build --release` produces `target/release/libkeepass_rs_plugin_keepasshttp.so`, and that the file holds neither the workspace path nor the path of the cargo home (search the built file for both).
- [x] 3.3 Write `scripts/package-plugin`, which names the built plugin for its version and its platform and copies it — verify that the packaged file is named `keepasshttp-<version>-<suffix>.kpplugin`, and that its extension is exactly `kpplugin`, which is what the application looks for.
- [x] 3.4 Write `scripts/package-sources`, which archives the tree of the commit that is checked out — verify that the archive unpacks into a directory named for the version, and that it holds no build output and no `.git`.
- [x] 3.5 Document the build in `README.md` — how the plugin is built and what the artefact is called — verify by following the commands the section gives, from a clean checkout, and getting a plugin.

## 4. The checks on a pull request

- [x] 4.1 Copy the application's `scripts/check-spec-sync` into this repository's `scripts/`, and run it here — verify that it reports `PASS: main specs match their archived deltas`, and that it checks the requirements of this repository's own archives.
- [x] 4.2 Replace `.github/workflows/pr.yml` with one that checks the application out beside the plugin and runs the formatting check, the lint check, the test suite, the specification validation and the specification-drift check, each reporting its own outcome, with the lint check failing on a warning — verify by pushing a branch carrying a deliberate clippy warning, and seeing the lint step fail while the steps after it still run.
- [x] 4.3 Give the pull request workflow read-only access to the contents and write access only to the pull requests — verify with `gh workflow view pr.yml --yaml` that the permissions block says so, and that the release workflow of group 7 is the only one that may write to the contents.

## 5. The build a pull request asks for

- [x] 5.1 Add the platform selection to the pull request workflow: the labels `build:linux`, `build:macos` and `build:win`, read without regard to case and in that order, with the run saying which platform it chose and naming the labels when it chose none — verify by labelling a pull request with `build:macOS` and reading what the run said.
- [x] 5.2 Add the build job, which runs on the runner for the chosen platform, needs the checks to have passed, and uploads an artefact named for the version and the platform — verify by labelling a pull request, and by downloading the artefact it produced.
- [x] 5.3 Write `scripts/pr-build-comment`, which keeps the pull request's build comment up to date and strikes the previous build's entry through — verify by rebuilding, and seeing one comment with the earlier entry struck through and the new one added.
- [x] 5.4 Document the labels in `README.md` — what each one asks for, and that a pull request's build is a development build and never a release — verify by reading the section back against the workflow.

## 6. The prerelease

- [x] 6.1 Write `scripts/release-commits`, which lists the commits between the previous release and here — verify that it lists the commits since the last tag carrying a plain version, and that it lists every commit when there is no such tag.
- [x] 6.2 Write `.github/workflows/prerelease.yml`, which publishes a prerelease when a pull request is merged into `main`, carrying the plugin for Linux and the sources — verify by merging a pull request, and seeing a prerelease published, marked as one, with the plugin and the sources attached.
- [x] 6.3 Check that a push to `main` and a pull request closed without a merge publish nothing — verify by pushing a commit straight to `main`, and by closing a pull request, and seeing that no release appeared either time.

## 7. The release

- [x] 7.1 Write `.github/workflows/release.yml`, which prepares the version, builds the plugin for Linux, macOS and Windows against the pinned interface, packages it, and publishes the release with the sources and the tag `vX.Y.Z` — verify by merging into `release`, and seeing a release carrying three plugins, the sources and the tag.
- [x] 7.2 Add the version bump to the release workflow: the minor raised by one by default, the major when the pull request carries `release:major`, the patch zeroed and the development suffix kept, committed to the source branch and pushed — verify that the source branch carries the bumped version after a release, and that the bump commit touches `Cargo.toml` and nothing else.
- [x] 7.3 Make the release fail with a message naming the interface tag when that tag is not there — verify by pinning a tag that does not exist, and seeing the release fail with the tag in the message.
- [x] 7.4 Document the release in `README.md` — the branches, the version scheme, the tag, the pinned interface, and how a release is cut — verify by reading the section back against the two workflows.

## 8. The stale prereleases

- [x] 8.1 Write `scripts/prerelease-cleanup`, which finds the prereleases published more than a fortnight ago and removes each with its tag, keeping the drafts and the releases — verify with `--dry-run` that it lists exactly those prereleases and nothing else, and that it refuses to remove a release or a draft.
- [x] 8.2 Write `.github/workflows/prerelease-cleanup.yml`, which runs the cleanup every day and can be run by hand — verify by starting the workflow by hand, and seeing the removals the dry run named.

## Workflow follow-up

- The checks, the build and the prerelease need a token that may read
  the application, which is private: put it in the repository's secrets
  under the name `KEEPASS_RS_TOKEN`. Until it is there, every run
  fails at "Check out the application".
- The first release was built against keepass-rs's `v0.2.0`, which
  the application published on the eighth of December. The release
  workflow says by name which tag it is looking for, and fails when
  that tag is not there.
- The hosted macOS runners are scarce, and a job that asks for one
  may sit for a quarter of an hour and be cancelled without ever
  reaching a runner. The application's own release was held up by it
  once, and published on the next attempt. The plugin's own repository
  is public, so its macOS build is not held up in that way, but a
  release that waits for one should expect to wait.
- The specification-drift check dates an archived change by the last
  commit that touched it, so a squash of many commits into a branch
  that lacked them dates them all to the squash, and the check then
  believes an old delta is the newest. It matters for a branch that
  takes a large squash; the application's release branch took one.
- Plan the Debian package of the plugin, once keepass-rs's
  `the-application-looks-for-plugins-in-a-system-folder` change has
  shipped: a `package-deb` script that installs the `.kpplugin` into
  `/usr/share/keepass-rs/plugins`, and a release that carries it.
  **Done** — the `the-plugin-is-a-debian-package` change did it, and
  the release workflow carries the package.
- Archive the change after the project's review requirements are satisfied.
- Verify the archived result.
