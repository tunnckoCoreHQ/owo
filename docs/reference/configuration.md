---
title: Configuration
description: The config.toml file, the environment variables, and how owo finds its folders and the identity.
---

owo works without any configuration. To change something, make the file `~/.config/owo/config.toml`.

```toml
# Where the identities are.
identities_dir = "~/identities"

# The identity to use when a command names none.
identity = "thea"

# Start an ingest after this many new messages from you.
sync_every = 10
```

## Settings

| Setting | Default | What it does |
| --- | --- | --- |
| `identities_dir` | `identities` in the owo folder | The folder that holds your identities |
| `templates_dir` | `templates` in the owo folder | The folder with your own templates |
| `identity` | none | The slug of the identity to use when a command names none |
| `sync_every` | `6` | How many new messages from you make a run due |
| `auto_ingest` | `false` | Lets `owo acp` start an agent for each run |
| `ingest_command` | from the agent that you run | The command that starts this agent |

A relative path starts at the folder of `config.toml`, and `~/` is your home folder. A setting that owo does not know is an error, so a typing mistake does not go unseen:

```text
unknown field `root`, expected one of `identities_dir`, `templates_dir`, `identity`, `sync_every`, `auto_ingest`, `ingest_command`
```

## Auto ingest

With `auto_ingest`, the program `owo acp` starts an agent in the background each time a run is due. The agent reads the new part of the chat and edits the identity. It is off by default, because it uses your subscription or API credits and works without asking you. The setting has no effect on the hooks of Claude Code or on `owo mcp`.

```toml
auto_ingest = true
```

owo knows the command for the agents of Claude, Codex and OpenCode. The page [T3 Code and ACP apps](../connect/acp.mdx#record-the-chat) lists them. For any other agent, or to use a cheaper model, set the command yourself:

```toml
auto_ingest = true
ingest_command = ["claude", "--model", "haiku", "--permission-mode", "acceptEdits", "--allowedTools", "Bash(owo:*)", "-p"]
```

owo adds the ingest prompt as the last argument and starts the command in the identities folder. The agent must be able to edit files there and to run `owo` with nobody to approve it. A plain `claude -p` cannot do that. owo then warns that the run is still pending.

One agent runs at a time. A run that fails stays pending, and owo tries it again after a later reply in the same chat.

## Environment variables

| Variable | What it sets |
| --- | --- |
| `OWO_DIR` | The owo folder, `~/.config/owo` by default |
| `OWO_CONFIG` | The config file |
| `OWO_IDENTITIES_DIR` | The folder that holds your identities |
| `OWO_TEMPLATES_DIR` | The folder with your own templates |
| `OWO_IDENTITY` | The identity to use |
| `OWO_PROJECT` | The project to use |

When `OWO_DIR` is not set, owo uses `$XDG_CONFIG_HOME/owo`, and without that variable `~/.config/owo`.

## Which value wins

The same thing can have an option, a variable and a setting. owo takes the first one that is there, from left to right:

| What | Option | Variable | Setting | Otherwise |
| --- | --- | --- | --- | --- |
| The owo folder | `-D`, `--config-dir` | `OWO_DIR` | | `~/.config/owo` |
| The config file | `-c`, `--config` | `OWO_CONFIG` | | `config.toml` in the owo folder |
| The identities folder | `-R`, `--identities-dir` | `OWO_IDENTITIES_DIR` | `identities_dir` | `identities` in the owo folder |
| The templates folder | | `OWO_TEMPLATES_DIR` | `templates_dir` | `templates` in the owo folder |
| The identity | `-i`, `--identity` | `OWO_IDENTITY` | `identity` | the only identity, when there is one |
| The project | `--project` | `OWO_PROJECT` | | none |

The commands `owo search` and `owo export persona-card` use a project only from the option `--project`. The command `owo sync due` uses an identity only from the option `-i`.

To see the result, run `owo config`:

```text
owo dir: /home/you/.config/owo (default)
config: /home/you/.config/owo/config.toml (default)
identities dir: /home/you/.config/owo/identities (default)
templates dir: /home/you/.config/owo/templates (default)
identity: thea (only identity)
project: -
```

## Settings of one identity

Each identity has a file `identity.json` with its own settings:

```json
{
  "schema": "owo/1",
  "slug": "thea",
  "name": "Thea",
  "nickname": null,
  "accounts": [],
  "budgets": {},
  "reflect_every_days": 7
}
```

| Field | What it does |
| --- | --- |
| `name`, `nickname` | The names of the identity. A character card uses the nickname. |
| `accounts` | The accounts of the identity itself, each with a `kind` and a `handle`. The handle must appear in no other file. |
| `budgets` | How many words a persona file may have before the check warns. See [the check rules](lint.md#word-budgets). |
| `reflect_every_days` | How many days until the next [reflection](../guide/reflection.md) is due |

## Your own templates

The command `owo templates list` shows the name of each template. To change one, print it into your templates folder and edit the copy. The file name is the name from the list, with `.md` at the end for a type of entry:

```sh
mkdir -p ~/.config/owo/templates
owo templates show event > ~/.config/owo/templates/event.md
```

The names in double braces, such as `{{title}}` and `{{today}}`, are filled in when owo makes the file. Keep the fields at the top of the template, because the check needs them.
