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

A change to `lat.md`, `docs`, or `site` also runs these commands in the folder `site`. They need Node and pnpm.

```sh
pnpm install
pnpm lat
pnpm build
```

## Rules of this repo

- The folder `docs` holds the product's documents for users and their agents: the guide, the reference documents in `docs/reference`, and the skills in `docs/skills`. The binary embeds the skills, the glossary, and the templates in `templates`, and the site publishes the whole folder. A change to a flag, an output line, or a public type updates them in the same commit.
- The folder `lat.md` is the knowledge base of this repo, in the format of lat.md. A change to the behavior, the architecture, or a decision updates it in the same commit. The command `pnpm lat` runs `lat-core check`, which must pass.
- Run owo only with `--root <temp dir>` in tests, reviews, and proofs. Never run it against `~/.local/share/owo`.
- A change to `owo-core` or `owo-cli` that users see adds a changeset: `sampo add`, or a file in `.sampo/changesets/`.
