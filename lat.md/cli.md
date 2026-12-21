# CLI

What the binary does that `owo help` does not show: the output contract, exit codes, dry run, and the edge cases of each command. Run `owo help <command>` for its flags.

Every command takes the global flags `-D`, `-c`, `-R`, `-i`, `--project`, `--json` and `--quiet`. The first three say where owo finds its files; see [[formats#Config resolution]].

## Output

Stdout gets the JSON envelope with `--json`, else text. Stderr gets each warning as `owo: warning: <text>`, then the error.

The envelope is `{ "ok", "data", "warnings", "errors" }`, and a dry run adds `would_write`. An MCP tool returns the same envelope.

With `--quiet`, confirmation lines drop: the path that `add` and `write` print, the summaries of `stamp`, `index`, `lint` and `sync`, and `wrote <file>`. Result output, warnings and problems still print, and lint also drops its warning diagnostics.

Clap words a usage error. Any other error prints `owo: <error>`.

## Exit codes

Each exit code names one class of failure, the same for every command.

| Code | Meaning |
| :- | :- |
| 0 | Success |
| 1 | Problems found: lint errors, an existing path, an unknown template, a stale check, no search hits |
| 2 | Usage error, a date that is not `YYYY-MM-DD` included |
| 3 | Config error: no identity selected, a missing identity folder, a project that is not a slug or has no `README.md`, `auto_ingest` with no ingest command |
| 4 | I/O error |

A closed stdout, as in `owo search x | head`, ends the process quietly. In `owo mcp` and `owo acp` a closed pipe is a write error.

## Dry run

Each command that writes takes `--dry-run`, and its MCP tool takes `dryRun`. The command runs as usual, writes nothing, and lists what it would write. See [[decisions#Dry run keeps writes in memory]].

- The list names each file, and before it each folder the command would make, once each, in write order. A folder ends in `/`. Each path is the request path joined onto the identities dir or the working folder.
- With `--json` the envelope is the one of the real run, plus `would_write`.
- The text drops confirmation lines as `--quiet` does, then prints `would write <path>` for each path, or `would write nothing`.

A dry run tries no write, so it gives only the errors that come before the writes. For example, `owo new <name> --dry-run` for an existing identity exits 1, but a file in a read-only folder still shows in the list. A dry run takes no sync lock.

The ACP proxy takes `--dry-run` too. It stores no turns and starts no ingest agent, even with `auto_ingest`. Each push sees the turns that earlier pushes would have stored, so a run still comes due. At exit the proxy prints `owo: would write <path>` for each path.

The MCP server that the proxy adds is a separate `owo mcp` process, and its tools write unless a call sets `dryRun`. The command `owo mcp` itself writes nothing and takes no `--dry-run`.

## Commands

The edge cases of each command. A command that is not listed has none beyond its help.

| Command | Behavior |
| :- | :- |
| `new` | Exits 1 when anything, a broken symlink included, is at the identity path, and leaves it alone. When a later write fails, it removes the folder it made and nothing else |
| `add` | Writes the entry at its fixed path. The date and the `created` and `updated` fields default to the local day. Each day has one daily log: for a day that has one, `add daily-log` succeeds and prints `exists <path>`, whatever its title or slug; for a new day it needs a title. Any other existing path exits 1. The flag `--parent` is only for a location detail, and `--wiki` only for a project readme |
| `write` | Replaces the whole text of one authored file under `persona/`, `life/` or `work/`, from `--content` or stdin. It refuses empty text, generated files (after it drops `.` parts of the path) and paths outside the identity |
| `index` | With `--check`, it writes nothing, reports the stale files and exits 1 |
| `stamp` | See [[decisions#Stamp touches frontmatter]] |
| `resolve` | Prints the path a name resolves to; a file path works too. A miss exits 1 with the error `"<name>" does not resolve to one entry` and up to five candidates below it. Other commands that take a name give the same error with `; candidates: <paths>`. A missing name is a usage error before any identity resolves. An empty or blank name has no candidates |
| `resolve`, `search` | The flag is `--kind` and not `--type`, because it takes every kind, also a kind with no frontmatter type, such as `persona` or `work-profile`. An unknown kind exits 2 |
| `show` | Prints an entry, or one section at any heading level. A name `wiki:<p>:<path>` prints a file of the project wiki |
| `links` | The alias `owo wikilinks` exists in the CLI only. The MCP tool and the lint rule keep the name `links` |
| `context` | See [[cli#Context]] |
| `state` | With `--project`, it adds the last update and the recent project notes |
| `search` | No hits gives `ok: false` and exit 1. See [[decisions#Search is in-crate BM25]] |
| `reflect done` | Records `last_reflected`, `reflected_through` and the MEMORY.md hash. By default `reflected_through` is the newest date of a non-blank daily log, an event or a journal entry; see [[decisions#Reflection window uses two cursors]] |
| `persona` | Prints IDENTITY and SOUL, or the files its flags name, in a fixed order, each after a line `<!-- owo: <path> -->`. A missing file exits 1. See [[decisions#Persona prints persona files without the load set]] |
| `persona change` | Appends to `changelog` in `persona/state.json`. Evidence must resolve; a section or label part is kept in the record and ignored for resolution. Fewer than two links and no defining event gives a warning |
| `persona changelog` | Shows a change written by hand as written, also one with a field of the wrong type, so the last change is always the newest. Its text shows the string evidence of an array that also holds other values |
| `changes` | Lists changes by day. With `--days N` it starts N days before the local day. See [[decisions#Changes read Git, else stamps]] |
| `export` | See [[cli#Export]] |
| `sync` | See [[cli#Sync]] |
| `migrate v1` | See [[decisions#Migrate is mechanical]] |
| `mcp` | Serves each operation as a tool; a two-word operation is `reflect_done`, and a `-` becomes `_`. With `--remote` it listens on ADDR (default `127.0.0.1`), port N or 4224 (else the next free port), and prints `http://<addr>:<port>/mcp`. Its `-D`, `-c`, `-R`, `-i` and `--project` are defaults; each tool also takes `identity` and `project`. Paths in tool arguments are paths on the server. See [[decisions#MCP calls the library]] |
| `acp` | Runs an ACP agent behind a proxy; see [[decisions#ACP proxy passes lines through]]. With `--inject` and no identity in the identities dir, it exits 2. It exits with the code of the agent, or 1 when a signal killed the agent. It is not an MCP tool |
| `slug` | Exits 1 with a reason when the text has no letters or digits |
| `templates list` | Marks the overrides |
| `config` | Prints each path with its source (flag, environment, global config or default), then the identity with its source, and the project |
| `guide` | Prints the entry file of the owo skill, or one named file of it; see [[decisions#Skills live in the repo]] |

## Context

The command `owo context` prints the load set by tier, then the current state, which it derives from the state files and the frontmatter dates. It writes nothing.

- Core, always: `persona/IDENTITY.md`, `persona/SOUL.md`, `persona/MEMORY.md`.
- Voice and look: `persona/VOICE.md` and `persona/LOOK.md`, with `--voice` and `--look`.
- Work, with `--project <p>`: `work/PROFILE.md`, the project readme, the newest N project notes, and the project wiki path.
- With, for each `--with <name>`: the entry it resolves to, unless the load set already holds that file.
- State, always, under `## Current state`: the last activity per scope, the last project, recent days, recent events (counted back from the newest non-blank daily log or event date), open threads and conflicts, the reflection status, and where to look next.

Both formats, text and `--format paths`, put the current state last, after the project wiki path.

The project wiki path comes from `wiki` in the project readme, relative to the identity folder, with `~/` as the home folder; see [[decisions#Project wiki path is always emitted]]. The last project is the one with the newest file stamp under `work/projects/`.

## Reflect

The command `owo reflect` prints the reflection digest: what a reflection needs to compile MEMORY, as text or `--json`.

- The current MEMORY.md, its word count, and whether it changed outside a reflection.
- The files whose stamp moved after `last_reflected` (MEMORY.md excluded), with type, summary, word count, and Git `+added -removed` lines when the identity folder is in a repo.
- The daily logs after `reflected_through`, with their bodies.
- The events and journal entries dated after `reflected_through`, and the insights among the changed files.
- The open threads and conflicts, and the last persona change.
- Three-word phrases that recur on three or more of those daily logs, each inside one line, starting and ending with a content word.

## Export

The command `owo export persona-card` writes Character Card V3 JSON, or V2 with `--spec v2`. With `--project <p>` the work scope narrows to one project.

| Persona card field | Source |
| :- | :- |
| `description` | IDENTITY.md body, then LOOK.md under `## Look` with its headings one level down |
| `system_prompt` | The IDENTITY section "Who she/he/they is/are", then VOICE.md |
| `personality` | SOUL.md body |
| `scenario` | With `--project`: the project readme summary and body |
| `first_mes`, `alternate_greetings` | `persona/examples/greetings.md`, one per `##` (headings inside fenced code do not count); text before the first `##` is left out |
| `mes_example` | `persona/examples/good.md`, prefixed `<START>` |
| `tags`, `creator`, `character_version` | `persona/soul.json` |
| `character_book` | MEMORY.md as a constant entry, then characters, locations, cultures, factions, eras, events, insights, and that project. Keys are the title and the aliases. Content is the summary and `## Key facts`; with no key facts or an empty section, it is the body without its `# ` headings and without an `Identifiers` or `Sources` section at any level (headings inside fenced code do not count) |

Version 3 adds `nickname` (from `identity.json`), `assets` (the default icon), `creation_date`, `modification_date`, `source`, `group_only_greetings` and `creator_notes_multilingual`.

The command builds the card once, warns when `first_mes` or `mes_example` is empty, and writes that same card. Only a V3 PNG builds a second card, the V2 one for `chara`.

The flag `--scenario <name>` sets `scenario` from the summary of that entry. The flag `--png` writes the avatar with the card in `tEXt` chunks: `chara` (V2 JSON, base64) always, and `ccv3` for V3 cards, replacing earlier ones.

The `soulspec` export writes `soul.json`, `SOUL.md`, `IDENTITY.md` (LOOK appended), `STYLE.md` (from VOICE), `MEMORY.md` and `examples/`. It warns when the license is outside the allowlist in `export.rs`.

The `skill` export writes a `SKILL.md` that loads the identity with `owo context` and lists the read and write commands.

## Sync

A host reports a session to owo with `sync start` or `sync push`, and owo makes an ingest run due once enough new user turns came in. The ingest agent ends each run with `sync done`.

Session data and slices live in the identity folder; see [[formats#Identity layout]].

The command `sync start` parses the user and assistant text of a transcript, reads the sync cursor in `sessions/<session_id>.json`, and counts the new user turns. A run is due when they reach the run size: `--every`, else `sync_every` from the config, else 6. With `--now`, any new turn makes a run due. The MCP `every` argument works the same way.

When a run is due, it writes the slice, with two earlier user turns as overlap, to `sources/<date>_<session_id>_<from>-<until>.md`, and the ingest prompt to `sessions/<session_id>.prompt.md`. The `slice` and `prompt` paths in the reply start at the identity folder.

A transcript with no user or assistant turns for its format fails. While a run is pending, a `sync start` that is not due names its prompt. The flag `--project` must name an existing project.

The command `sync done` moves the sync cursor forward, and `--until` may not pass the turn count that the last `sync start` read.

The ingest prompt starts with "Use owo ingest", which points the agent at the ingest path of the owo skill. Its last step is the `owo sync done` command of the run, so the prompt is the whole task of an ingest agent. It names the absolute identity folder; how it names the interface is in [[decisions#The ingest prompt names its interface]].

The command `sync push` is for a session with no transcript on the machine of owo, such as the session of a remote host over MCP. It takes a JSON array of `{id, role, text}` turns (stdin when `--turns` is left out), stores those whose id is new in `sessions/<session_id>.turns.jsonl`, then runs the logic of `sync start` on that file.

A turn id is the host's own id for that turn: a number, or a string with no control characters. One bad turn fails the push and stores nothing. The turns file is rewritten through a temporary file, and a cut-off last line from an older write is dropped. A session that syncs a local file refuses pushes, and `sync start` refuses a session that stores pushed turns.

The reply of a push adds `added`, and `slice_text` and `prompt_text` whenever the session has a pending run: in the push that makes the run, and in each later push until `sync done`. A push of no turns gives the two texts again. The MCP tool `sync_push` takes `turns` as a JSON array.

Pushed turns are stored in push order, not conversation order, and the sync cursor counts by position. A turn the host sends after later turns lands at the end; a turn the host never sends is lost with no signal.

The command `sync due` lists the sessions with a pending run: the identity, the session id, the prompt path from the identity folder, and the turns `from` to `until`. Its text prints one line per session, `<session_id> <from>-<until> <identity>/<prompt>`.

With `-i` (or the MCP `identity` argument) it reads the sync cursors of that identity, and without it those of every identity. An identity from the environment or the config does not narrow it; the `-i` of `owo mcp`, such as the one the ACP proxy passes, does. See [[decisions#Working project versus project filter]].

The readers keep the id of each turn (`id` in jsonl, `uuid` in claude-jsonl, `id` in opencode-json), and a slice heading shows it after the turn number, for example `## 380 user (3533)`.
