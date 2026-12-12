# Model

What an identity is, how it changes over time, and how hosts use it.

## Identity

An identity is a folder of Markdown and JSON that any agent host can load. It has three scopes.

- The `persona/` scope is who the identity is. It changes slowly, only through a reflection, with evidence.
- The `life/` scope is what the identity has lived and knows, from its own perspective, in one world. Every person, the user included, is a character.
- The `work/` scope is its professional side: a profile, and its own experience of each project. Facts about a project itself stay in the project wiki.

One identity works across many projects. The layout is in [[formats#Identity layout]].

## Principles

These rules shape every format and command.

- Each fact has one home, and other files link to it. The table of homes is in `docs/skills/owo/references/rules.md`.
- People and agents write the authored files. Only owo writes the rest: generated files, state files, the current state and exports.
- The CLI does the mechanics: create, validate, index, search, resolve, stamp, slice transcripts, export. Agents decide what is durable, write prose and compile MEMORY.
- Maintenance runs when a person, a host hook or an agent asks for it. Every maintenance command is safe to run at any time.
- Every command has text output for people and `--json` output for agents.

## Lifecycle

An identity is created once, then grows through sessions, ingest and reflection.

1. Create: `owo new`, then the create path of the owo skill fills the persona files, the work profile and characters when they apply, and a first MEMORY. It ends with `owo reflect done`, which records the first MEMORY hash.
2. Session: the host loads `owo context` (see [[cli#Context]]). The agent embodies the identity and reads more with `resolve`, `show`, `search` and `links`. It writes only when the user asks, because sync and ingest record the session.
3. Ingest: the ingest path of the owo skill turns raw material, such as a slice, into entries that cite it. See [[cli#Sync]].
4. Reflection: when `owo state` shows a reflection is due, the reflect path reads the digest of `owo reflect` (see [[cli#Reflect]]), writes insights, recompiles MEMORY and closes threads. It changes a persona file only past the evidence threshold, and records each change with `owo persona change`.

Conflicts between pieces of raw material become entries in `life/conflicts/`. The rules of the owo skill say how they open and resolve.

## Integration

A host needs two hooks: one loads `owo context` into the prompt, and one calls `owo sync` after a turn. A local host runs owo commands; a remote host calls MCP tools.

- A local host with a transcript calls `owo sync start` after each turn, and starts an ingest agent in the background with the ingest prompt when a run is due. For Claude Code this is a `Stop` hook with `--format claude-jsonl`, and a `SessionStart` hook or the exported skill wraps `owo context`.
- A local host with no transcript file calls `owo sync push` with its recent turns.
- A remote host, such as a hosted chat, calls the `sync_push` tool. When the result has `prompt_text`, its agent does that ingest with the tools of the same server, and reads the skill with the `guide` tool; see [[decisions#The ingest prompt names its interface]].
- MCP hosts run `owo mcp`; see [[decisions#MCP calls the library]].
- ACP clients run the agent through `owo acp`, which gives the agent the identity and stores the turns; see [[decisions#ACP proxy passes lines through]].
- Hosts that load skills use `docs/skills/owo/` or the wrapper from `owo export skill`.
- Hosts that read Character Card V2 or V3, or SoulSpec, take `owo export`; see [[cli#Export]].
