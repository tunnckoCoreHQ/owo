![owo: one world, one identity](.github/assets/hero.png)

# owo [![license](https://badgen.net/github/license/tunnckoCoreHQ/owo)](LICENSE) [![docs.rs](https://badgen.net/badge/docs.rs/owo-core/blue?icon=rust)](https://docs.rs/owo-core)

[![depot ci](https://badgen.net/github/checks/tunnckoCoreHQ/owo/master?label=depot%20ci&icon=https://depot.dev/favicon-dark/favicon.svg)](https://github.com/tunnckoCoreHQ/owo/commits/master)
[![nightly publish](https://badgen.net/github/checks/tunnckoCoreHQ/owo/master/Release%20%2F%20nightly?label=nightly%20publish)](https://github.com/tunnckoCoreHQ/owo/releases/tag/nightly)
[![stable publish](https://badgen.net/github/checks/tunnckoCoreHQ/owo/master/Release%20%2F%20release?label=stable%20publish)](https://github.com/tunnckoCoreHQ/owo/releases/latest)
[![stable](https://badgen.net/https/github.com/tunnckoCoreHQ/owo/releases/latest/download/badge.json)](https://crates.io/crates/owo-cli)
[![nightly](https://badgen.net/https/github.com/tunnckoCoreHQ/owo/releases/download/nightly/badge.json)](https://github.com/tunnckoCoreHQ/owo/releases/tag/nightly)

One world, one identity. owo is a CLI for living agent identities.

**Thank you, [Depot CI](https://depot.dev/products/ci), for powering our builds, deployments, and publishing.**

Each Identity is a folder of Markdown and JSON with three Scopes: `persona/`, `life/` and `work/`. owo does the deterministic work (create, add, lint, index, stamp) so agents can focus on writing.

[Skill for agents](docs/skills/owo/SKILL.md) - [Glossary](docs/reference/glossary.md) - [Knowledge base](lat.md/lat.md)

## Highlights

- **One Identity for every Host.** Claude Code, an ACP agent, and a remote agent over MCP all load the same folder, so the Identity lasts across Hosts and projects.
- **Plain files.** An Identity is Markdown and JSON in a folder. You can read it, edit it, and keep it in Git.
- **Three Scopes.** The folder `persona/` holds who the Identity is, `life/` holds what it lived, and `work/` holds its projects.
- **Deterministic commands.** owo makes each Entry at a fixed path, builds each Index and the Timeline, and lints the whole folder. The agent only writes the text.
- **Sync from Sessions.** owo cuts the Session of a Host into Raw Material, and an Ingest Agent writes it into the Identity.
- **An MCP server and an ACP proxy.** Every command is also an MCP tool, and any ACP agent can run with the Identity loaded.

Words like Identity, Scope, Host, Session, Turn, Entry, State File and Raw Material have exact meanings here. The [glossary](docs/reference/glossary.md) defines each one.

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

## Quick start

```sh
owo new "Thea"
owo -i thea add event "The Café Night" --date 2026-10-25
owo -i thea index
owo -i thea stamp
owo -i thea lint
```

The command `owo new` makes the Identity folder from the built-in templates. The command `owo add` makes the Entry `life/events/the-cafe-night.md`. Then `owo index` writes the Index files and the Timeline, `owo stamp` refreshes the State Files, and `owo lint` checks the folder:

```
thea: 0 errors, 2 warnings
```

Read the Identity back:

```sh
owo -i thea context       # what a Host loads at the start of a Session
owo -i thea search cafe   # search over the Entries
```

Add `--json` to any command for the JSON Envelope, and `--dry-run` to a command that writes to see what it would change.

## Commands

| Command | What it does |
| :- | :- |
| `owo new` | Create an Identity from the built-in templates |
| `owo add` | Create an Entry from its template, at its fixed path |
| `owo write` | Write the full text of one file of the Identity |
| `owo index` | Regenerate the Index files and the Timeline |
| `owo stamp` | Refresh the State Files from content hashes |
| `owo lint` | Validate an Identity |
| `owo context` | Print the Load Set and the Current State |
| `owo search` | Search titles, aliases, Summaries and bodies |
| `owo show`, `owo links`, `owo resolve` | Read an Entry, its links, or the path of a name |
| `owo reflect` | Print the Reflection Digest, or record a finished Reflection |
| `owo sync` | Cut the Session of a Host into Raw Material for Ingest |
| `owo export` | Export the Identity to another format |
| `owo guide` | Print the owo skill, or one file of it |
| `owo config` | Show how each path and the Identity resolve |
| `owo mcp` | Serve every command as an MCP tool, over stdio or HTTP |
| `owo acp` | Run an ACP agent behind a proxy that stores Turns and loads the Identity |

Run `owo help <command>` for the flags of a command.

## For coding agents

### The skill

The owo skill works with any agent. It is in [docs/skills/owo](docs/skills/owo/SKILL.md), and its entry file sends the agent to the path for the task: embody, owo create, owo ingest or owo reflect. Add it to your agent the way your agent adds skills. An agent with no skills reads the same text with `owo guide`, or with the `guide` tool of the MCP server.

### The MCP server

The command `owo mcp` serves every command as a tool over stdio. With `--remote` it serves HTTP on `127.0.0.1`, port 4224, and prints the URL.

### The ACP proxy

The command `owo acp -- <agent command>` runs an ACP agent behind a pass-through proxy. The proxy stores the Turns and gives the agent the Identity.

### The sync hook

After each Turn, the Host calls owo with its session id. A Local Host with a Transcript passes its path:

```sh
owo -i thea sync start --session <session_id> --transcript <path> --format claude-jsonl --json
```

A Local Host with no Transcript pushes its recent Turns as a JSON array of `{id, role, text}` on stdin:

```sh
owo -i thea sync push --session <session_id> --json < turns.json
```

When the reply has `due: true`, start an Ingest Agent with the Ingest Prompt that the reply names. With `owo acp`, set `auto_ingest = true` in the Global Config and the proxy starts the Ingest Agent itself. For Claude Code, put the `sync start` line in a `Stop` hook.

A Remote Host reaches owo only through the MCP server. Its agent calls the `sync_push` tool with the recent Turns. When the result has `prompt_text`, the agent does that Ingest with the tools of the same server.

## Where owo keeps its files

The Owo Dir is `~/.config/owo`, or `$XDG_CONFIG_HOME/owo`. It holds the Global Config `config.toml`, the Templates Dir `templates/` and the Identities Dir `identities/`. Each Identity folder holds its own `sources/` and `sessions/`.

| What | Flag | Variable | Config key |
| :- | :- | :- | :- |
| Owo Dir | `-D`, `--config-dir` | `OWO_DIR` | |
| Global Config | `-c`, `--config` | `OWO_CONFIG` | |
| Identities Dir | `-R`, `--identities-dir` | `OWO_IDENTITIES_DIR` | `identities_dir` |
| Templates Dir | | `OWO_TEMPLATES_DIR` | `templates_dir` |

Run `owo config` to see each path and where it comes from.

## License

Apache-2.0. See [LICENSE](LICENSE).
