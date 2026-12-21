---
title: Connect an app
description: Pick how your app or bot reaches owo, from the computer it runs on and what it supports.
sidebar:
  label: Pick a connection
---

The files of your identities live on the computer where the `owo` command runs. An app on that computer can run the command itself. Every other app talks to the MCP server of owo.

| Your app | Use |
| --- | --- |
| Claude Code, on the same computer | [Two hooks that run `owo`](claude-code.mdx) |
| T3 Code, Zed or another app that runs ACP agents, on the same computer | [`owo acp`](acp.mdx), or [`owo mcp`](mcp.md) for an agent that `owo acp` does not support yet |
| Codex, OpenCode or another app that can start an MCP server | [`owo mcp`](mcp.md) |
| A chat app on the web, or an app on another computer | [`owo mcp --remote`](remote.mdx) |
| A bot that you write | [The command or the Rust library](your-bot.md) |
| Any agent that can run commands | [The owo skill](skill.md), alone or with one of the above |

## What a connection does

A full connection does two things:

- **Load.** The agent gets the context of the identity at the start of a chat, so it knows who it is.
- **Record.** owo gets the messages of the chat, so an agent can write what matters into the identity. See [Sync and ingest](../guide/sync.mdx).

You can use only the first one. Then the bot is always itself, and it remembers only what you ask it to write down.

## Use one connection for each app

Two connections in one app record the same chat twice, because each one gives the chat its own id. For example, do not add the hooks for Claude Code and also run Claude through `owo acp`.

Different apps can share an identity. Each chat has its own record, so chats in two apps do not mix.

## Several identities

Give each app its own identity with `-i`, or let the app switch. With `owo acp` you pick the identity in the chat. With `owo mcp` every tool takes an `identity`, so you can ask the agent to use another one.
