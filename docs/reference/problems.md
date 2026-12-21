---
title: Problems
description: Messages that owo prints when something is wrong, what they mean and how to fix them.
---

## No identity selected

```text
owo: no identity selected in /home/you/.config/owo/identities: pass -i <slug> or set OWO_IDENTITY
```

You have no identity yet, or more than one. Run `owo list` to see them. Then add `-i <slug>`, or set `identity` in [the configuration](configuration.md).

## Identity folder not found

```text
owo: identity folder not found: /home/you/.config/owo/identities/nobody; `owo list` shows the identities in this identities dir
```

The slug has a typing mistake, or owo looks in another folder than you think. Run `owo config` to see which folder it uses and why.

## Project not found

```text
owo: project not found: work/projects/nope/README.md (run `owo add project-readme`)
```

Add the project to the identity first, with `owo add project-readme "<title>"`.

## Does not resolve to one entry

```text
owo: "cafe" does not resolve to one entry
  life/events/the-cafe-night.md  The Café Night
```

owo wants the full title, an alias, the slug or the path. The lines below show entries with a similar name. To look for a word, use `owo search`.

## No user or assistant turns

```text
owo: no user or assistant turns in t.jsonl as claude-jsonl; check --format
```

The chat file is of another kind than `--format` says. See [the kinds of chat files](../guide/sync.mdx#the-kinds-of-chat-files).

## A run stays pending

The command `owo sync due` lists a run when no agent finished it. The usual reasons:

- Nothing starts an agent. With `owo acp`, the setting `auto_ingest` is off by default.
- The agent may not edit files or run `owo`. Start it by hand with the ingest prompt, and watch where it stops.

See [Runs that wait](../guide/sync.mdx#runs-that-wait).

## The bot does not remember

1. Run `ls` on the folder `sessions/` of the identity. When it has no file for the chat, the app does not call owo. Check the hook, or the command of the app.
2. Run `owo sync due`. When the chat is there, the ingest did not finish.
3. Run `owo changes`. When the entry is there, the agent wrote it down. An app loads only the core files and the current state at the start of a chat, so ask the bot to search for it.

## A new chat fails with Invalid params

This happens with `owo acp` when the app and the agent use version 2 of ACP. See [Which agents work](../connect/acp.mdx#which-agents-work).

## Address already in use

```text
owo: binding 127.0.0.1:4224: Address already in use (os error 98)
```

Another program uses the port, often another `owo mcp --remote`. Stop it, or pick another port with `--port`.

## The app cannot find owo

An app that you start from a menu may not know the `PATH` of your terminal. Use the full path in its settings. The command `which owo` prints it.

## Something else

Look for your problem in the [issues of owo](https://github.com/tunnckoCoreHQ/owo/issues), or open a new one. Give the output of `owo --version` and the command that failed. Leave out the private parts of your identity.
