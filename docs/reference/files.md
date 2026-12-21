---
title: Files of an identity
description: The folders of an identity, each type of entry with its path and fields, and the files that owo makes itself.
---

An identity is one folder. A copy of the folder is a copy of the whole identity.

```text
thea/
├── identity.json        settings of this identity
├── .gitignore
├── persona/             who it is
│   ├── IDENTITY.md
│   ├── SOUL.md
│   ├── VOICE.md
│   ├── LOOK.md
│   ├── MEMORY.md        long-term memory
│   ├── examples/        good and bad replies, greetings
│   ├── soul.json        description, tags and license, for exports
│   └── state.json
├── life/                what it lived
│   ├── _index.md
│   ├── timeline.md
│   ├── characters/  locations/  cultures/  factions/
│   ├── events/  eras/  threads/  conflicts/  insights/
│   ├── writing/  daily-log/  journal/
│   └── state.json
├── work/                what it does
│   ├── PROFILE.md
│   ├── _index.md
│   ├── projects/
│   └── state.json
├── sources/             parts of chats and other material that entries cite
└── sessions/            working files of sync, for this computer only
```

The folders `sources/` and `sessions/` appear with the first sync.

## Who writes what

| Files | Who writes them |
| --- | --- |
| Entries, and the files in `persona/` | You and your agents |
| `_index.md` and `timeline.md` | Only `owo index`. Your changes to them are lost. |
| `state.json` | Only owo |
| `sessions/` | Only owo |

## Persona files

These files are plain Markdown, with no fields at the top.

| File | What it holds |
| --- | --- |
| `IDENTITY.md` | Who the identity is, its story, its roles and its world, in the third person |
| `SOUL.md` | Its beliefs, wants, feelings and limits, in the first person |
| `VOICE.md` | How it talks and writes |
| `LOOK.md` | How it looks |
| `MEMORY.md` | Patterns, defining moments, insights and hints. A [reflection](../guide/reflection.md) writes it. |

## Types of entries

The command `owo add <type> <title>` makes an entry at its path. The slug comes from the title.

| Type | What it is for | Path |
| --- | --- | --- |
| `character` | A person, an animal or another being. You are one too. | `life/characters/<slug>.md` |
| `location` | A place | `life/locations/<slug>/overview.md` |
| `location-detail` | A room or a part of a place. It needs `--parent`. | `life/locations/<parent>/<slug>.md` |
| `culture` | A culture in the world of the identity | `life/cultures/<slug>.md` |
| `faction` | A group in the world of the identity | `life/factions/<slug>.md` |
| `event` | Something that happened and is worth recalling | `life/events/<slug>.md` |
| `era` | A named stretch of time that groups events | `life/eras/<slug>.md` |
| `thread` | A promise or a plan that is still open | `life/threads/<slug>.md` |
| `conflict` | Two accounts of a fact that disagree | `life/conflicts/<slug>.md` |
| `insight` | A lesson that the identity learned, with its reasons | `life/insights/<slug>.md` |
| `writing` | A text that the identity wrote | `life/writing/<date>_<slug>.md` |
| `daily-log` | The small things of one day, as a list. There is one for each day. | `life/daily-log/<date>_<slug>.md` |
| `journal` | A private diary page. Only other journal pages may link to it. | `life/journal/<date>_<slug>.md` |
| `project-readme` | A project, and what the identity does in it | `work/projects/<slug>/README.md` |
| `project-note` | One piece of work on a project. It needs `--project`. | `work/projects/<project>/notes/<date>_<slug>.md` |

## Fields of an entry

Each entry starts with a block of fields, called frontmatter. The template fills most of them.

```md
---
type: event
title: "The Café Night"
aliases: []
summary: ""
status: canon
created: 2026-12-21
updated: 2026-12-21
date: 2026-10-25
era: ""
places: []
people: []
defining: false
sources: []
---
```

| Field | What it holds |
| --- | --- |
| `type` | The type. It must fit the folder. |
| `title` | The name that links use. Two entries cannot share a title or an alias. |
| `aliases` | Other names for the same thing |
| `summary` | One line. Search, the lists and the character card show it. |
| `status` | `canon` for a fact, `disputed` while a conflict is open, `superseded` when another entry replaced it |
| `created`, `updated` | The day the file was made, and the day it last changed. The command `owo stamp` sets `updated`. |
| `date` | The day it happened, in the life of the identity |
| `sources` | Where the fact comes from: files in `sources/`, with line numbers such as `chat.md#L5-L9` |

Some types have more fields:

| Type | More fields |
| --- | --- |
| `character` | `pronouns`, `kind` |
| `location` | `region` |
| `location-detail` | `parent` |
| `event` | `era`, `places`, `people`, `defining` |
| `era` | `start`, `end` |
| `thread` | `state` (`open` or `closed`), `opened`, `from` |
| `conflict` | `state` (`open` or `resolved`), `affects` |
| `insight` | `evidence` |
| `project-readme` | `wiki`, `repo`, `started` |
| `project-note` | `project` |

## Links

A link to another entry is `[[Title]]`. An alias, a slug and a path work too.

| Link | What it does |
| --- | --- |
| `[[Sam]]` | Links to the entry |
| `[[Sam\|my friend]]` | Shows other words |
| `[[The Café Night#Lines]]` | Links to one section |
| `[[wiki:picture-book:style.md#Colors]]` | Links into the documents of a project |

The apps [Obsidian](https://obsidian.md) and others use the same form, so you can open the folder of an identity there.

## Private details

Write birthdays, addresses, phone numbers, emails and full names of real people only under `## Identifiers`, in the entry of that person. Use a list such as `- birthday: 1990-05-01`. The check reports an error when such a value is in another file. This keeps private details in one known place, and out of character cards.
