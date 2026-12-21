# Formats

The on-disk formats that the code reads and writes.

## Owo dir layout

The owo dir holds what owo itself needs on one machine. By default it also holds the identities dir.

| Path | Holds |
| :- | :- |
| `config.toml` | The optional global config; see [[formats#Config resolution]] |
| `templates/` | The templates dir, with optional template overrides; see [[formats#Templates]] |
| `identities/` | The identities dir, one identity per `<slug>/` folder. It can be any other folder. It works well as a Git repository, whose history `owo changes` reads |

## Identity layout

An identity is the folder `<identities-dir>/<slug>/`. The command `owo new` makes its manifest, `.gitignore` and the three scopes; the first sync run or migrate makes `sources/` and `sessions/`.

| Folder | Holds |
| :- | :- |
| `persona/` | `soul.json` (SoulSpec v0.5), `state.json`, `IDENTITY.md`, `SOUL.md`, `VOICE.md`, `LOOK.md`, `MEMORY.md`, `examples/{good,bad,greetings}.md` |
| `life/` | `state.json`, `_index.md`, `timeline.md`, and one folder per category: characters, locations, cultures, factions, events, eras, threads, conflicts, insights, writing, daily-log, journal |
| `work/` | `state.json`, `PROFILE.md` (the work profile), `_index.md`, `projects/<p>/README.md` (the project readme), `projects/<p>/notes/YYYY-MM-DD_<slug>.md` (the project notes) |
| `sources/` | Raw material: transcripts, notes, slices. Entries cite these files, so the folder is committed |
| `sessions/` | The session data of sync: sync cursors `<session>.json`, ingest prompts `<session>.prompt.md`, locks, and turns files `<session>.turns.jsonl`. They belong to one machine, so `.gitignore` holds the line `sessions/` |

No file in `sources/` or `sessions/` is an entry; see [[decisions#Sources and sessions live in the identity folder]].

Each top-level location is a folder with `overview.md`. Rooms and angles are files beside it, and location folders sit one level deep.

## Persona files

Persona files are plain Markdown with no frontmatter; their stamps live in `persona/state.json`. They hold durable abstractions, so scenes, quotes and dated happenings live in `life/`.

| File | Holds |
| :- | :- |
| `IDENTITY.md` | Third person: who the identity is, biography, roles, the frame of its world. It names the accounts of the identity by kind only |
| `SOUL.md` | First person: beliefs, wants, emotional logic, boundaries |
| `VOICE.md` | How the identity talks and writes, per medium |
| `LOOK.md` | Durable appearance, style, signature moves |
| `MEMORY.md` | Compiled long-term memory, with the sections Patterns, Defining moments, Insights and Hints. Defining moments and insights are wikilinks; hints point into `life/` and `work/`. Only a reflection writes it |
| `examples/` | The files `good.md`, `bad.md`, and `greetings.md` with one `##` per greeting. Exports read them |

## Slugs and paths

One slug function turns a name into a path segment: transliterate to ASCII, lowercase, drop apostrophes, collapse other runs of non-alphanumerics to one hyphen, trim hyphens.

The name `Jay's Penthouse` becomes `jays-penthouse`. On a collision, the slug gets a short disambiguator and the short name stays as an alias. Daily logs, journal, writing and project notes are named `YYYY-MM-DD_<slug>.md`.

Entry file names and project folder names must be slugs, which the `schema` rule checks. A name gives a slug and a slug gives a path, so an agent can predict a path and fall back to `owo resolve`.

## Wikilinks

Wikilinks are Obsidian-style links: `[[Title]]`, `[[Title|shown text]]`, `[[Title#Section]]`. Resolution is in [[architecture#Wikilink resolution]].

Wikilinks inside inline code or fenced code do not count. A fence opens with three or more backticks or tildes and closes on a run of the same character at least as long. A backtick with no closing backtick on its line is plain text.

Persona files link by name: `[[IDENTITY]]`, `[[SOUL]]`, `[[VOICE]]`, `[[LOOK]]`, `[[MEMORY]]`. A link into a project wiki is `[[wiki:<project>:<path>#<Section>]]`, resolved against the project wiki path in [[cli#Context]].

## Entry frontmatter

Every life and work entry has YAML frontmatter with `type`, `title`, `aliases`, `summary`, `status`, `created`, `updated` and `sources`.

Lists are block lists (`  - item`), and an empty list is `[]`. A title or alias holds no `#`, `|`, `[` or `]`, because those break a `[[link]]` to it; the command `owo add` refuses them, and the `schema` rule reports them.

The `summary` field is one line. Indexes, search, the current state and the lorebook of a persona card use it.

Citations live only in frontmatter. The `sources` field holds paths relative to the `sources/` folder of the identity, with an optional `#L<a>-L<b>`, or plain text. The insight `evidence` and the thread `from` are wikilinks. Bodies have no Sources, Evidence or From section, and hold no path of raw material.

The `type` field must match the folder. The `status` field is `canon`, `disputed` (an open conflict links the entry) or `superseded` (with `superseded_by`). Dates are `YYYY-MM-DD` in story time: dates inside the life of the identity, not chat timestamps.

Dated types (daily-log, journal, writing, project-note) carry `date`, and the file name starts with it. Events need `date`; threads need `state: open|closed`; conflicts need `state: open|resolved`; location details need `parent`; project notes need `project` equal to their project folder.

| Type | Extra fields |
| :- | :- |
| `character` | `pronouns`, `kind` (person, identity, animal, being) |
| `location` | `region` |
| `location-detail` | `parent` |
| `event` | `date`, `era`, `places`, `people`, `defining` |
| `era` | `start`, `end` |
| `thread` | `state`, `opened`, `from` |
| `conflict` | `state`, `affects` |
| `insight` | `evidence` |
| `writing`, `daily-log`, `journal` | `date` |
| `project-readme` | `wiki`, `repo`, `started` |
| `project-note` | `date`, `project` |

## Entry bodies

Bodies use the sections their template gives. Life entries are in the own voice of the identity, first person.

Most entries use `## Description`, `## Key facts` and `## Relationships`. Events use `## What happened`, `## Key facts` and `## Lines`: exact quotes worth keeping, linked as `[[Event#Lines]]`. Daily logs are bullet lists. A project readme starts with `## About`, one or two sentences on what the project is, then `## What I do here`. Journal, writing and `work/PROFILE.md` are free prose.

The exact personal identifiers of a character (birth date, handles, emails, phone numbers, addresses, full names of private people) go under `## Identifiers` in that character's file. Every other file refers to them by role and link, which the `identifiers` rule in [[lint]] enforces.

## identity.json

The manifest of the identity, which the CLI reads. The SoulSpec v0.5 manifest is `persona/soul.json`, and `owo stamp` bumps its minor version when a persona file changes.

| Field | Meaning |
| :- | :- |
| `schema`, `slug`, `name` | The schema `owo/1`, the slug, the name |
| `nickname` | Optional; the persona card export uses it |
| `accounts` | The accounts of the identity as `{kind, handle}`. Handles appear only here |
| `budgets` | Persona word budgets that override the defaults in [[lint]] |
| `reflect_every_days` | Days between reflections, 7 by default |

## State files

Each `state.json` has `files`: a map from scope-relative path to `{updated, hash}`. A stamp is RFC 3339 UTC and moves only when the hash changes. A hash is `b3:<blake3 hex>` of the file text.

The file `persona/state.json` adds `changelog` and `reflection`. Each persona change in `changelog` is `{at, file, change, evidence}`, which `owo persona change` appends. The `reflection` object holds `last_reflected`, `reflected_through` and `memory_hash`; lint warns when the MEMORY.md hash differs from `memory_hash`.

A command that rewrites a state file, `persona/soul.json` or a sync cursor exits 1 when the file exists but does not parse or is not an object, so a broken file is never replaced with an empty one. When a persona file changed, `owo stamp` reads `persona/soul.json` before it writes any file, so a broken one fails the stamp with nothing touched. How writes land is in [[decisions#Writes are all or nothing]].

## Generated files

Generated files start with a marker comment and depend only on entry content, so regeneration is deterministic and comparable byte for byte. Only `owo index` writes them.

Each life category `_index.md` lists `- [[Title]] (marks): summary (aliases: ...)`. The marks name a `state` other than open (closed, resolved) and a `status` other than canon. Location details nest under their overview.

The page `life/_index.md` lists the categories with counts. A category heading is its folder name in title case, so `daily-log` is `Daily Log`. The page `life/timeline.md` groups events under eras, sorted by `date`; the `era` field resolves like any link (title, alias, slug, label). The page `work/_index.md` lists the work profile and the projects with their note counts.

## Config resolution

owo finds the owo dir first, then the global config, then the two folders the config can set. Each comes from its flag, its variable, its config key when it has one, then its default.

| What | Flag | Variable | Config key | Default |
| :- | :- | :- | :- | :- |
| Owo dir | `-D`, `--config-dir` | `OWO_DIR` | | `$XDG_CONFIG_HOME/owo`, else `~/.config/owo` |
| Global config | `-c`, `--config` | `OWO_CONFIG` | | `config.toml` in the owo dir |
| Identities dir | `-R`, `--identities-dir` | `OWO_IDENTITIES_DIR` | `identities_dir` | `identities/` in the owo dir |
| Templates dir | | `OWO_TEMPLATES_DIR` | `templates_dir` | `templates/` in the owo dir |

A relative path from a flag or a variable starts at the working folder. A relative path in the config starts at the folder of the config file. The prefix `~/` expands to `$HOME` in a variable and in the config. With no flag, no `OWO_DIR`, no `XDG_CONFIG_HOME` and no `HOME`, the owo dir cannot be found, which is a config error.

The global config is TOML. The default file may be missing, but a file named with `-c` or `OWO_CONFIG` must exist. A key that owo does not know is a config error, so a key from an older layout, such as `root`, fails loudly.

The identity resolves from `-i`, `OWO_IDENTITY`, `identity` in the config, then the only identity in the identities dir. The project resolves from `--project`, then `OWO_PROJECT`; see [[decisions#Working project versus project filter]]. The run size of sync is `sync_every` in the config, else 6; an explicit `every` wins over it.

Two keys set the auto-ingest of `owo acp`. The key `auto_ingest` (false by default) turns it on. The key `ingest_command` is an array of strings, such as `["claude", "-p"]`, that gets the ingest prompt as its last argument. Without it the proxy takes the ingest command from the ACP agent command; see [[decisions#ACP proxy runs the ingest in the background]].

See [[decisions#One owo dir, and no local config]].

## Templates

Templates are embedded in the binary, so it works with no install step; see [ADR-0002](adr/0002-small-dependency-set.md).

A file `<templates-dir>/<name>` overrides one. The name is the identity-relative path for identity files (`persona/IDENTITY.md`, `work/PROFILE.md`, `.gitignore`) and `<type>.md` for entries (`character.md`, `project-readme.md`).

Placeholders are `{{name}}`, `{{slug}}`, `{{title}}`, `{{today}}`, `{{date}}`, `{{parent}}` and `{{project}}`. The form `{{key_yaml}}` escapes double quotes for YAML strings, and `{{key_json}}` escapes for JSON strings. Filling is one pass, so `{{key}}` text inside a value stays as written. The `start` and `end` of an era stay empty until the author sets them.
