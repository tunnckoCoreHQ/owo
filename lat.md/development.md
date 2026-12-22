# Development

The root `AGENTS.md` gives the checks and the rules of the repo, and how a pull request lands. This page says how a change reaches a release.

## Release

Sampo versions owo from changesets, and CI makes each release. A release has every crate on crates.io, and a GitHub release with the binary for Linux.

Every crate takes one version from [[Cargo.toml]], and [[.sampo/config.toml]] holds them in one fixed group. A release tags each crate: `v<version>` for `owo-cli`, and `<crate>-v<version>` for the others. A crate names another crate of the workspace with a `version` and a `path`, because crates.io takes no dependency without a version.

### Add a changeset

A pull request that changes what a user gets adds one Markdown file in `.sampo/changesets/`. A pull request that changes only the docs, the tests, or CI adds none.

```md
---
cargo/owo-cli: patch
cargo/owo-core: patch
---

The command `owo lint` names the file of each finding.
```

- The changeset names every crate with one level: `patch` for a fix, `minor` for a new feature, and `major` for a change that breaks a user. The notes of a release come from the changelog of `owo-cli`, which gets only the lines of the changesets that name it.
- The text says what a user gets, in one line of the notes.
- The job `check` fails for a changeset that leaves a published crate out, and for one outside the fixed group. So a pull request that adds a crate adds it to the group and to each changeset that waits.

The command `sampo add` writes the file. Install it with `cargo install --locked sampo@0.28.0`.

### What a push to master does

The workflow [[.depot/workflows/release.yml]] ships either a nightly or a release. Its jobs are `plan`, `build`, `site`, and `publish`, and each waits for the one before it. So a commit that does not build ships nothing.

No check runs, because the merge queue tested the same commit.

The script [[.depot/plan.sh]] picks the channel. The push is `prod` when it sets the version of the workspace to one that has a changelog, which only the merge of the release PR does. Else it is `nightly`. A trigger cannot tell the two apart, and a skipped job shows on the commit. So both channels run the same jobs, named `nightly publish` or `prod publish`, and the steps differ.

1. A nightly deploys the site to `nightly.owo.wgw.lol`. A push that adds a changeset also publishes every crate to crates.io with a version such as `0.1.0-nightly.20261220.31`, tags it `v<version>`, and replaces the prerelease "Nightly". Each crate of a nightly needs the exact version of the others.
2. While a changeset waits, the job `publish` then opens or updates the pull request "chore: release owo" from the branch `release/master`. It removes the changesets, sets the new version, and writes the changelogs. GitHub signs its commit, because `master` takes only signed commits. The job approves that commit as `olstenlarck`.
3. A merge of that pull request makes the release: the site at `owo.wgw.lol`, the crates on crates.io, the tags, and the GitHub release `owo v<version>`. The user starts it with "Merge when ready". No job does, because a version on crates.io stays there for good.

When a job of a release fails, retry it with `depot ci retry`. The next push does not finish the release, because it is a nightly.

A release has the archive `owo-<arch>-unknown-linux-gnu.tar.gz` for `x86_64` and `aarch64`, the `.crate` file of each crate, and `badge.json` for the badges of the README.

The job `publish` reads two secrets of Depot CI: `CARGO_REGISTRY_TOKEN` for crates.io, and `OLSTENLARCK_HQ_PAT` for the approval. Both apply to the branch `master` only, so no pull request reads them. The job `check` runs `cargo publish --workspace --dry-run`, so a crate that crates.io would refuse for its manifest or its files fails before it lands.

### The release PR runs no checks

The job `scope` of [[.depot/workflows/ci.yml]] finds the release PR, on the pull request and in the queue. The other jobs then skip, and GitHub counts a skipped required job as passed.

The release PR is the one that the bot `depot-code-access[bot]` opened from the branch `release/master` of this repo. The job asks GitHub for the author, because the event of the queue has only the number of the pull request. A pull request of anybody else with the same title or branch name runs every job. The jobs also run when `scope` fails.

The branch rules require `ci / check`, `ci / test` and `hold / label`. Depot CI names each check `<workflow> / <job>`, so a new name of a workflow or a job changes the names in the rules too.

### The site

The domain `owo.wgw.lol` changes only with a release. A merge to `master` goes to `nightly.owo.wgw.lol`, which is a preview of the Worker that nothing deletes.

A pull request that changes `docs` or `site` gets the preview `pr-<number>.owo.wgw.lol` from [[.depot/workflows/preview.yml]]. Its one job deploys the preview, updates it on each push, and deletes it when the pull request closes. Everything that the site shows is in those two folders. Any other pull request gets no preview and no comment about one, and neither does a release PR.

The preview is not a job of [[.depot/workflows/ci.yml]], because a skipped job shows on the pull request. It is not a required check. The job waits in its first step, because `needs` cannot name a job of another workflow. The step reads the check runs of the commit until each check in its list passed, and it fails when one did not. A new job of `ci.yml` joins that list.

The delete checks out the default branch, because the branch of a closed pull request can be gone. A push and a close stop the run before them, so an older run cannot deploy the preview again after the delete. A pull request that closes before its checks passed has no preview. The delete then gets the error 10025, `Preview not found`, and the job passes.

### The cache of the checks

A pull request and the queue read only the caches of their own branch and of `master`, and `master` runs no check.

So the speed comes from sccache, which keeps every compiled crate in Depot Cache for all branches. The cargo tools are downloaded as binaries.
