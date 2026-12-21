---
title: What owo is
description: owo keeps the identity and the memory of a bot in plain files that you own, and any app can load them.
sidebar:
  label: What owo is
---

owo is the part behind a bot that remembers who the bot is. It has no chat window and no screen of its own. You plug it into the bot, the agent or the chat app that you already use.

Most apps keep the memory of a bot inside the app. When you change the app, or your subscription, the memory stays behind. With owo, the memory is a folder of plain files on your computer. Every app that you connect loads the same folder.

## What you get

**An identity is a folder.** It says who the bot is, what it has lived and what it works on, in Markdown and JSON files. You can read it, change it in any editor, copy it and keep it in Git. You can have as many identities as you want.

**One program does the mechanical work.** The command `owo` makes each file in its place, checks the folder, searches it and builds its lists. An AI agent decides what is worth keeping and writes the text. owo never calls an AI model itself.

**Every app reaches the same folder.** The bot can answer in Claude Code today and in another app tomorrow, and it is still the same bot.

## The three parts of an identity

| Folder | What it holds |
| --- | --- |
| `persona/` | Who the identity is: its beliefs, its voice, its look and its long-term memory. This part changes slowly. |
| `life/` | What it lived and knows: people, places, events, a log for each day and a journal. |
| `work/` | What it does: its roles, how it works, and its own notes on each project. |

You do not have to use all three. A code reviewer may have only a persona and work. A companion may have only a persona and a life.

## How an app connects

The files live on the computer where the `owo` command runs. How an app reaches them depends on the app.

| You use | Connect it with | Page |
| --- | --- | --- |
| Claude Code on the same computer | The `owo` command and two hooks | [Claude Code](connect/claude-code.mdx) |
| T3 Code, Zed or another app that runs ACP agents | `owo acp`, a program between the app and the agent | [T3 Code and ACP apps](connect/acp.mdx) |
| Codex, OpenCode or another app with MCP support | `owo mcp` | [MCP apps](connect/mcp.md) |
| A chat app or a bot on another computer | `owo mcp --remote` | [Remote apps](connect/remote.mdx) |
| A bot that you write yourself | The `owo` command with JSON output, or the Rust library | [Your own bot](connect/your-bot.md) |

## Where to start

1. [Install owo](guide/install.mdx).
2. [Make your first identity](guide/first-identity.md).
3. [Connect an app](connect/index.md).

The page [Sync and ingest](guide/sync.mdx) explains how a chat becomes memory.
