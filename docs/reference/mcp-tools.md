---
title: MCP tools
description: Every tool of the owo MCP server, with its arguments and what it returns.
---

The server that `owo mcp` starts has one tool for each owo command. The name of a tool is the name of the command, with `_` between the words: `owo sync push` is the tool `sync_push`. To add the server to an app, see [MCP apps](../connect/mcp.md).

Every tool also takes `identity` and `project`. They replace the values that the server started with.

## Tools

An argument with a star is required.

| Tool | Arguments | Command |
| --- | --- | --- |
| `context` | `voice`, `look`, `with`, `notes`, `format` | [owo context](cli.md#owo-context) |
| `state` | `days` | [owo state](cli.md#owo-state) |
| `persona` | `id`, `soul`, `voice`, `look`, `memory` | [owo persona](cli.md#owo-persona) |
| `search` | `query`, `scope`, `kind`, `since`, `limit` | [owo search](cli.md#owo-search) |
| `show` | `name`, `section` | [owo show](cli.md#owo-show) |
| `resolve` | `name`*, `kind` | [owo resolve](cli.md#owo-resolve) |
| `links` | `name`, `in`, `out`, `orphans` | [owo links](cli.md#owo-links) |
| `changes` | `since`, `days` | [owo changes](cli.md#owo-changes) |
| `add` | `type`*, `title`, `date`, `parent`, `alias`, `wiki`, `dryRun` | [owo add](cli.md#owo-add) |
| `write` | `path`*, `content`, `dryRun` | [owo write](cli.md#owo-write) |
| `stamp` | `check`, `dryRun` | [owo stamp](cli.md#owo-stamp) |
| `index` | `check`, `dryRun` | [owo index](cli.md#owo-index) |
| `lint` | `rule`, `changed` | [owo lint](cli.md#owo-lint) |
| `reflect` | | [owo reflect](cli.md#owo-reflect) |
| `reflect_done` | `through`, `dryRun` | [owo reflect done](cli.md#owo-reflect-done) |
| `persona_change` | `file`*, `change`*, `evidence`, `dryRun` | [owo persona change](cli.md#owo-persona-change) |
| `persona_changelog` | `file` | [owo persona changelog](cli.md#owo-persona-changelog) |
| `sync_start` | `session`*, `transcript`*, `format`, `now`, `every`, `dryRun` | [owo sync start](cli.md#owo-sync-start) |
| `sync_push` | `session`*, `turns`, `now`, `every`, `dryRun` | [owo sync push](cli.md#owo-sync-push) |
| `sync_done` | `session`*, `until`*, `dryRun` | [owo sync done](cli.md#owo-sync-done) |
| `sync_due` | | [owo sync due](cli.md#owo-sync-due) |
| `export_persona_card` | `png`, `scenario`, `spec`, `out`, `dryRun` | [owo export persona-card](cli.md#owo-export-persona-card) |
| `export_skill` | `out`*, `dryRun` | [owo export skill](cli.md#owo-export-skill) |
| `export_soulspec` | `out`*, `dryRun` | [owo export soulspec](cli.md#owo-export-soulspec) |
| `new` | `name`*, `slug`, `dryRun` | [owo new](cli.md#owo-new) |
| `list` | | [owo list](cli.md#owo-list) |
| `config` | | [owo config](cli.md#owo-config) |
| `guide` | `path` | [owo guide](cli.md#owo-guide) |
| `templates`, `templates_list` | | [owo templates list](cli.md#owo-templates-list) |
| `templates_show` | `name`* | [owo templates show](cli.md#owo-templates-show) |
| `slug` | `text` | [owo slug](cli.md#owo-slug) |
| `migrate_v1` | `path`*, `out`*, `dryRun` | [owo migrate v1](cli.md#owo-migrate-v1) |

The commands `owo mcp` and `owo acp` are not tools.

## Results

The tools `context`, `show`, `persona` and `guide` return text. Every other tool returns the [JSON output](cli.md#json-output) of its command. When a call fails, the result has `isError` set to `true`.

## The messages of sync_push

The argument `turns` is an array of messages:

```json
{
  "session": "chat-42",
  "turns": [
    { "id": "101", "role": "user", "text": "Hey" },
    { "id": "102", "role": "assistant", "text": "Hi" }
  ]
}
```

While a run waits, each result also has two texts. The field `slice_text` is the part of the chat, and `prompt_text` is the task. The agent does the task with the tools of the same server and ends it with `sync_done`.

## Files and safety

The arguments `transcript`, `png`, `out` and the `path` of `migrate_v1` are paths on the computer that runs owo. A tool can read or write there with your rights, also outside the identities folder. Give the server only to agents that you trust. For the HTTP server, see [who can reach it](../connect/remote.mdx#who-can-reach-it).
