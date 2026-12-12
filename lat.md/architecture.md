# Architecture

The library owo-core holds every operation; the binary crate owo-cli connects the process to it. This page holds the rules that cross modules. The source shows what each module does.

## Crate boundary

The core takes every input from its caller, so a program that links it controls all of them. See [ADR-0005](adr/0005-typed-library-api.md).

- The core parses no command line, prints nothing, has no exit codes, reads no environment variable and takes no process stream. The caller passes the environment in `Env` and the selection in `Select`.
- Two inputs still come from the process: the time zone of the local day, and the environment of the `git` child.
- A relative path in a request starts at `Env.cwd`. Results, sync cursors and error text show the path as the request gave it.
- Core text names fields, never a flag, a variable, a command or an exit code. The CLI words each `Fault` in its own terms, in the function `says` of `crates/owo-cli/src/output.rs`.
- Each typed function checks its request with `Request::check` first, so a broken rule is a usage error for every caller.
- The MCP server and the ACP proxy live in the core and call the typed API. A remote host reaches owo only through the MCP server, so text that a tool serves, such as the guide, lives in the core.
- A reader of state uses the copies that `Identity::load` read. A writer reads, changes and writes a fresh copy.

## One owner per job

Each shared job has one owner. Call the owner; a second copy drifts.

| Job | Owner |
| :- | :- |
| File writes, and reads of files that the same call may write | `write.rs`; see [[decisions#Writes are all or nothing]] |
| Name, entry template and life category of each kind | `KIND_ROWS` in `identity.rs`; the build fails when it leaves the order of `Kind` |
| Path to kind, and kind to path | `classify` and `Kind::rel` in `identity.rs`; a unit test checks that they agree |
| Slugs | `slug.rs` |
| A strict `YYYY-MM-DD` day | `state::parse_day` |
| The "does not resolve" error | `find::unresolved` |
| Leaving `sources/` and `sessions/` out of Git calls | `git::run_on_entries` |
| The line `owo: warning: <text>` | `output::warning_line`, for the CLI, the MCP server and the ACP proxy |
| The JSON envelope | `Outcome::envelope`, for `--json` and MCP |
| The options of an operation | Its request type in `request.rs`; see [[decisions#Options are declared once in the core]] |

## Binary

The binary builds its clap command from `operations()`, reads the environment into `Env`, runs the operation and prints the result. See [[cli#Output]].

- Each field is a flag or a positional. A capital letter in a field name becomes `-` and the small letter, so the field `dryRun` is the flag `--dry-run`.
- A two-word operation goes under the command of its first word, such as `reflect done`, else under a group command: `export`, `sync` or `migrate`.
- Help that names stdin, an exit code or another flag is the CLI's own.
- Every command keeps the default SIGPIPE handling, except `owo mcp` and `owo acp`, which ignore it.

## Tests

Tests that run the binary go in `crates/owo-cli/tests/`. Core tests go in `crates/owo-core/tests/` and use the typed API, with the MCP server and the ACP proxy on in-memory streams and no binary.

## Loading an identity

The function `Identity::load` reads the manifest and the three state files, then parses each `.md` file once, in file-name order. It skips `sources/` and `sessions/`.

The path decides the kind; see [[decisions#Path decides kind]]. A file outside the layout, an `_index.md` outside the generated places included, gets `Kind::Unknown`, which lint reports.

In a dry run, the kept `.md` files under the folder replace or join the walked ones; see [[decisions#Dry run keeps writes in memory]].

## Wikilink resolution

Wikilinks resolve through one lowercase key map that `Identity::load` builds from titles, aliases, file stems, identity-relative paths and persona file names.

The stem of an `overview.md` is its folder name. A lookup tries the lowercase target, then its slug. Generated files stay out of the map, so a wikilink always lands on an authored entry.

A name given to `find::resolve` may be a whole wikilink, with a section and a label, or a file path, absolute or relative to `Identity::cwd`. Links inside files resolve through the map alone, so lint gives the same result from any folder.
