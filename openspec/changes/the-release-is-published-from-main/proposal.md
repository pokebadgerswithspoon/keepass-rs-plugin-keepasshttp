# Proposal

## Why

The `release` branch holds nothing of its own. It is eight commits
behind `main`, it carries no commit that `main` does not, and it has
never made a release: the repository has no tags at all. It is a
branch that exists to be merged into.

And the workflow that would use it has three defects that are felt
rather than argued about.

The release's version bump is pushed to
`github.event.pull_request.head.ref` — the branch the pull request
came *from*. The bump therefore lands on a feature branch, `main` and
`release` disagree about the version from that day on, and a pull
request opened the other way round would push the bump onto `release`
and leave `main` where it was. The version a branch carries would
depend on how a pull request was opened.

The release makes no commit in the repository. The released version
exists only in the build's working tree, where the workflow writes it
before it builds; the tag is made by the release, and it points at a
commit whose manifest still says `0.1.0-dev`. The tag does not
describe itself — a reader has to know the convention to understand
it — and a release that fails after the tag is made leaves a tag
behind.

And the size of the release is decided by a label on a pull request
rather than by the person who makes the release, so it is decided
before anybody has looked at what is being released.

The application beside it solved this the same way. It has one
branch, the release is made by a job that is started by hand, and the
job says how big the release is. This change gives the plugin the
same machinery.

## What Changes

- **The `release` branch is gone.** `main` is the only branch, and it
  is the branch the release is made from.
- **The release is published by a job that is started by hand.** The
  trigger is `workflow_dispatch`: a button, with a choice that says
  how big the release is. The choice offers `default`, `bump patch`,
  `bump minor` and `bump major`. The branch the dropdown happens to
  name is ignored — a release is a release of `main`.
- **`main` gets two commits for a release.** The first carries the
  released version — `0.1.0`, without the `-dev` suffix — and is the
  commit the release is built from and the commit the release's tag
  points at. The second carries the next development version,
  `0.2.0-dev`, so that `main` is a development branch again.
- **The tag is made on the release commit, and the branch and the tag
  are pushed together.** The push is one transaction: either both
  land or neither does, and a release can never leave a tag behind
  that the branch does not carry.
- **The size of the release is chosen when the job is started.** By
  default the minor is raised and the patch set to zero — but a
  version that already carries a patch is on a patch line, and then
  the patch is raised and the minor is left alone. `bump patch`
  raises the patch whatever the version carries, `bump minor` raises
  the minor, and `bump major` raises the major and sets the minor and
  the patch to zero. The `release:minor` and `release:major` labels
  go away with the pull request they rode on.
- **The bump always leaves a development version behind.** The script's
  own docstring says the development suffix is kept, but it keeps the
  suffix of the version it is given — and the release commit carries
  a version without one, so `main` would be left on a version that is
  not a development version. The rule moves into the script.
- **The rules live in the script.** `scripts/release-version` gains
  `next`, a `patch` bump, and a `test` command that checks the
  version's rules, so that a rule written down in the workflow is not
  written down in the workflow *and* in the script, where the two
  drift.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the repository has one branch rather than two; a
  release is published by a job started by hand rather than by a
  merge into the release branch; `main` carries the released version
  and then the next development version; the release's tag is on the
  release commit and is pushed with the branch; and the size of the
  release is chosen when the job is started, rather than by a label
  on a pull request.

## Impact

- **`.github/workflows/release.yml`** — the trigger changes from a
  merge into the release branch to a job started by hand; the job
  gains the choice that says how big the release is; the release
  gains its own commit and the commit that follows it; the tag is
  made on the release commit and pushed with the branch; and the bump
  job, which pushed to the pull request's head branch, goes away.
- **`scripts/release-version`** — `next` is added, `bump` gains a
  patch and always leaves a development version behind, and `test` is
  added to check the rules.
- **The `release` branch** — deleted, and so are the `release:minor`
  and `release:major` labels.
- **`README.md`** — the section on the releases is rewritten to say
  that the release is made by hand from `main`.
- **`openspec/specs/releases/spec.md`** — the requirements that
  describe the two branches, the merge that publishes a release and
  the label that sizes it are merged when this change archives.
- **Nothing else.** The plugin, the protocol, the interface, the
  Debian package, the prerelease workflow, the cleanup of the stale
  prereleases and the checks on a pull request are all as they were.

## Out of scope

- **The protocol.** No part of it is touched: no request type, no
  member of a request or an answer, no cipher, and no file in the
  database. The plugin serves exactly what it served before.
- **The prerelease workflow.** A merge into `main` still publishes a
  prerelease of its own, and a release does not change what a
  prerelease is. The release's two commits are pushes to `main`, not
  merges, and they publish no prerelease — as no push to `main` does.
- **The cleanup of the stale prereleases.** It cannot mistake a
  release's tag for a prerelease's: it only ever removes a tag that
  carries a development version.
- **The release's contents.** The plugin for the three platforms, the
  Debian package and the sources are carried exactly as they are, and
  the release is still built against the interface tag the manifest
  pins.
- **The checks on a pull request** and the build a label asks for.
- **A maintenance branch for a patch line.** The branch can be cut
  when there is a patch to cut it for; this change plans none.
- **Signing the release's tag.** The tag is annotated, and `git tag
  -s` would sign it, but the signing key's presence on a runner is
  this project's own business.
