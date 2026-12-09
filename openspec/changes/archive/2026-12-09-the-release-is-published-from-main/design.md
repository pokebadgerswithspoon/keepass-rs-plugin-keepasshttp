# Design

## Context

The reference for this change is the release machinery of the
application beside it, at `../keepass-rs`. Its `release.yml` is a
`workflow_dispatch` job with a `bump` input — a choice of `default`,
`bump patch`, `bump minor` and `bump major` — that checks out `main`
regardless of the branch the dropdown named, builds three platforms,
makes the release commit and the commit that follows it, tags the
release commit, pushes the branch and the tag in one transaction, and
publishes the release against the tag that is already there.

The plugin's own `release.yml` is a different shape: it triggers on a
pull request into the `release` branch being closed, it publishes the
release with `gh release create` — which makes the tag itself — and a
separate `bump` job pushes the version bump to
`github.event.pull_request.head.ref`.

Three facts about this repository shape the work:

- The `release` branch has **no commit that `main` does not**
  (`git rev-list --count main..release` is 0), and it is eight commits
  behind `main`. It has never made a release: the repository has **no
  tags at all**. Deleting it loses nothing.
- The version lives in `[package]` of `Cargo.toml`, and `Cargo.lock`
  records the package's own version beside it. After the version is
  written, the lock is stale: `cargo metadata --locked` fails with
  exit 101. Refreshing it needs the dependency graph to resolve, and
  the dependency is a **path into the application**, so the
  application has to be checked out beside the plugin — as `pr.yml`
  and `prerelease.yml` already do.
- The release is built against a **published interface tag**, not
  against the checkout beside it. `scripts/interface pin` rewrites the
  dependency, and the build fetches the tag with the token the run
  carries.

## Goals / Non-Goals

**Goals:**

- One branch, and a release that is made from it by a person.
- A version bump that lands on `main` whatever shape the release was
  started in.
- A release's tag on the commit the release was built from, and on no
  other commit.
- A tag that `main` carries, or no tag at all.
- The size of the release decided by the person who makes it, from a
  menu that says what each choice does.

**Non-Goals:**

- What a prerelease is. The prerelease workflow is untouched: a merge
  into `main` publishes a prerelease of its own.
- What a release carries. The plugin for the three platforms, the
  Debian package and the sources are carried exactly as they are, and
  the release is still built against the interface tag the manifest
  pins.
- The rules of the version itself. `scripts/release-version` grows the
  commands the choice needs; it does not change what a version is.
- A maintenance branch for a patch line. The branch can be cut when
  there is a patch to cut it for.
- Signing the release's tag.

## Decisions

### The release branch goes, and `main` is the only branch

The branch holds nothing: it is a copy of `main` eight commits behind
it, with no commit of its own. A release made by merging into a copy
of the branch it comes from is a release that has to be merged back by
hand afterwards, and the version bump it pushes lands on the branch
the pull request came *from* — so which branch carries the version
depends on which way the pull request was opened.

The reference reached the same conclusion about the same shape of
branch, and the plugin's branch is in the same state the reference
found its own in.

**Alternative considered** — keep the branch and merge it back
properly, always with a merge commit. It works, and the cost is the
manual step and the two branches' permanent disagreement about the
version. A branch that carries nothing but a snapshot does not earn
that.

### The release is made by a job that is started by hand

The trigger is `workflow_dispatch`, with a choice that says how big
the release is: `default`, `bump patch`, `bump minor` or `bump major`.
The job releases the commit `main` holds, and the branch the dropdown
happened to name is ignored — a job that released whatever branch the
dropdown named would be a release of something else.

The reference's choice is the plugin's choice, with the same four
names and the same description of what each one does.

**Alternative considered** — keep the merge trigger and add the button
alongside it. Two ways to make a release, and the size of the release
decided in two places: a label on a pull request that has nothing to
do with the release, and a choice on the job that makes it. The label
goes with the pull request it rode on.

**Alternative considered** — a tag push as the trigger, with the
version written by hand. The size of the release and the version it
carries would be two things stated in two places, and a mistyped
version would be published. A job that computes the version from the
codebase cannot be wrong about it.

### `main` gets two commits: the release's, and the next development version's

The first commit carries the released version — `0.1.0`, without the
`-dev` suffix — and is the commit the release is built from and the
commit the release's tag points at. The second carries the next
development version, `0.2.0-dev`, so that `main` is a development
branch again.

This keeps the codebase's version a development version everywhere
except on the one commit that *is* the release, and it makes the
release's tag self-describing: `git show v0.1.0:Cargo.toml` says
`0.1.0`. Under the plugin's present workflow the tag points at a
commit whose manifest says `0.1.0-dev`, and a reader has to know the
convention to understand it.

**Alternative considered** — one commit, the bump alone. The tag
would point at the commit before the bump, whose manifest says
`0.1.0-dev`, and the tag would not describe itself.

**Alternative considered** — no release commit at all, which is what
the plugin does today: the released version is written into the
build's working tree and never committed. The tag then points at a
commit that is not the release, and the release's version exists
nowhere in the repository's history.

### The tag is made before the release, and pushed with the branch

The job makes the tag on the release commit itself and pushes it with
the branch, in one transaction: `git push --atomic origin HEAD:main
"refs/tags/${TAG}:refs/tags/${TAG}"`. Either both land or neither
does.

The release is then published for a tag that is already there, with
`gh release create --verify-tag`, which refuses to run when the tag
is not on the remote.

**Alternative considered** — `gh release create v0.1.0 --target <A>`,
which makes the tag and the release in one step. It is what the
workflow does now, and it has two problems: the tag is made by the
release, so a release that fails after the tag is made leaves a tag
behind; and a release that made its own tag would tag whatever the
target resolved to, which is `main`'s tip when no target is given —
and `main`'s tip may have moved since the job started.

### The push is atomic, and the job is not cancelled

The concurrency group is `release`, with `cancel-in-progress: false`,
so that two releases cannot fight over the branch and the tag.

A push that is rejected — because `main` has moved since the job
started — leaves neither the commits nor the tag behind, and the
release is not published. The job can be started again against the
newer `main`. That is the safe outcome: a release that is built from
one commit is not published against another.

### The rule about the size of the release lives in the script

`scripts/release-version next <choice>` says what follows the current
version, and the workflow asks it. The rule is the default and the
others override it:

- `default` raises the minor and zeroes the patch — unless the
  version already carries a patch, in which case it is on a patch
  line and the patch is raised and the minor is left alone.
- `bump patch` raises the patch whatever the version carries.
- `bump minor` raises the minor whatever the version carries.
- `bump major` raises the major and zeroes the minor and the patch.

A rule written down in the workflow is a rule written down in the
workflow *and* in the script, and the two drift. The script's own
docstring is the place the rule is written down.

`bump` keeps the development suffix whatever version it is given, and
`next` keeps it too. The plugin's script today keeps the suffix of
the version it is given and keeps nothing when that version has no
suffix — and the release commit carries a version without one, so
`main` would be left on a version that is not a development version.
The script's docstring says the suffix is kept, so this is the script
not doing what it says.

`scripts/release-version test` checks the rules, so that a rule that
is only written down is right only by accident.

### The publish job checks the application out beside the plugin

The publish job writes the version into the manifest twice — once for
the release commit and once for the commit that follows it — and the
lock file records the package's own version, so the lock has to be
refreshed each time.

Refreshing it resolves the dependency graph, and the dependency is a
path into the application. Measured: `cargo metadata --locked` fails
with exit 101 once the version and the lock disagree, and
`cargo metadata --no-deps` succeeds but writes no lock file at all.
So the application is checked out beside the plugin, with the token
the other jobs use, and the full `cargo metadata` refreshes the lock.

**Alternative considered** — write the lock file's version line by
hand. It is one line, and it is what the lock file holds. It is also a
second place to keep the version in sync, and the one cargo itself
writes is the one the project's `--locked` builds trust.

**Alternative considered** — make the lock file's refresh a command of
the version script, so that the version is written in one place. The
script would then have to resolve the dependency graph to know the
interface's version, and it would have to do it with the application
beside it — the same requirement, with the script carrying it.

### The release's build is made from the commit the release is made from

The prepare job records the commit `main` holds, and the build job
and the publish job both check that commit out. The build job writes
the released version into the manifest, pins the interface and builds;
the publish job writes the same version into the same manifest,
refreshes the lock and commits.

The reference is the application itself, and it *is* the interface, so
its release commit and its release build are the same tree, byte for
byte. The plugin is not: it is built against a published interface
tag, so its build tree differs from its release commit in exactly two
places — the dependency on `keepass-plugin-api`, which the build pins
to the tag and the commit leaves as the path, and the lock file,
which the build's fetch rewrites to name the tag and the commit leaves
naming the checkout beside it. The released version is the same in
both.

That difference is deliberate and it stays: the pinned form is a
statement about the *build* — which interface the plugin was built
against — and the path form is what the repository holds between
releases.

### The sources are archived at the release commit

The release carries the sources of the commit it was published for.
`scripts/package-sources` archives `HEAD`, so the archive is made
after the release commit is made and before the commit that follows
it — the archive is of exactly the commit the tag points at.

**Alternative considered** — make both commits and archive `HEAD~1`.
The script would have to take the commit as an argument, and the
order of the workflow would stop mattering. The order is short
enough to keep it in one place.

### The secret-handling impact

The release job needs the application's token, for two things: to
read the application's tag through the API — `scripts/interface
exists` asks whether the tag is there — and to fetch the private
repository, which is done through git's `url.<...>.insteadOf`
configuration rather than through a URL written into a file.

**No secret is written into the repository by this change.** The
pinned dependency is the plain repository URL, and the rewrite to a
token-bearing one happens inside git, so neither `Cargo.toml` nor
`Cargo.lock` ever carries the token.

The ordering is what keeps it that way, and it is the one thing worth
being careful about: **the publish job commits from a tree whose
manifest is not pinned.** The pin belongs to the build, not to the
repository. A publish job that pinned the interface before committing
would commit a manifest that names a private repository and a lock
file that names a tag in it, and the release commit would no longer be
the tree the repository holds.

The publish job pushes with the run's own token, and never with the
application's.

## Risks / Trade-offs

- **The release now contains everything `main` has**, including merges
  that were never looked at for release-worthiness → every merge
  publishes a prerelease of its own, so every commit on `main` has
  been published before it is released, and the button is started by a
  person who can look at the prereleases first.

- **Nothing is released unless somebody starts the job** → that is
  the point of the change: the release is a decision, and the person
  who makes it is the one who says how big it is.

- **The publish job needs the application's checkout, and so its
  token** → the same `secrets.KEEPASS_RS_TOKEN || github.token` the
  other jobs use; the workflow fails with a clear message when the
  tag is not there, and the token is not required for anything the
  job does that a release is not.

- **A release that is started while `main` is moving fails** → it
  fails at the push, with nothing left behind: no commits on the
  branch, no tag, no release. The job is started again against the
  newer `main`.

- **The version can now sit on a patch line** → the default follows
  the version, so a patch line is left with a patch bump and a minor
  line with a minor bump, and `bump minor` is how a patch line is
  left.

- **The lock file has to be refreshed whenever the version is
  written** → the publish job does it, and the checks on a pull
  request catch a stale one.

- **The release's tag is made before the release is published, so a
  failure between the two leaves a tag** → the tag is on a commit
  `main` carries, so the release can be published again against it;
  the tag is never a tag of nothing.

## Migration Plan

There is nothing to migrate in the repository's history: it has no
tags, so there is no release whose tag would have to be moved, and no
release that was made from the branch.

1. The `release` branch is deleted. It has no commit that `main` does
   not, so nothing is lost.
2. The `release:minor` and `release:major` labels are deleted.
3. The `release` workflow is replaced by the hand-started one.
4. The first release after the change is made by hand: the button,
   `default`, and the version the codebase declares — `0.1.0`.

To undo the change: put the merge trigger back, recreate the branch
from `main`, re-add the labels, and revert the `releases`
specification with the change.
