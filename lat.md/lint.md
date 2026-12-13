# Lint

The command `owo lint` checks one identity. Errors fail the run with exit 1; warnings and infos only report.

## Rules

Each rule has a code for `--rule`, and reports at the level in its row.

| Rule | Level | Checks |
| :- | :- | :- |
| `tree` | Error; warning for a `.gitignore` with no `sessions/` line | Required files and folders. The schema `owo/1` and the slug of `identity.json`. The required SoulSpec fields. Location folders: an `overview.md`, slug names, one level deep. Files outside the layout. Markdown that is not UTF-8, which owo reads with U+FFFD and `owo stamp` refuses until it is fixed. See [[decisions#Sources and sessions live in the identity folder]] |
| `schema` | Error; warning for an empty summary | Frontmatter per [[formats#Entry frontmatter]]. The fields `aliases` and `sources` are lists of strings: a missing field or a null fails, and an empty list passes. A second daily log with the same `date` is an error that names the first |
| `persona-plain` | Error | Persona files have no frontmatter |
| `links` | Error; warning for an ambiguous link or a missing section | Every wikilink in body and frontmatter resolves. The `wiki` rule owns `wiki:` links |
| `unique` | Error | Titles and aliases are unique across the identity |
| `identifiers` | Error | A value under an `## Identifiers` bullet (the text after the first colon, 3 or more characters) appears only in that section. An account handle of `identity.json` appears only there. Headings inside fenced code do not count |
| `journal` | Error | Only journal entries link into `life/journal/` |
| `supersede` | Error | A superseded entry has a `superseded_by` that resolves to one entry. An open conflict links each disputed entry |
| `generated` | Error | Generated files match what `owo index` writes |
| `memory-reflection` | Warning | The hash of MEMORY.md equals `reflection.memory_hash` |
| `state` | Warning | State files match the content hashes, as `owo stamp --check` reports. A state file that does not parse |
| `budget` | Warning | Persona word counts stay in the soft budgets: IDENTITY 800, SOUL 800, VOICE 1000, LOOK 600, MEMORY 1500. The manifest `identity.json` can override them |
| `dupes` | Warning | Authored files share no 12-word passage. The message quotes one shared passage |
| `orphans` | Warning | Each entry has an inbound wikilink. Daily logs, journal, project notes and persona files are exempt |
| `persona-evidence` | Warning | Each persona change cites two wikilinks that each resolve to one entry, or one event with `defining: true` |
| `reflection-due` | Info | The identity was never reflected, or `reflect_every_days` passed |
| `wiki` | Error for an unknown project or a malformed link; warning for a missing file or section | Links of the form `[[wiki:<p>:<path>#<Section>]]`. A project wiki that is not on disk is skipped, so an identity lints clean on a machine without the project |
