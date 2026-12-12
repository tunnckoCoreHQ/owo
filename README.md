![owo: one world, one identity](.github/assets/hero.png)

# owo [![license](https://badgen.net/github/license/tunnckoCoreHQ/owo)](LICENSE) [![docs.rs](https://badgen.net/badge/docs.rs/owo-core/blue?icon=rust)](https://docs.rs/owo-core)

[![depot ci](https://badgen.net/github/checks/tunnckoCoreHQ/owo/master?label=depot%20ci&icon=https://depot.dev/favicon-dark/favicon.svg)](https://github.com/tunnckoCoreHQ/owo/commits/master)
[![nightly publish](https://badgen.net/github/checks/tunnckoCoreHQ/owo/master/CI%20%2F%20nightly?label=nightly%20publish)](https://github.com/tunnckoCoreHQ/owo/releases/tag/nightly)
[![stable publish](https://badgen.net/github/checks/tunnckoCoreHQ/owo/master/CI%20%2F%20release?label=stable%20publish)](https://github.com/tunnckoCoreHQ/owo/releases/latest)
[![stable](https://badgen.net/https/github.com/tunnckoCoreHQ/owo/releases/latest/download/badge.json)](https://crates.io/crates/owo-cli)
[![nightly](https://badgen.net/https/github.com/tunnckoCoreHQ/owo/releases/download/nightly/badge.json)](https://github.com/tunnckoCoreHQ/owo/releases/tag/nightly)

One world, one identity. owo is a CLI for living agent identities.

**Thank you, [Depot CI](https://depot.dev/products/ci), for powering our builds, deployments, and publishing.**

Each Identity is a folder of Markdown and JSON with three Scopes: `persona/`, `life/` and `work/`. owo does the deterministic work (create, add, lint, index, stamp) so agents can focus on writing.

## Install

Install the release from crates.io. The binary is `owo`.

```sh
cargo install --locked owo-cli
```

A program that links the library uses `owo-core`:

```toml
[dependencies]
owo-core = "0.1"
```

To build from a clone of this repo:

```sh
cargo install --path crates/owo-cli
```
## Use

```sh
owo new "Thea"
owo -i thea add event "The Café Night" --date 2026-10-25
owo -i thea index && owo -i thea stamp && owo -i thea lint
```

## Where owo keeps its files

The Owo Dir is `~/.config/owo`, or `$XDG_CONFIG_HOME/owo`. It holds the Global Config `config.toml`, the Templates Dir `templates/` and the Identities Dir `identities/`. Each Identity folder holds its own `sources/` and `sessions/`.

| What | Flag | Variable | Config key |
| :- | :- | :- | :- |
| Owo Dir | `-D`, `--config-dir` | `OWO_DIR` | |
| Global Config | `-c`, `--config` | `OWO_CONFIG` | |
| Identities Dir | `-R`, `--identities-dir` | `OWO_IDENTITIES_DIR` | `identities_dir` |
| Templates Dir | | `OWO_TEMPLATES_DIR` | `templates_dir` |

Run `owo config` to see each path and where it comes from.

## Skills

The `skills/owo/` folder holds the owo skill. Its entry file sends the agent to the path for the task: embody, owo create, owo ingest or owo reflect. Link the whole folder into the Host's skills folder, for example `ln -s "$PWD/skills/owo" ~/.claude/skills/owo` for Claude Code, or copy it with links dereferenced: `cp -rL skills/owo ~/.claude/skills/owo`. The file `references/glossary.md` in it is a relative symlink to the glossary of the repo, `docs/reference/glossary.md`, so a plain `cp -r` breaks it. An agent with no skills folder reads the same text with `owo guide`, or with the `guide` tool of the owo MCP server.

## Sync hook

After each Turn, the Host calls owo with its session id, the Host's name for the Session. A Local Host with a Transcript passes its path:

```sh
owo -i thea sync start --session <session_id> --transcript <path> --format claude-jsonl --json
```

A Local Host with no Transcript file pushes its recent Turns as a JSON array of `{id, role, text}` on stdin, where `id` is the turn id, the Host's own id for that Turn:

```sh
owo -i thea sync push --session <session_id> --json < turns.json
```

When the reply has `due: true`, start an Ingest Agent with the Ingest Prompt it names, a path from the Identity folder. The Ingest Prompt is the whole task of the Sync Run: it asks for owo ingest, and its last step is `owo sync done` for that run. With `owo acp`, set `auto_ingest = true` in the Global Config and the proxy starts the Ingest Agent itself. For Claude Code, put the `sync start` line in a `Stop` hook.

A Remote Host reaches owo only through the MCP server (`owo mcp`). Its agent calls the `sync_push` tool with the recent Turns. When the result has `prompt_text`, the agent does that Ingest with the tools of the same server.

More: [lat.md/](lat.md/lat.md), and the terms in [GLOSSARY.md](GLOSSARY.md).