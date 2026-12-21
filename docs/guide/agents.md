---
description: How a coding agent gets the skills and the reference documents, from the binary and from this site.
---

# Coding agents

Orckales is made for a coding agent to drive. The binary holds the skills and the reference documents, so an agent reads the text of the release that it runs.

## Start an agent

Tell your agent to run this command:

```sh
cargo orckales skill
```

The command prints the entry skill, which sends the agent to the skill for its task.

| Skill | Use it |
| --- | --- |
| `explore` | In a first session in a repository, to find bugs and to propose an oracle. |
| `setup` | To finish setting the repository up for oracles. |
| `design` | To write or change an oracle, or to change production code that an oracle owns. |
| `review` | To review oracle work. |
| `evaluate-review` | When review findings arrive. |

A repository with no oracle starts with `explore`, then `setup`. Each later oracle or change uses `design`, then `review`, then `evaluate-review`.

## Keep the skills in a repository

The command `cargo orckales skill --write` writes a pointer to each skill under `.agents/skills`. With `--claude`, it writes them under `.claude/skills` too. A pointer is a short `SKILL.md` that tells the agent to run the command of that skill, so the text never goes stale when the tool is updated.

## What an agent can read

| Source | How |
| --- | --- |
| A skill | `cargo orckales skill <name>` |
| A reference document | `cargo orckales docs <name>` |
| Every skill or document as data | `cargo orckales skill --json` and `cargo orckales docs --json` |
| This site as an index | [llms.txt](https://orckales.wgw.lol/llms.txt) |
| A page of this site as Markdown | The URL of the page with `.md` at its end, or a request with the header `Accept: text/markdown` |

The gap check has one protocol for agents: fixed output lines, fixed exit codes, and one seed for the baseline and every mutant. The [gap check reference](../reference/gaps.md) documents it.
