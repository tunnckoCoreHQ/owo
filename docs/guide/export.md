---
title: Export
description: Write an identity as a character card, a SoulSpec package or a skill for other apps.
---

An app that cannot reach owo can still use a copy of the identity. An export is that copy. It does not change when the identity changes, so export again after a change. The skill is different: it is a small file that loads the live identity.

## Character card

```sh
owo -i thea export persona-card --out thea.json
```

This writes a Character Card V3, the format that many roleplay and companion apps read. Use `--spec v2` for the older version. Without `--out`, the card goes to the terminal.

To put the card inside an avatar image, give a PNG file. This also needs `--out`:

```sh
owo -i thea export persona-card --png avatar.png --out thea.png
```

The card takes its opening line from `persona/examples/greetings.md` and its example chat from `persona/examples/good.md`. When one of them is empty, owo warns and writes the card anyway:

```text
owo: warning: first_mes is empty; fill persona/examples/
owo: warning: mes_example is empty; fill persona/examples/
wrote thea.json
```

| Option | What it does |
| --- | --- |
| `--scenario <name>` | Uses the summary of an event or a location as the scenario |
| `--project <project>` | Adds one project to the card, as the scenario. Without it, the card has no projects. |

The card holds the long-term memory, and also people, places and events. Sections named `Identifiers`, where birthdays and addresses belong, stay out. Read the file before you publish it.

## SoulSpec package

```sh
owo -i thea export soulspec --out thea-soul
```

This writes a folder in the SoulSpec v0.5 format, with `soul.json`, `SOUL.md`, `IDENTITY.md`, `STYLE.md`, `MEMORY.md` and the examples.

## Skill

```sh
owo -i thea export skill --out ~/.claude/skills/thea
```

This writes a `SKILL.md`. An agent that supports skills then loads Thea with the `owo` command when you ask for her. The agent must run on the computer that has owo. The page [The skill for agents](../connect/skill.md) explains the difference from the owo skill.

## Move an older identity to owo

The command `owo migrate v1` reads an identity in the older v1 layout, a folder with `references/` in it, and makes a new one. It leaves the old folder as it is, and ends with a list of what you must finish by hand:

```sh
owo migrate v1 ~/old/thea --out ~/.config/owo/identities/thea
```
