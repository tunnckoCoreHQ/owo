---
title: Check rules
description: What owo lint looks for, how serious each finding is, and how to fix it.
---

The command `owo lint` checks an identity and prints one line for each finding:

```text
error[schema] life/events/x.md: frontmatter is missing
warning[orphans] life/events/the-cafe-night.md: zero inbound wikilinks
thea: 1 errors, 1 warnings
```

Each line has the level, the rule, the file and the reason. An error makes the command exit with code 1. A warning or an info does not. To run one rule only, use `--rule`, for example `owo lint --rule links`.

## Rules

| Rule | Level | What it finds | What to do |
| --- | --- | --- | --- |
| `tree` | Error | A missing file or folder, or a file in the wrong place | Move the file, or make the missing one |
| `schema` | Error | A missing or wrong field at the top of an entry. An empty `summary` is only a warning. | Fix the field |
| `persona-plain` | Error | A persona file with fields at the top | Remove the fields |
| `links` | Error | A link to an entry that does not exist. A missing section is only a warning. | Fix the name, or add the entry |
| `unique` | Error | Two entries with the same title or alias | Rename one |
| `identifiers` | Error | A private detail outside its place | Link to the person instead |
| `journal` | Error | A link into the journal from another kind of entry | Remove the link |
| `supersede` | Error | A replaced entry that does not say what replaced it, or a conflict that does not link the entry it affects | Fill the field, or add the link |
| `generated` | Error | A list or a timeline that is out of date | Run `owo index` |
| `wiki` | Error | A link to a project that does not exist. A missing file is only a warning. | Fix the link |
| `memory-reflection` | Warning | A `MEMORY.md` that changed outside a reflection | Run `owo reflect done` when the change is right |
| `state` | Warning | A change that is not recorded yet | Run `owo stamp` |
| `budget` | Warning | A persona file that is too long | Shorten it, or raise its budget |
| `dupes` | Warning | The same 12 words in two files | Keep the text in one file and link to it |
| `orphans` | Warning | An entry that nothing links to | Link to it from another entry |
| `persona-evidence` | Warning | A change to the persona with too few reasons | Name two entries, or one defining event |
| `reflection-due` | Info | A reflection that is due | See [Reflection](../guide/reflection.md) |

## Word budgets

An app loads the persona files in each chat, so long files cost space in every one.

| File | Words |
| --- | --- |
| `IDENTITY.md` | 800 |
| `SOUL.md` | 800 |
| `VOICE.md` | 1000 |
| `LOOK.md` | 600 |
| `MEMORY.md` | 1500 |
