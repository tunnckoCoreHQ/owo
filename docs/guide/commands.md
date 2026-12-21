---
title: Commands
description: Every owo command in one table, and how to do the common jobs by hand.
---

The command `owo help` lists the commands, and `owo help <command>` shows the options of one. This page groups them by job. For each option, see the [command reference](../reference/cli.md).

## All commands

| Command | What it does |
| --- | --- |
| `owo new` | Creates an identity from the templates |
| `owo list` | Lists your identities, with the last change and the projects of each |
| `owo config` | Shows which folders, settings and identity owo uses, and why |
| `owo context` | Prints what an app loads at the start of a chat |
| `owo state` | Prints where the identity stands now |
| `owo persona` | Prints the files that say who the identity is |
| `owo persona change`, `owo persona changelog` | Records a change to the persona, or prints all of them |
| `owo add` | Creates an entry from its template |
| `owo write` | Replaces the whole text of one file |
| `owo show` | Prints an entry, or one section of it |
| `owo search` | Searches titles, other names, summaries and text |
| `owo resolve` | Prints the path of the entry with a name |
| `owo links` | Prints the links to and from an entry |
| `owo changes` | Lists what changed, by day |
| `owo stamp` | Records which files changed |
| `owo index` | Builds the lists and the timeline again |
| `owo lint` | Checks the identity for mistakes |
| `owo reflect`, `owo reflect done` | Prints what a reflection reads, or records that one is finished |
| `owo sync start`, `push`, `done`, `due` | Records a chat into the identity. See [Sync and ingest](sync.mdx). |
| `owo export persona-card`, `skill`, `soulspec` | Writes the identity in another format. See [Export](export.md). |
| `owo guide` | Prints the instructions for agents. See [The skill for agents](../connect/skill.md). |
| `owo templates list`, `owo templates show` | Lists the templates, or prints one |
| `owo slug` | Prints the slug of a text |
| `owo migrate v1` | Moves an identity from the older v1 layout |
| `owo mcp` | Serves the commands as tools for other apps. See [MCP apps](../connect/mcp.md). |
| `owo acp` | Runs an agent with the identity loaded. See [T3 Code and ACP apps](../connect/acp.mdx). |

## Find something

```sh
owo -i thea search ferry
```

```text
  1.99  life/characters/sam.md  Sam
        18: Sam comes in after the last ferry and orders mint tea.
  0.92  persona/IDENTITY.md  Identity
        15: A harbor town with one ferry a day.
```

Each match has a score, its path, its title and its best line. Narrow the search with `--scope life`, `--kind event` or `--since 2026-10-01`. A search with no match exits with code 1.

When you know the name of an entry, read it or see what links to it:

```sh
owo -i thea show Sam --section "Key facts"
owo -i thea links Sam
```

```text
## Key facts

- Works on the ferry.
```

```text
in  persona/IDENTITY.md:11  - Host of the café, and a friend to [[Sam]].
```

A name is a title, another name from `aliases`, a slug or a path. Capital letters do not matter.

## Write something down

A small thing goes in the daily log, the list of small things of one day. Each day has one, and the first one needs a title:

```sh
owo -i thea add daily-log "First day"
```

```text
life/daily-log/2026-12-21_first-day.md
```

Later that day, the same command without a title prints the path again:

```text
exists life/daily-log/2026-12-21_first-day.md
```

Something worth recalling later gets its own entry, with the day it happened:

```sh
owo -i thea add event "The Café Night" --date 2026-10-25
```

The page [Files of an identity](../reference/files.md) lists every type of entry.

After a change, run the checkpoint:

```sh
owo -i thea stamp && owo -i thea index && owo -i thea lint --changed
```

With `--changed`, the check reports only the files that you changed.

## Track a project

A project is a piece of work that the identity takes part in. Add it once, then write a note about each piece of work:

```sh
owo -i thea add project-readme "Picture Book" --wiki ~/code/picture-book/docs
owo -i thea add project-note "First sketches" --project picture-book
owo -i thea context --project picture-book
```

The value of `--wiki` is where the documents of the project itself are. The identity keeps its own experience, and the facts of the project stay with the project. With `--project`, the context adds the work profile, the project and its last 3 notes.

## Try a command first

Every command that writes has `--dry-run`. It writes nothing and lists what it would write:

```sh
owo -i thea index --dry-run
```

```text
would write /home/you/.config/owo/identities/thea/life/_index.md
would write /home/you/.config/owo/identities/thea/life/characters/_index.md
```

## Use owo in a script

Add `--json` to any command except `owo mcp` and `owo acp`. The result always has the same four fields:

```json
{
  "ok": true,
  "data": {
    "path": "life/events/x.md",
    "created": true
  },
  "warnings": [],
  "errors": []
}
```

The [exit codes](../reference/cli.md#exit-codes) are the same for every command.
