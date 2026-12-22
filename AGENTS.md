# Agents

This repo is part of the tunnckoCoreHQ T3 Code project, the `~/github/tunnckoCoreHQ` folder. Agents launch from that folder, which loads the org skills from the `skills` repo and the root `AGENTS.md`. The folder `skills` of this repo is a link to `docs/skills`, the skills of the product for users of owo.

owo is a CLI for living agent identities: the library `owo-core`, with its MCP server and its ACP proxy, and the binary `owo` from `owo-cli`.

## Read first

- The page `lat.md/lat.md` lists the pages of the knowledge base. Read it, then the page that covers your change.
- The glossary `GLOSSARY.md` owns the terms. Use them as written.
- The folder `lat.md/adr/` holds the decisions. Read the ADR before you change what it decided.

## Checks

Run all of these before you report a change as done. CI runs the same commands.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo publish --workspace --dry-run
```

A change to `lat.md`, `docs`, or `site` also runs these commands inside the `site` folder. They need Node and pnpm.

```sh
pnpm install
pnpm lat
pnpm build
```

## Rules of this repo

- The folder `docs` holds the product's documents for users and their agents: the guide, the reference documents in `docs/reference`, and the skills in `docs/skills`. The binary embeds the skills, the glossary, and the templates in `crates/owo-core/templates`, and the site publishes the whole folder. A change to a flag, an output line, or a public type updates them in the same commit.
- The folder `lat.md` is the knowledge base of this repo, in the format of lat.md. A change to the behavior, the architecture, or a decision updates it in the same commit. The command `pnpm lat` runs `lat-core check`, which must pass.
- A pull request that changes what a user gets adds a changeset: one file in `.sampo/changesets/` that names every crate. The section "Release" of `lat.md/development.md` gives the format and says how a release happens.
- Run owo only with `--root <temp dir>` in tests, reviews, and proofs. Never run it against `~/.local/share/owo`.

## Merging

The branch `master` has a merge queue, and the repo has auto-merge. After you open a pull request, run `gh pr merge <number> --squash` on it. You need no further permission. This rule replaces any skill that says auto-merge is off or that only `full-send` merges.

The label "do not merge" holds a pull request, because the required check `hold / label` fails while it is there. Add it before the pull request enters the queue. Only the user removes it.

The pull request enters the queue when it is approved and its checks pass. The queue runs `ci / check` and `ci / test` again on top of `master`, then lands it. No check runs again on `master`.

- Run the command only on your own pull request. Never run it on the release pull request from `release/master`, because its merge publishes to crates.io and deploys the site.
- Never use `--admin`.

The agent that opened the pull request approves it as the other account of the org. Run `scripts/approve <PR URL>` from the folder of the `full-send` skill. It approves, then switches back, and a lock keeps two threads from switching at the same time.

- Approve only your own pull request, after its last push. A push after the approval dismisses it, so approve again.
- Never approve or merge the release pull request. CI approves it, and only the user merges it.
