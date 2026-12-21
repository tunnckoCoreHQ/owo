---
title: Command reference
description: Every option of every owo command, the exit codes and the JSON output.
---

This page lists the options of each command. For the common jobs, see [Commands](../guide/commands.md). The command `owo help <command>` prints the same options for the version that you have.

## Options of every command

| Option | What it does |
| --- | --- |
| `-i`, `--identity <identity>` | The identity to use |
| `--project <project>` | The project to use |
| `-D`, `--config-dir <path>` | The owo folder |
| `-c`, `--config <path>` | The config file |
| `-R`, `--identities-dir <path>` | The folder that holds your identities |
| `--json` | Prints the result as JSON |
| `-q`, `--quiet` | Prints only problems and results, without confirmations |
| `-h`, `--help` | Prints the help |

The page [Configuration](configuration.md#which-value-wins) says what owo uses when you leave out one of the first five. The option `-V` or `--version` works only without a command.

Every command that writes also has `--dry-run`. It writes nothing and lists the files that it would write.

## Create and find identities

### owo new

The command `owo new <name>` creates an identity. It fails when the folder exists.

| Option | What it does |
| --- | --- |
| `--slug <slug>` | The folder name. By default owo makes it from the name. |

### owo list

The command `owo list` prints one line for each identity: the slug, the name, the day of the last change and the projects.

### owo config

The command `owo config` prints each folder, the identity and the project, and where each value comes from.

## Load

### owo context

The command `owo context` prints what an app loads at the start of a chat.

| Option | What it does |
| --- | --- |
| `--voice` | Adds how the identity talks |
| `--look` | Adds how the identity looks |
| `--with <name>` | Adds an entry. You can repeat it. |
| `--project <project>` | Adds the work profile, the project and its last notes |
| `--notes <n>` | How many notes of the project to add. The default is 3. |
| `--format <format>` | With `text`, the default, prints the text. With `paths`, prints the list of files. |

### owo state

The command `owo state` prints the last activity, recent days and events, open threads and the last reflection.

| Option | What it does |
| --- | --- |
| `--days <n>` | How many days back an event is recent. The default is 14. |

### owo persona

The command `owo persona` prints `IDENTITY.md` and `SOUL.md`. With one or more options, it prints only the files that you name.

| Option | The file |
| --- | --- |
| `--id` | `IDENTITY.md` |
| `--soul` | `SOUL.md` |
| `--voice` | `VOICE.md` |
| `--look` | `LOOK.md` |
| `--memory` | `MEMORY.md` |

## Read

### owo show

The command `owo show <name>` prints an entry. The name `wiki:<project>:<path>` prints a file from the documents of a project.

| Option | What it does |
| --- | --- |
| `--section <heading>` | Prints only this section |

### owo search

The command `owo search <words>` prints the best matches.

| Option | What it does |
| --- | --- |
| `--scope <scope>` | Searches only `persona`, `life` or `work` |
| `--kind <kind>` | Searches only one kind of entry, such as `event`. You can repeat it. |
| `--since <day>` | Searches only entries from this day or later, as `YYYY-MM-DD` |
| `--project <project>` | Searches only this project |
| `--limit <n>` | How many matches to print. The default is 10. |

### owo resolve

The command `owo resolve <name>` prints the path of the entry with this name. When nothing fits, it prints entries with a similar name and exits with code 1.

| Option | What it does |
| --- | --- |
| `--kind <kind>` | Looks only at one kind of entry |

### owo links

The command `owo links <name>` prints the links to an entry and the links in it. The name `owo wikilinks` does the same.

| Option | What it does |
| --- | --- |
| `--in` | Prints only the links to the entry |
| `--out` | Prints only the links in the entry |
| `--orphans` | Prints every entry that nothing links to. It needs no name. |

### owo changes

The command `owo changes` prints what changed, by day. It reads the Git history when the identity is in a repository, and the records of `owo stamp` when it is not.

| Option | What it does |
| --- | --- |
| `--days <n>` | Prints only the last days |
| `--since <day>` | Prints only changes from this day on. In a Git repository it also takes what `git log --since` takes, such as `yesterday`. |

## Write

### owo add

The command `owo add <type> <title>` creates an entry and prints its path. [Files of an identity](files.md#types-of-entries) lists the types.

| Option | What it does |
| --- | --- |
| `--date <day>` | The day of the entry. The default is today. |
| `--alias <name>` | Another name for the entry. You can repeat it. |
| `--parent <location>` | The location that a `location-detail` belongs to |
| `--project <project>` | The project that a `project-note` belongs to |
| `--wiki <path>` | For a `project-readme`: the documents of the project, as a path from the folder of the identity |

### owo write

The command `owo write <path>` replaces the whole text of one `.md` file in `persona/`, `life/` or `work/`. It reads the text from the input when you leave out `--content`. It refuses files that owo generates.

| Option | What it does |
| --- | --- |
| `--content <text>` | The new text |

### owo stamp

The command `owo stamp` records which files changed since the last time, and sets the field `updated` in them.

| Option | What it does |
| --- | --- |
| `--check` | Writes nothing, and exits with code 1 when something changed |

### owo index

The command `owo index` builds the `_index.md` files and the timeline again.

| Option | What it does |
| --- | --- |
| `--check` | Writes nothing, and exits with code 1 when a file is out of date |

### owo lint

The command `owo lint` checks the identity. It exits with code 1 when it finds an error. [Check rules](lint.md) lists what it looks for.

| Option | What it does |
| --- | --- |
| `--rule <rule>` | Runs only this rule. You can repeat it. |
| `--changed` | Reports only files that changed since the last commit or stamp |

## Reflect

### owo reflect

The command `owo reflect` prints what a [reflection](../guide/reflection.md) reads. It writes nothing.

### owo reflect done

The command `owo reflect done` records that a reflection is finished.

| Option | What it does |
| --- | --- |
| `--through <day>` | The last day that the reflection covered. The default is the newest day with a log, an event or a journal entry. |

### owo persona change

The command `owo persona change <file>` records why a persona file changed. It does not edit the file.

| Option | What it does |
| --- | --- |
| `--change <text>` | What changed, in one line. Required. |
| `--evidence <name>` | An entry that is a reason for the change. You can repeat it. |

### owo persona changelog

The command `owo persona changelog` prints these records. Add a file name, such as `SOUL.md`, to see only that file.

## Sync

The page [Sync and ingest](../guide/sync.mdx) explains these commands.

### owo sync start

The command `owo sync start` reads the file of a chat and starts a run when one is due.

| Option | What it does |
| --- | --- |
| `--session <id>` | Your id for the chat: letters, digits, `-`, `_` and `.`. Required. |
| `--transcript <path>` | The file of the chat. Required. |
| `--format <format>` | The kind of file: `jsonl` (the default), `claude-jsonl` or `opencode-json` |
| `--now` | Takes any new messages, without waiting for the number of `--every` |
| `--every <n>` | How many new messages from you make a run due. The default is `sync_every`, or 6. |

### owo sync push

The command `owo sync push` stores messages that the app sends, then does the same as `owo sync start`.

| Option | What it does |
| --- | --- |
| `--session <id>` | Your id for the chat. Required. |
| `--turns <json>` | The messages, as a JSON array of `{"id", "role", "text"}`. By default owo reads them from the input. |
| `--now` | Takes any new messages, without waiting for the number of `--every` |
| `--every <n>` | How many new messages from you make a run due |

One chat uses either `start` or `push`, never both.

### owo sync done

The command `owo sync done` ends a run.

| Option | What it does |
| --- | --- |
| `--session <id>` | The id of the chat. Required. |
| `--until <n>` | The end of the range that the run covered. Required. |

### owo sync due

The command `owo sync due` lists the runs that are not finished, of every identity or of the one that you name with `-i`.

## Export and move

### owo export persona-card

The command `owo export persona-card` writes a character card.

| Option | What it does |
| --- | --- |
| `--spec <version>` | The version of the format, `v3` (the default) or `v2` |
| `--out <path>` | The file to write. Without it, the card goes to the terminal. |
| `--png <path>` | An avatar to put the card in. It needs `--out`. |
| `--scenario <name>` | An event or a location whose summary becomes the scenario |
| `--project <project>` | Adds this project to the card, as the scenario |

### owo export skill

The command `owo export skill` writes a `SKILL.md` that loads the identity.

| Option | What it does |
| --- | --- |
| `--out <folder>` | The folder to write into. Required. |

### owo export soulspec

The command `owo export soulspec` writes a SoulSpec v0.5 package.

| Option | What it does |
| --- | --- |
| `--out <folder>` | The folder to write into. Required. |

### owo migrate v1

The command `owo migrate v1 <path>` makes a new identity from a folder in the older v1 layout.

| Option | What it does |
| --- | --- |
| `--out <folder>` | The folder of the new identity. Its last part must be a slug. Required. |

## For agents and apps

### owo guide

The command `owo guide` prints the first page of the owo skill. Add `create`, `embody`, `ingest`, `reflect`, `rules` or `glossary` for one of the other pages.

### owo mcp

The command `owo mcp` serves the commands as MCP tools to the app that starts it. See [MCP apps](../connect/mcp.md).

| Option | What it does |
| --- | --- |
| `--remote [<address>]` | Serves over HTTP on this address. The default address is `127.0.0.1`. It has no authentication, so read [Remote apps](../connect/remote.mdx) first. |
| `--port <port>` | The port for `--remote`. The default is 4224, or the next free one. |

### owo acp

The command `owo acp -- <agent command>` runs an ACP agent with the identity. See [T3 Code and ACP apps](../connect/acp.mdx).

| Option | What it does |
| --- | --- |
| `--inject` | Puts the context in the first message, and adds no MCP server |
| `--dry-run` | Stores no messages, starts no ingest, and lists what it would write when the agent stops |

## Small tools

### owo templates list

The command `owo templates list` prints each template and whether you replaced it.

### owo templates show

The command `owo templates show <name>` prints one template.

### owo slug

The command `owo slug <text>` prints the slug of a text. For example, `Jay's Penthouse` becomes `jays-penthouse`.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | It worked. |
| 1 | It found a problem: an error in the check, no match, or a file that exists already. |
| 2 | The command line is wrong. |
| 3 | The configuration does not fit: no identity chosen, or an identity or a project that does not exist. |
| 4 | owo could not read or write a file. |

The command `owo acp` exits with the code of the agent.

## JSON output

With `--json`, every command prints one object:

| Field | What it holds |
| --- | --- |
| `ok` | `true` when the command worked |
| `data` | The result. Its shape depends on the command. |
| `warnings` | A list of warnings |
| `errors` | A list of errors |
| `would_write` | Only with `--dry-run`: the paths that it would write |

Without `--json`, the result goes to the standard output. Warnings and errors go to the standard error, and each line starts with `owo:`.
