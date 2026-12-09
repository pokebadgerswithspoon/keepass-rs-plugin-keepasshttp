# Tasks

## 1. The version script

- [x] 1.1 Make `scripts/release-version bump` raise a patch as well as
  a minor and a major, and make it always leave a development version
  behind: the suffix is `-dev` whatever version it is given, so a bump
  of a released version is a development version too — verify with
  `scripts/release-version bump minor` on a manifest carrying
  `0.1.0` and read the manifest back to see `0.2.0-dev`, and the same
  for `bump major` and `bump patch`.

- [x] 1.2 Add `scripts/release-version next <choice>`, which says the
  version that follows the current one: `default` raises the minor and
  zeroes the patch unless the version already carries a patch, in which
  case it raises the patch and leaves the minor alone; `bump patch`,
  `bump minor` and `bump major` raise what they name whatever the
  version carries — verify by running each of the four against a
  manifest carrying `0.1.0-dev` and against one carrying `0.1.2-dev`,
  and by reading the versions back.

- [x] 1.3 Add `scripts/release-version test`, which checks the
  version's rules and exits non-zero when one of them is wrong —
  verify by running it and seeing that every rule passes, and by
  breaking one of the rules in a scratch copy of the script and seeing
  that the command exits non-zero and names the rule.

- [x] 1.4 Rewrite the script's docstring so that it lists every
  command it has, in the order they are meant to be read, and says
  what each one is for — verify by reading the docstring back against
  the commands the script actually answers to.

## 2. The release workflow

- [x] 2.1 Replace the trigger in `.github/workflows/release.yml` with
  `workflow_dispatch` and an input named `bump` that is a choice of
  `default`, `bump patch`, `bump minor` and `bump major`, and set the
  concurrency group to `release` with `cancel-in-progress: false` —
  verify by parsing the file with `yamllint` and by reading the
  trigger back: the workflow offers the four choices, and the merge
  trigger is gone.

- [x] 2.2 Make the prepare job record the commit `main` holds, the
  version the release carries, and the version that follows it: the
  commit from `git rev-parse HEAD`, the release's version from
  `scripts/release-version release`, and the one that follows from
  `scripts/release-version next "${BUMP}"` — verify by running the
  three commands against the current manifest and reading the values
  back, and by checking that the job's outputs carry all three.

- [x] 2.3 Make the build job check out the commit the prepare job
  recorded rather than the branch's tip, write the released version
  into the manifest before it builds, and pin the interface as it does
  today — verify by reading the job's steps back and checking that
  the checkout is the recorded commit, that `scripts/release-version
  set` runs before `scripts/build --release`, and that the interface
  is still pinned with `scripts/interface exists` and `scripts/interface
  pin` before the fetch.

- [x] 2.4 Make the publish job check the application out beside the
  plugin, so that the dependency graph resolves and the lock file can
  be refreshed, and give it the token the other jobs use — verify by
  reading the job's steps back and checking that the checkout of the
  application carries `secrets.KEEPASS_RS_TOKEN || github.token`.

- [x] 2.5 Make the publish job make the release's two commits, in
  this order: write the released version into the manifest, refresh
  the lock with `cargo metadata`, and commit it as the release's
  commit; archive the sources at that commit with
  `scripts/package-sources`; write the version that follows into the
  manifest, refresh the lock again, and commit it as the commit that
  follows — verify by reading the steps back and checking that the
  archive is made between the two commits, and by the rehearsal in
  task 5.1.

- [x] 2.6 Make the publish job make the tag on the release's commit
  and push the branch and the tag in one transaction, with
  `git push --atomic`, and then publish the release against the tag
  that is already there, with `gh release create --verify-tag` —
  verify by reading the steps back and checking that the tag is made
  at the release's commit, that the push is atomic and carries both
  the branch and the tag, and that the release names the tag.

- [x] 2.7 Remove the `bump` job, which pushed the version bump to the
  pull request's head branch — verify by reading the workflow back
  and confirming that no job reads `github.event.pull_request`, and
  that no job pushes to anything but `main` and the release's tag.

## 3. The branch and the labels

- [x] 3.1 Delete the `release` branch — verify with `git rev-list
  --count main..release` that it has no commit that `main` does not
  before the deletion, and with `git branch --list release` that the
  branch is gone after it.

- [x] 3.2 Delete the `release:minor` and `release:major` labels in the
  repository's settings — verify with `gh label list` that neither
  label is there, and with `grep -rn "release:major\|release:minor"`
  over the repository that nothing asks for them.

## 4. The documentation

- [x] 4.1 Rewrite the README's section on the releases: the diagram
  shows one branch, the release is made by a job that is started by
  hand from `main`, the two commits the release leaves on `main` are
  described, the tag is on the release's commit, and the choice that
  says how big the release is is named — verify by reading the section
  back against the workflow and against `scripts/release-version`, and
  by checking that no line of it still says that a merge into a
  release branch publishes a release.

- [x] 4.2 Rewrite the AGENTS.md section on the branches: there is one
  branch, and a release is made by a job that is started by hand — and
  correct the same file's statement about the interface's version,
  which says version 8 and is at version 10 — verify by reading the
  section back against the workflow, and by checking the version
  against `keepass_plugin_api::ABI_VERSION` in the checkout beside the
  plugin.

## 5. The rehearsal

- [x] 5.1 Rehearse the publish job's steps in a scratch clone of the
  repository, with a bare repository as the remote, and verify that
  the branch ends up carrying the release's commit and the commit
  that follows it, that the tag is on the first of them, that the
  release's commit's manifest carries the released version and the
  lock file names it, that the commit that follows carries the
  development version, and that the push carries the branch and the
  tag together — verify by reading the scratch clone's log, its tags
  and its manifests, and by checking that a push that is refused
  leaves neither the commits nor the tag behind.

- [x] 5.2 Run the project's checks on the change — the formatting
  check, the lint check, the test suite, `openspec validate` and
  `scripts/check-spec-sync` — verify that each reports its own
  outcome and that all of them pass.

## Workflow follow-up

- Archive the change after the project's review requirements are
  satisfied, and check that the `releases` specification has been
  merged with the delta this change carries.
- Cut the first release with the new machinery: the button, the
  default choice, and the version the codebase declares.
