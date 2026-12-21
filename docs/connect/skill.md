---
title: The skill for agents
description: Teach an agent to create an identity, be it, record into it and reflect, with the owo skill or owo guide.
---

A skill is a folder of instructions that an agent loads when it needs them. The owo skill teaches an agent how to work with an identity: where each fact belongs, which command to run and what to check at the end.

## Without an installation

The skill is inside the `owo` program. Any agent that can run commands can read it:

```sh
owo guide
```

This prints the first page, which sends the agent to the right part for its task. An agent on the MCP server reads the same text with the tool `guide`.

| Command | What the agent learns |
| --- | --- |
| `owo guide create` | To make a new identity with you |
| `owo guide embody` | To load an identity and be it for a chat |
| `owo guide ingest` | To write a part of a chat, or a document, into the identity |
| `owo guide reflect` | To write the long-term memory again |
| `owo guide rules` | Where each kind of fact belongs |
| `owo guide glossary` | What each term means |

## Install the skill

An installed skill lets the agent find the instructions on its own. The folder is `docs/skills/owo` in the owo repository. Copy it to the place where your agent looks for skills. For Claude Code that is `~/.claude/skills`:

```sh
git clone --depth 1 https://github.com/tunnckoCoreHQ/owo
mkdir -p ~/.claude/skills
cp -rL owo/docs/skills/owo ~/.claude/skills/owo
```

The option `-L` matters, because one file of the skill is a link to another folder.

Copy it again after you update owo, so that the instructions fit the program. The text of `owo guide` always fits.

## What to say

| You want | Say |
| --- | --- |
| A new identity | "owo create: a night café owner named Thea." |
| The agent to be the identity | "Be Thea, the owo identity." |
| Something written down | "Remember that Sam moved to the lighthouse." |
| A document in the memory | "owo ingest: put notes.md into Thea." |
| The long-term memory up to date | "owo reflect for Thea." |

## A skill for one identity

The command `owo export skill` writes a small skill that is only about one identity. The agent then becomes Thea when you ask for Thea:

```sh
owo -i thea export skill --out ~/.claude/skills/thea
```

The two skills work together. The exported one loads the identity, and the owo skill knows how to write to it.

## This site for agents

An agent can also read this site. The file [llms.txt](https://owo.wgw.lol/llms.txt) lists every page, and each page is Markdown when you add `.md` to its address.
