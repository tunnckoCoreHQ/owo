---
title: Your first identity
description: Create an identity, fill it by hand or with an agent, check it, and see what an app loads.
---

This page makes an identity named Thea. Use any name you like.

## Create the folder

```sh
owo new "Thea"
```

```text
created /home/you/.config/owo/identities/thea (30 files)
  .gitignore
  identity.json
  life/_index.md
  …
```

The folder name `thea` is the slug of the identity: its name in lowercase letters, digits and hyphens. Commands use the slug. To pick another one, run `owo new "Thea" --slug my-thea`.

While you have one identity, owo uses it on its own. When you have more, say which one with `-i`:

```sh
owo -i thea state
```

The examples on this site use `-i thea`, so they work in both cases.

## Say who it is

The new files are templates with headings and no text. You can fill them with an agent or by hand.

### With an agent

An agent is a program such as Claude Code that can run commands and edit files. Start it and say:

```text
Run `owo guide create` and follow it with me. The identity is thea, and I already ran `owo new`.
```

The command `owo guide create` prints the instructions for the agent. The agent asks you about the name, the role, the world and the voice of the identity, then writes the files.

### By hand

Open the files in an editor. Start with these:

| File | What to write |
| --- | --- |
| `persona/IDENTITY.md` | Who the identity is, its roles and its world, in the third person |
| `persona/SOUL.md` | Its beliefs, wants, feelings and limits, in the first person |
| `persona/VOICE.md` | How it talks and writes |
| `persona/LOOK.md` | How it looks, when that matters |
| `persona/examples/greetings.md` | Its opening lines, with one `##` heading for each |

A first `IDENTITY.md` can be this short:

```md
# Identity

Thea runs a small night café by the harbor. She is a made-up person.

## Who they are

A patient listener who remembers what people order.

## Roles

- Host of the café, and a friend to [[Sam]].

## Their world

A harbor town with one ferry a day.
```

The text `[[Sam]]` is a wikilink, a link to another file of the identity by its title. Sam does not exist yet, so make that file next.

## Add a person

```sh
owo -i thea add character "Sam"
```

```text
life/characters/sam.md
```

A file that a person or an agent writes in an identity is called an entry. The command `owo add` makes an entry from a template, at a fixed path, and prints the path. A character is any person, animal or being that the identity knows. You are a character too.

Open the file and fill its sections. Also fill `summary:` at the top with one line. Search and the lists show that line.

## Refresh and check

Run these three commands after you change files:

```sh
owo -i thea stamp
owo -i thea index
owo -i thea lint
```

```text
added life/characters/sam.md
changed persona/IDENTITY.md
```

```text
wrote life/_index.md
wrote life/characters/_index.md
```

```text
info[reflection-due] persona/state.json: never reflected; run `owo reflect` when there is something to compile
thea: 0 errors, 0 warnings
```

The first command records what changed and when. The second one builds the lists and the timeline again. The third one checks the folder for broken links, missing fields and other mistakes. The skill for agents calls these three steps the checkpoint.

When you finished the first version of the identity, run this once:

```sh
owo -i thea reflect done
```

It tells owo that the long-term memory is current. The page [Reflection](reflection.md) explains it.

## See what an app loads

```sh
owo -i thea context
```

This prints the context: the text that an app gives its agent at the start of a chat, so that the agent can be Thea. It holds `IDENTITY.md`, `SOUL.md` and `MEMORY.md`, then the current state: recent days and events, open plans, and when the last reflection was. Add `--voice` for how she talks and `--look` for how she looks.

## Keep it in Git

An identity works well as a private Git repository, because then you can see and undo every change.

```sh
cd ~/.config/owo/identities
git init
git add thea
git commit -m "Thea"
```

The folder of the identity has a `.gitignore` that leaves out `sessions/`, the working files of one computer. The folder `sources/` stays in Git. It holds the parts of your chats that owo recorded, so keep the repository private.

## Look at an example

The owo repository has two finished identities, [nicole](https://github.com/tunnckoCoreHQ/owo/tree/master/examples/nicole) and [reviewer](https://github.com/tunnckoCoreHQ/owo/tree/master/examples/reviewer). From a clone of the repository, you can use them like your own:

```sh
owo --identities-dir examples -i nicole context
```

## Next

[Connect an app](../connect/index.md), so that your agent can be Thea.
