---
title: Reflection
description: How an identity turns many days into long-term memory, and how its persona may change.
---

Sync and ingest write down what happened. A reflection looks back at all of it. An agent reads what changed since the last time, writes the long-term memory again, and closes the plans that are done.

The long-term memory is the file `persona/MEMORY.md`. Every chat loads it, so it stays short. It holds patterns, the moments that mattered and links to the full story. Only a reflection changes it.

## When to do it

The command `owo -i thea state` says how long ago the last one was:

```text
- Reflection: due (47 days since, every 7), 0 daily logs since the last reflection
```

By default a reflection is due after 7 days. Change that with `reflect_every_days` in the file `identity.json` of the identity. owo only tells you. It never starts a reflection.

## Do it with an agent

Start your agent and say:

```text
Run `owo guide reflect` and do the reflection for the identity thea.
```

The agent then does these steps:

1. It runs `owo reflect`, which prints the current memory, the files that changed, the daily logs, the open plans and the phrases that come back often.
2. It writes `persona/MEMORY.md` again.
3. It writes an insight when the experience taught a real lesson. An insight is an entry in `life/insights/` with links to the days that taught it.
4. It runs the checkpoint, then `owo reflect done`.

## When the persona changes

The files in `persona/` say who the identity is, so they need a good reason to change. The instructions for agents allow a change in two cases:

- The same pattern shows on three or more days, and the first and the last are at least two weeks apart.
- One event is marked with `defining: true`, which means that it changed the identity.

Each change gets a record with its reasons:

```sh
owo -i thea persona change SOUL.md --change "Patience became a core belief." --evidence "[[First Firing]]" --evidence "[[Let It Dry]]"
```

Read all of them later with `owo persona changelog`. This is the one from the example identity Nicole:

```text
2026-11-04T03:39:53Z  SOUL.md  Patience before firing became a core belief.
    evidence: [[First Firing]]
```

You are the owner, so you can edit any of these files yourself at any time. After you do, run `owo stamp`. When you changed `MEMORY.md`, also run `owo reflect done`, or the check warns that it changed outside a reflection.
