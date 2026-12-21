# Decisions

Narrow decisions with their reasons and the behavior they cause. The general decisions are the ADRs in `lat.md/adr/`; a section links its ADR instead of repeating it.

## Path decides kind

The kind of an entry comes from its path, and the frontmatter `type` must agree, so `add`, lint and `index` share one source of truth. See [ADR-0001](adr/0001-identity-is-plain-markdown-files.md).

Both directions of the map live in `identity.rs`; see [[architecture#Loading an identity]].

## Stamp touches frontmatter

The command `owo stamp` moves the stamp of a file only when its hash changes. Then it sets `updated:` in the frontmatter of that entry to the local day and hashes the file again.

The local day is the one `owo add` uses. A changed persona file bumps the minor version in `persona/soul.json`. A new identity gets `reflection.memory_hash` at creation, so it lints with no memory warning.

## Identifier check is literal

Identifier values match as exact substrings across every file. The check is simple and predictable; the cost is that values under 3 characters are skipped.

## Search is in-crate BM25

Search ranks with BM25 in `search.rs`, rebuilt on each call; [ADR-0002](adr/0002-small-dependency-set.md) says why there is no crate and no cache.

Title and aliases count three times, the summary twice, the body once. A query equal to a title or alias ranks that entry first. Each hit reports the body line with the most query terms (top-level headings skipped), else the best frontmatter line.

## Project wiki path is always emitted

The project wiki path is for the agent to follow, so `owo context` prints it even when the path is missing, with a warning. A wrong path then shows up at load time.

## Persona prints persona files without the load set

An agent loads the identity once per thread with `owo context`. When it needs one persona file later, such as LOOK for an image, `owo persona --look` prints that file alone.

With no flag, `owo persona` prints IDENTITY and SOUL, the two files that say who the identity is.

The flag for IDENTITY is `--id`, not `--identity`. The global `-i/--identity` flag and the MCP `identity` argument already name the selected identity, and clap cannot give one command two `--identity` flags.

## Examples are built with owo

The examples `examples/nicole` and `examples/reviewer` were made with `owo new` and `owo add`, filled by hand, indexed and stamped, with a first reflection recorded.

The test `crates/owo-cli/tests/examples.rs` checks that they stay lint clean and current.

## Changes read Git, else stamps

In a repo, `owo changes` reads `git log --name-status` for the identity folder and lists uncommitted paths apart. Outside a repo, it groups the `updated` stamps of the state files by local day, so it always answers.

Each Git call leaves out `sources/` and `sessions/`; see [[decisions#Sources and sessions live in the identity folder]].

Outside a repo, `--since` takes only a `YYYY-MM-DD` day and exits 1 on anything else. In a repo it takes what `git log --since` accepts, and a plain day starts at its midnight. Git reads a day only from 1970 to 2099: a day before 1970-01-02 lists every commit, a day from 2100 lists none, and owo passes neither to Git.

With `lint --changed`, lint keeps the diagnostics whose path is uncommitted in Git or drifts from its stamp. Outside Git, files stamped today count too, so a session that ends with `stamp` still checks its own edits. The full lint still runs; only the report is filtered.

## Reflection window uses two cursors

Stamps track edits, and story dates track the life. A file counts as changed when its stamp is newer than `last_reflected`, and a dated entry counts as new when its story date is after `reflected_through`.

The dated entries are daily logs, events and journal entries. The command `owo reflect done` sets `reflected_through` to the newest date among them, not today, because story time can run behind or ahead of real time.

## Lint reuses find

The wikilink rules and the orphan check of lint call `find::raw_wikilinks` and `find::orphans`, so `owo links --orphans` and the `orphans` rule always agree.

## Skills live in the repo

The folder `docs/skills/owo/` holds the one owo skill. Its short entry file `SKILL.md` sends the agent to the path for its task in `references/`: `embody.md`, `create.md`, `ingest.md` or `reflect.md`.

One skill with paths loads one description into the host and keeps the shared rules beside the paths that use them. Every path that writes follows `references/rules.md` and calls owo for each deterministic step. The entry file holds the checkpoint under its own heading, so every path names it.

The file `references/glossary.md` is a relative symlink to the glossary, so a person who copies the skill folder gets the terms with it; a copy needs `cp -rL`.

The binary embeds the skill files and the glossary in `guide.rs`, and `owo guide` and the MCP `guide` tool print them. An agent that reaches owo only through MCP can then read the rules of its task, in the text of the same build.

## Sync counts user turns

Turn indexes are positions in the parsed transcript, which holds only user and assistant text. The sync cursor stores the index that the last good ingest reached, so the next `sync start` retries a failed run.

With `now`, any new user or assistant turn makes a run due. Turns that a pending run already covers do not count as new. A blank transcript fails `sync start`; an empty `sync push` still checks for a pending run.

While a run is pending, new user turns count from its end, so the turns after it do not start it again; the next slice still starts at the sync cursor.

Each `sync start` and `sync done` holds `sessions/<session_id>.lock` while it touches the sync cursor. A lock older than a minute is taken over.

## Migrate is mechanical

The command `owo migrate v1` only moves files and fills frontmatter; it prints the judgment work as a checklist.

It builds a fresh identity with `owo new` and copies the persona files. STYLE becomes VOICE, and `crates/owo-cli/tests/migrate.rs` checks that VOICE holds the v1 STYLE text, because `owo new` makes a VOICE of its own. It adds missing frontmatter fields to world files: a body `## Sources` section joins `sources`, and its links become the `evidence` of an insight. It splits `conflicts.md` by `##`, copies `sources/`, then indexes and stamps. It reports the files with no home.

Migrate never overwrites. A file whose target exists is reported as skipped, files under `sources/` included. A file whose frontmatter does not parse is skipped and not written. When migrate fails partway, it removes the identity folder it made, so a rerun starts clean.

It drops the v1 `index.md` files, because owo generates its own. A status outside canon, disputed and superseded becomes canon. An event file named only by a date takes its slug from its title.

A daily log is named `<date>_<slug>.md`, with the slug of its frontmatter title, else its first heading, else the rest of the v1 file name or the date. A second v1 file for a day that already has a daily log is skipped.

A v1 location folder becomes `life/locations/<slug>/`. Its `overview.md`, `index.md`, `README.md` or same-named file is the overview, and every other file is a location detail whose `parent` links the overview. A loose `<x>.md` becomes an overview. The world folders `cultures`, `factions`, `eras`, `history/eras` and `threads` map to their life folders.

## Working project versus project filter

The working project resolves from `--project`, then `OWO_PROJECT`, and `context`, `add project-note`, `state` and `sync` use it. A project that is not found fails only those calls.

The commands `search` and `export persona-card` narrow to a project only with an explicit `--project` flag. A filter hides results, so it comes from the command line and never from the environment. Inside a project checkout, `owo search` still finds life and persona entries, and `owo export persona-card` still exports the whole identity.

The command `sync due` follows the same rule for the identity: it narrows to one identity only with `-i` or the MCP `identity`. A sync cursor sits in the `sessions/` folder of its identity, so it needs no identity field.

## Options are declared once in the core

Each request type declares its fields once, and the CLI flags and the MCP parameters follow from them; [ADR-0005](adr/0005-typed-library-api.md) says why.

Switch arguments accept only JSON booleans. A string such as `"true"` is a usage error, so a malformed `dryRun` cannot cause writes.

The `Reader` method of a read sets the type of its field, such as a day for `Reader::day`, a switch for `Reader::flag` and a JSON array for `Reader::json`. The method `Reader::words` also makes its field positional, and `Field::positional` marks the other positionals.

A field name of two words is camelCase, which is also its MCP parameter name. The CLI writes its flag in kebab-case: the field `dryRun` is the flag `--dry-run`.

A path argument need not be UTF-8. The CLI hands the core the path as it got it (`Args::with_path`), and each typed function that takes a path turns it into UTF-8 text, with U+FFFD for each bad run of bytes, before it reads or writes. Every caller then reaches the same file for the same argument.

## MCP calls the library

The MCP server is `owo_core::mcp`, a newline-delimited JSON-RPC loop with no MCP crate. Each tool is an operation of `operations()`, run in process. See [ADR-0005](adr/0005-typed-library-api.md).

The caller builds `Env` once and gives it to the server, with the server's own selection as a `Select`. The `identity` and `project` arguments of a call replace those two. The function `mcp::reply` answers one message. The function `serve` runs it on a reader and a writer, and `serve_http` runs it on a listener.

The server refuses an unknown argument, a missing required one, a value outside a fixed list, and a value that is not an integer or a `YYYY-MM-DD` day, with its own text and no envelope. A broken field rule, such as days outside 0 to 36500 or `png` without `out`, is the usage error of the typed call, as the library text in a fail envelope. Either error sets `isError`.

Arguments are lenient where JSON clients differ. A string argument takes a number or a boolean as its text, and an integer argument takes a string of digits. A single-value argument also takes an array of one value; an array of more is an error that names the type of the field. A positional of several words is a string, or an array of words joined with spaces. A JSON field, such as `turns`, reaches the request as its JSON text.

Most tools return the envelope. The tools `context`, `show`, `persona` and `guide` return text, which is what an agent reads, then the warning lines, and on failure the line `owo: <error>`. Error text is the plain core text, with no `owo` command to run.

A failed call or an envelope with `ok` false sets `isError`, and an unknown tool name gets a -32602 error. The `initialize` request answers the protocol version of the client when the server speaks it (2025-06-18, 2025-03-26, 2024-11-05), else 2025-06-18. A line that is not UTF-8 JSON gets a -32700 error, and the server goes on.

Each tool call runs inside `std::panic::catch_unwind`. A panic gives an `isError` result `owo panicked: <message>`, and the server answers the next request.

A tool call runs in the server process, so `owo mcp` keeps its own close-on-exec copies of stdin and stdout for the protocol and points the process stdin at `/dev/null` and stdout at stderr. A tool path such as `/dev/stdout` then cannot reach the protocol, though `/dev/fd/5` still can. A tool argument other than `turns` with a NUL character gives an `isError` result, as a command line cannot hold one.

The `--remote` mode is a small HTTP/1.1 loop over `std::net` that serves one request at a time. It has no authentication, so whoever reaches the URL can read and write the identity.

- Routes: `POST /mcp` with a JSON reply, 202 for notifications, 405 for other methods.
- Web pages stay out: 403 for a request with an `Origin` header, 415 for a POST without `Content-Type: application/json`, 411 for a POST without `Content-Length` or with any `Transfer-Encoding`.
- Limits: 30 seconds for a request to arrive and 30 for its reply to leave, 16KB of headers (431), 8MB of body (413).
- A refused body that it did not read is discarded after the reply, so the client sees the status. The discard stops after 200ms of silence or 2 seconds in all, so an idle client cannot hold the server.

## ACP proxy passes lines through

The ACP proxy is `owo_core::acp`, a newline-delimited JSON-RPC proxy on `std` threads, with no ACP crate. It copies lines both ways and changes only the lines that carry the identity.

The function `Proxy::run` takes four streams: client input, client output, agent input and agent output. One thread copies client input to the agent, the calling thread copies agent output to the client, and a third thread stores turns, so a push never delays a line.

When client input ends, the proxy closes agent input. When agent output ends, or a write to the client fails, the proxy stores the turns of the open prompts and returns, with the error in the second case. Warning lines go to the writer given to `Proxy::new`, and a failed push or context read is one warning line.

For `owo acp`, the binary starts the agent with its stderr inherited, passes the process streams, and exits with the code of the agent. When the client closed its stdout, the binary stops the agent and exits with an I/O error. It ignores SIGPIPE, so an agent that closes its stdin early does not kill it.

The proxy speaks version 1 and version 2 of ACP, and the answer of the agent to `initialize` picks the one; see [[decisions#ACP proxy passes lines through#Version 2 of ACP]].

A line the proxy does not change is written as the bytes it read, in order, also when it is not JSON or names an unknown method. A line it changes is parsed and written again as one JSON line. A line the JSON parser refuses, such as one with a lone surrogate escape, passes unchanged and is not read for turns.

At start the proxy resolves an identity from `-i`, `OWO_IDENTITY` or the config, loads it, checks the project, and lists the identities. With no identity in the identities dir, it changes and stores nothing. An identity with no folder, or a project that is not found, is a config error before the agent starts.

### Version 2 of ACP

The connection is on version 2 when the result of `initialize` has a `protocolVersion` of 2 or more and the `info` field. Some agents answer 2 with the shapes of version 1, and those have no `info`. T3 Code uses the same test.

The proxy never changes the version. On version 2 it writes these shapes:

| What | Version 1 | Version 2 |
| :- | :- | :- |
| The owo MCP server | No `type` | `"type": "stdio"` |
| The picker | `id` | `configId` |
| The `owo` command | No `type` | `"type": "command"`, and `"type": "text"` in `input` |
| The commands of a session | `available_commands_update` | Also `availableCommands` in the setup response |
| A replay | `session/load` | `session/resume` with `replayFrom` |

Version 2 has no `modes`, so each session gets the picker.

The agent answers `session/prompt` when it takes the prompt, and the result is the `messageId` of the user message. The work ends with a `state_update` of `idle`. The struct `Transcript` in `acp/v2.rs` records a session from these updates; see [[decisions#ACP proxy passes lines through#Turns]].

### Identity of a session

Each session has its own identity. It starts as the identity resolved at start, or none; with none the proxy injects and stores nothing for that session.

The client switches it with a session config option or the `/owo` command, and the proxy answers both itself, without the agent. A pick of the current identity changes nothing. Both threads write to the client through one lock, so each line is whole and the lines of the agent keep their order.

The picker is a `select` config option `{"id": "identity", "name": "Identity", "category": "_owo", ...}`, with the values `_none` and the slug of each identity, named with the identity name.

The proxy adds the picker after the options of the agent in `configOptions` of each response to `session/new`, `session/load` and `session/resume`, of each forwarded `session/set_config_option` result, and of each `config_option_update`. It creates the array when there is none. A response with the older `modes` field and no `configOptions` gets no picker, because a client that gets `configOptions` hides `modes`.

The proxy keeps the last option list of the agent for each session. A `session/set_config_option` with `configId` `identity` does not reach the agent: the proxy answers with that list and the picker with the new value. A value that is not `_none` or a slug gets a -32602 error and changes nothing. A set of another option passes unchanged.

### The /owo command

The `/owo` command is for clients with no UI for config options. The proxy adds it to each `available_commands_update` and answers it without the agent.

The command is `{"name": "owo", "description": "Switch the owo identity of this session", "input": {"hint": "identity"}}`. The proxy keeps the last command list of the agent for each session. Right after the response to `session/new`, `session/load` or `session/resume`, it sends its own `available_commands_update` with that list and `owo`.

A `session/prompt` whose first text block is `/owo`, alone or with an argument, does not reach the agent and is not stored. With `/owo <slug>` or `/owo none` the proxy switches the identity; with `/owo` alone or an unknown name it switches nothing.

The answer is one `agent_message_chunk` that names the new identity, or the current one and the names to choose from. When the identity changed, a `config_option_update` with the full list follows. The response ends with `stopReason` `end_turn`.

On version 2 the proxy gives the prompt its whole lifecycle, because a client waits for `idle`: the response with a `messageId`, the `user_message`, `running`, the answer, and `idle`. While the agent works, the proxy leaves out both states, because the agent still reports its own `idle`.

### How the agent gets the identity

The proxy gives the agent the identity in one of two ways: an MCP server named `owo` by default, or the context text in the prompt with `inject`.

By default the proxy adds the server to `mcpServers` of `session/new`, `session/load` and `session/resume`. A request that already has a server named `owo` keeps only that one. The caller gives the command line in `Options::mcp_server`, so the core knows no binary name or flag.

For `owo acp` the command is the path of its own binary, or `owo` when the path is unknown. The arguments are `mcp -D <owo-dir> -R <identities-dir>` with absolute paths, then `-c <config>` only for a config selected by flag or variable, `--project` when selected and `-i` when resolved at start. A default config stays implicit, so a missing default config is still valid, and the agent may start the server from another folder.

The identity block, the text the proxy puts first in a prompt, tells the agent to load the identity with the `context` tool of that server, with `identity` set to the identity of the session. It is in an `<owo_identity>` element, so a replayed prompt can leave it out of the user turn. The identity can change after the agent started the server, so the argument is always set.

With `inject` (the flag `--inject`), the proxy adds no server, and the identity block holds the text of `owo -i <identity> context`, read when a prompt gets the block. When that read fails, the proxy writes one warning line and injects nothing. With `inject` and no identity in the identities dir, `Proxy::new` returns a usage error.

The block goes first in the first `session/prompt` of a session from `session/new` that has an identity, and in the first prompt after a switch to another identity. A switch to none injects nothing, and the stored user turn leaves the block out. When the agent answers a prompt that carried the block with an error, the next prompt carries it. On version 2 this is also so when the work ends with the `stopReason` `error`. A loaded or resumed session gets no block until a switch.

The proxy does not use the ACP `systemPrompt` field: the spec made it stable on 2026-11-06, and agents do not advertise it yet. A `systemPrompt` of the client passes unchanged.

### Turns

The proxy takes turns from the typed text of each prompt and the text chunks of the agent, and stores them with `SessionSync::push` when the prompt ends.

The user turn is the text blocks of `session/prompt`, joined with a newline. A client such as T3 Code adds its own instructions as XML-like elements, so the proxy takes the content of a `<user_request>` element as the typed text, and leaves out a block made only of elements whose names hold an underscore, such as `<runtime_info>`. The `/owo` command is read from the typed text too.

Assistant turns come from `agent_message_chunk` updates with text. Chunks with the same `messageId` are one turn, and chunks with no `messageId` are one turn until another update, such as a tool call, comes between them. Other updates, `user_message_chunk` among them, are ignored. A session can have more than one open request, so an update belongs to the oldest open one.

The proxy stores the turns of a prompt at the response to its `session/prompt`, and replayed turns at the response to `session/load`. It stores them for the identity the session had when the request was sent, with `<sessionId>.<identity>` as the session, so two identities never share a turns file. When the agent exits, it stores the turns of the open prompts.

On version 2 the turns are the messages of the session, in the order they appear, and the proxy stores them at `idle`, at `replay_complete`, or when the agent exits:

- An update with the whole `content` replaces the text of its message, and a chunk adds to it.
- The text of a user turn is the typed text of the request, matched by the `messageId` of the response. In a replay it is the typed text of the message.
- A prompt the agent refuses is not stored, because the agent did not take it.
- A message belongs to the identity of the prompt it follows. Work that the agent starts itself, such as a follow-up to a background task, belongs to the current identity.
- An `idle` that ends no work stores nothing, because agents repeat it.
- Only sessions that the client opened are read, so the child sessions of subagents are not stored.

A replay has the whole session, and T3 Code asks for one each time it opens a thread again. So the proxy leaves out each replayed turn that the session stored under another identity.

A failed push is one warning line. A `sessionId` outside the letters, digits, `-`, `_` and `.` that `sync push` takes fails each push this way. The proxy gives `sync push` the default run size, so a due push writes the slice and the prompt. A host finds the pending runs with `owo sync due`; with `auto_ingest` the proxy runs them, see [[decisions#ACP proxy runs the ingest in the background]].

The id of an assistant turn is its `messageId`. ACP gives `session/prompt` no message id, so the id of a user turn is the first agent `messageId` of that prompt plus `.user`. A live turn with no such id gets an id from the clock, so it is stored once. A replayed chunk with no `messageId` is not stored, because it cannot be told from a stored one, and a replayed turn with a stored id adds nothing.

On version 2 the id of a user turn is its own `messageId` plus `.user`. The spec keeps that id in a replay, and it makes ids unique only among the messages of one role, so the suffix stays.

## ACP proxy runs the ingest in the background

With `auto_ingest` on (see [[formats#Config resolution]]), the proxy starts an ingest agent for each due or pending run, one at a time, and does not wait for it.

The agent gets the text of the ingest prompt of its run as the last argument of the ingest command. It runs in the identities dir, with its standard streams on the null device, so nothing of it reaches the client or the session. The prompt is the whole task and ends with the `owo sync done` of the run, so the proxy never calls `sync done` itself.

A start that fails, or an agent that exits with an error, is one warning line. An agent that exits with any code while its run is still pending is one warning line too, which names the session and `<identity>/<prompt>`. An ingest command that cannot edit the identity or run `owo`, such as a bare `claude -p`, exits 0 this way. A failed check of the pending runs after the agent exits is a warning line of its own.

A dry run starts no ingest agent, because the agent edits the identity.

While one agent runs, a push starts no other. The run of that push stays pending, so a later push of the session starts it. A run whose agent ended without `sync done` stays pending too, and the next push starts it again.

The command is `ingest_command` from the config. Without it, the function `ingest_command_for` in `acp.rs` picks one by the name of an argument of the ACP agent command, without its folder and its `@version`, so a path and an `npx` package name work too.

| Agent command | Ingest command |
| :- | :- |
| `claude-agent-acp`, `claude-code-acp` | `claude --permission-mode acceptEdits --allowedTools Bash(owo:*) -p` |
| `codex-acp` | `codex exec --sandbox workspace-write --skip-git-repo-check` |
| `opencode` (as in `opencode acp`) | `opencode run` |

The flags give the agent only what an ingest needs with no person to answer prompts: edits in the identities dir, where it runs, and `owo` commands. With `auto_ingest` on, an agent command outside the table and no `ingest_command` is a config error (`Fault::NoIngestCommand`) before the agent starts.

## Writes are all or nothing

Every file write goes through `write::Writes`, and each command commits its files as one set; [ADR-0006](adr/0006-every-write-is-all-or-nothing.md) says why and how.

The temporary file `<name>.tmp` is made new, so an existing file or symlink of that name fails the write and stays. The new file takes the mode of the file it replaces. Error text names the file, not its temporary file.

A file the caller cannot write is refused before any write, and a file the caller cannot read fails as a read. A file in a read-only folder cannot be replaced. A symlink whose file is missing is an error, so no rename replaces the link.

Each of these commands commits one set: the command `index` its stale files, `stamp` its touched entries with the three `state.json` files and `persona/soul.json`, `sync start` the slice, the prompt and the sync cursor, `sync push` the stored turns with those three, and `export soulspec` the whole package. The project readme of `owo add project-readme` and its `notes/` folder are one set.

The command `new` writes its template files, then its indexes, then its state files, and removes the identity folder when a later step fails. The sync lock removes the `sessions/` folder it made when the folder is empty again. Migrate writes each file this way and keeps its own cleanup.

## Dry run keeps writes in memory

A dry run is one switch in the write layer that keeps the targets of each commit in a list per thread; [ADR-0007](adr/0007-a-dry-run-keeps-writes-in-memory.md) says why and how.

At the end, `write::dry_run` turns the kept targets into the list of paths. For each target in commit order, it adds the folders that are not on disk, top first, then the file. It uses `Target::path`, the path the write would use, not the shown path of the error text.

With `acp::Options::dry_run`, the ACP proxy runs the whole loop of its push thread inside one `write::dry_run`, and `sync push` reads its turns file with `write::read`. Each push then sees what the earlier pushes kept. When the loop ends, the proxy writes the paths as lines to its warnings writer.

## One owo dir, and no local config

owo finds one owo dir, then the global config in it, then the identities dir and the templates dir; see [[formats#Config resolution]] and [ADR-0008](adr/0008-one-owo-dir-and-whole-identity-folders.md).

The config is found before the folders it sets, so `identities_dir` in it works. A path in the config starts at the folder of the config file, so the config and the folders beside it move together. The config holds the settings of one machine, such as the ingest command and the run size, so it is not inside the identities dir, which people copy and commit.

The type `FileConfig` in `config.rs` refuses a key it does not know, so a config of an older layout fails with the name of the key instead of reading as empty.

The library needs the owo dir even when a caller gives the identities dir, because the templates dir defaults to a folder in it. A caller with no home folder sets `Env::owo_dir`.

## Sources and sessions live in the identity folder

Each identity folder holds its raw material in `sources/` and its sync data in `sessions/`, so a copy of the folder is the whole identity; see [ADR-0008](adr/0008-one-owo-dir-and-whole-identity-folders.md).

No file in the two folders is an entry, though slices and ingest prompts are Markdown. So one list, `identity::NOT_ENTRIES`, names both folders, and two places read it. The function `Identity::load` skips them and drops the files a dry run kept under them. The function `git::run_on_entries` excludes them from each Git call that lists files: the log of `owo changes` and the two calls of `git::dirty`.

Then `changes`, `lint --changed`, `search`, `resolve` and the lint rules never see a slice or a session file, with a `.gitignore` or without one.

The session data are working files of one machine: locks, sync cursors, ingest prompts and pushed turns. The command `owo new` writes a `.gitignore` with the line `sessions/`, and the `tree` rule warns when the `.gitignore` of the identity folder lacks it. The rule reads that one file and calls no Git, so lint answers the same in a repo and outside one. The folder `sources/` is committed, because entries cite it.

## The ingest prompt names its interface

An ingest must act on the identity that holds the sync cursor of its run. An agent may reach owo both through the CLI and through an MCP server that serves other identities.

So the prompt tells the agent to use the interface that gave it the run, and no other owo server or connector. The text is in `sync::run`.

- A local host has owo and the identities dir on its machine. Its ingest agent reads the prompt from the file and prefixes each command with `owo --identities-dir <dir> -i <slug>`, so a config or a variable of its shell cannot point it at another identity.
- A remote host reaches owo only through an MCP server. Its agent gets the prompt as `prompt_text` in a `sync_push` result and calls the tools of that server with `identity` set. The paths in the prompt are paths on the server, so the agent runs none of its commands.

For a remote host every step works through MCP alone. The reply of `sync_push` has `slice_text` and `prompt_text` whenever the session has a pending run, so an agent that starts later can still do the ingest. The `guide` tool gives the skill text that the prompt points at; see [[decisions#Skills live in the repo]].

The test `crates/owo-cli/tests/mcp.rs` runs one sync run from push to done over the MCP server only.
