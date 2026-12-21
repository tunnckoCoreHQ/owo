---
title: Your own bot
description: Load an identity into a bot that you write, and record its chats, with the owo command or the Rust library.
---

A bot for Telegram, Discord or anything else needs two calls. It loads the context before it asks the AI model, and it gives owo the messages afterwards. The bot runs on the same computer as owo. From another computer, use [the MCP server](remote.mdx).

## Load the identity

```sh
owo -i thea context --voice
```

Put the output in the system prompt of the model. Run the command again for each new chat, because the memory and the current state change.

To let the model look things up, give it tools that run `owo -i thea search <words> --json` and `owo -i thea show <name> --json`. A framework with MCP support can start `owo -i thea mcp` and get all tools at once.

## Record the chat

Send the new messages as a JSON array:

```sh
echo '[
  {"id": "101", "role": "user", "text": "Hey"},
  {"id": "102", "role": "assistant", "text": "Hi"}
]' | owo -i thea sync push --session telegram-42 --json
```

```json
{
  "ok": true,
  "data": {
    "due": false,
    "identity": "thea",
    "session": "telegram-42",
    "new_user_turns": 1,
    "every": 6,
    "from": 0,
    "until": 2,
    "added": 2
  },
  "warnings": [],
  "errors": []
}
```

- The session is your id for the chat. It can have letters, digits, `-`, `_` and `.`.
- Each message needs its own `id` that never changes. owo skips an id that it has, so you can send the last messages again after an error.
- The `role` is `user` or `assistant`.
- owo keeps the messages in the order in which you send them.

When a chat ends, push once more with `--now`, so that owo also takes the last messages.

## Start the ingest

When `due` is `true`, the reply also has `prompt`, the path of the ingest prompt from the folder of the identity, and `prompt_text`, its text. Start an agent that can edit files and run `owo`, with that text as its task:

```sh
cd ~/.config/owo/identities
claude --permission-mode acceptEdits --allowedTools "Bash(owo:*)" -p "$prompt_text"
```

The agent ends the run itself with `owo sync done`. You do not have to start it at once. A timer can run `owo sync due --json` and start an agent for each run in the list.

While a run waits, each reply of `sync push` has `prompt_text` again, also when `due` is `false`. Look at `due`, or remember which run you started, so that you do not start two agents for one run.

## In Rust

The library `owo-core` does the same without a second program:

```toml
[dependencies]
owo-core = "0.1"
```

```rust
use owo_core::{ContextRequest, Env, Identities, Role, Select, SyncOptions, Turn};

fn main() -> owo_core::Result<()> {
    let env = Env {
        owo_dir: Some("/srv/bot/owo".into()),
        owo_identities_dir: Some("/srv/bot/identities".into()),
        cwd: std::env::current_dir().unwrap_or_default(),
        ..Env::default()
    };
    let select = Select {
        identity: Some("thea".into()),
        ..Select::default()
    };
    let owo = Identities::open(&select, &env)?;

    // The text for the system prompt.
    let identity = owo.identity()?;
    let context = identity.context(&ContextRequest::default())?;
    println!("{}", identity.context_text(&context));

    // Record one message.
    let turns = [Turn {
        id: "msg-1".into(),
        role: Role::User,
        text: "We met Joe at the harbor today.".into(),
    }];
    let report = owo.sync()?.push("chat-42", &turns, &SyncOptions::default())?;
    println!("due: {}", report.due);
    Ok(())
}
```

The library reads no environment variables, so your program passes every path. Before the first stable release, use the exact version of a [nightly](../guide/install.mdx#a-nightly), such as `owo-core = "=0.1.0-nightly.20261221.131"`. The full API is on [docs.rs](https://docs.rs/owo-core).
