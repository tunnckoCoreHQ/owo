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

The workflow [[.depot/workflows/release.yml]] runs on a push to `master` only. Its job `ci` runs the checks on the pushed commit, and nothing publishes until they pass.

1. A push that adds a changeset builds a nightly, such as `0.1.0-nightly.20261220.31`, publishes every crate with that version to crates.io, tags it `v<version>`, and replaces the prerelease "Nightly" with it. Each crate of a nightly needs the exact version of the others.
2. While a changeset waits, the job `release` opens or updates the pull request "chore: release owo" from the branch `release/master`. It removes the changesets, sets the new version, and writes the changelogs. GitHub signs its commit, because `master` takes only signed commits.
3. A merge of that pull request makes the stable release: the crates on crates.io, the tags, and the GitHub release `owo v<version>`. Only the user merges it, because a version on crates.io stays there for good.

A release has the archive `owo-<arch>-unknown-linux-gnu.tar.gz` for `x86_64` and `aarch64`, the `.crate` file of each crate, and `badge.json` for the badges of the README. The tag `v<version>` tells that a stable release is done, so a release that fails before its tag runs again on the next push.

Both jobs that publish read the secret `CARGO_REGISTRY_TOKEN` of Depot CI. Its variant `owo` applies to this repo and to the branch `master` only, so no pull request reads it. The job `check` runs `cargo publish --workspace --dry-run`, so a crate that crates.io would refuse for its manifest or its files fails before it lands.

The site has its own deploy, which no release starts: the job `site` deploys it on every push to `master`.
