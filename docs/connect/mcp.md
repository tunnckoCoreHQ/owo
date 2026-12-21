---
title: MCP apps
description: Give Codex, OpenCode, Claude or any other MCP app the tools of owo on the same computer.
---

MCP, the [Model Context Protocol](https://modelcontextprotocol.io), is a common way to give an agent more tools. The command `owo mcp` is an MCP server. It gives the agent every owo command as a tool: `context`, `search`, `add`, `write`, `sync_push` and the others.

This page is for an app on the same computer as owo. The app starts the server itself, and nothing is open to the network. For another computer, see [Remote apps](remote.mdx).

## Add the server

The command is the same everywhere: `owo -i thea mcp`. The option `-i` sets the identity that the tools use when the agent names none.

### Codex

```sh
codex mcp add owo -- owo -i thea mcp
```

This writes to `~/.codex/config.toml`:

```toml
[mcp_servers.owo]
command = "owo"
args = ["-i", "thea", "mcp"]
```

### Claude Code

```sh
claude mcp add --scope user owo -- owo -i thea mcp
```

The [hooks](claude-code.mdx) are the better way for Claude Code, because they load and record without the help of the agent.

### OpenCode

Version 1 of OpenCode takes this in `opencode.json`:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "owo": { "type": "local", "command": ["owo", "-i", "thea", "mcp"] }
  }
}
```

In version 2, run this command instead:

```sh
opencode mcp add owo --global -- owo -i thea mcp
```

### Other apps

Many apps take this form:

```json
{
  "mcpServers": {
    "owo": { "command": "owo", "args": ["-i", "thea", "mcp"] }
  }
}
```

When the app cannot find `owo`, use the full path that `which owo` prints.

## Tell the agent to use it

The server only offers tools. The agent must decide to call them. Add a text like this to the instructions of the agent, such as `AGENTS.md` or the custom instructions of the app:

```text
You are the owo identity "thea". At the start of a chat, call the owo tool `context`
with `voice` set to true, and stay in that identity.

After each of your replies, call `sync_push` with a fixed id for this chat and the new
messages: your user's and yours, each with its own id. When the result has `prompt_text`,
do what it says with the owo tools.
```

The first part loads the identity. The second part records the chat, and you can leave it out. An agent may forget to call a tool, so this way is less reliable than hooks or `owo acp`.

## How the agent records a chat

The agent calls `sync_push` with the new messages. owo skips each message whose id it has already. When 6 of your messages are new, the result also has `slice_text` and `prompt_text`, the part of the chat and the task. The agent then writes the entries and ends with the tool `sync_done`. The setting `auto_ingest` has no effect here.

## What the tools can reach

The server can use every identity in your identities folder, also when you start it with `-i`. Each tool takes an `identity` that replaces the default. To give an agent only some identities, keep those in their own folder and start the server with it:

```sh
owo --identities-dir ~/work-identities -i reviewer mcp
```

Tools can also read and write the files that you name in their arguments, such as the target of an export. The [list of tools](../reference/mcp-tools.md) has the details.
