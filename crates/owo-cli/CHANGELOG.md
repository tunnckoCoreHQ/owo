# owo-cli

## 0.1.0 — 2026-12-22

### Minor changes

- [30e2715](https://github.com/tunnckoCoreHQ/owo/commit/30e271553e6b5f447ac65a2cfe10fff623705a60) The first release of owo. The binary `owo` from `owo-cli` creates, indexes, lints and searches identities kept as plain Markdown files, and syncs the sessions of an app into them. It serves every command over MCP with `owo mcp`, and runs an ACP agent behind a proxy with `owo acp`. The library `owo-core` holds the same operations as typed functions. — Thanks @tunnckoCore!
- [5353048](https://github.com/tunnckoCoreHQ/owo/commit/53530480bc28b0864797419cb6523710b84a3111) The command `owo acp` works with version 2 of ACP, which T3 Code uses with `claude-agent-acp` and `codex-acp`. New, resumed and replayed sessions get the owo MCP server, the identity, the picker and the `/owo` command, and both sides of the chat are stored once. A replay no longer stores a turn again that the session stored under another identity. — Thanks @tunnckoCore!

### Patch changes

- [4fcbf6a](https://github.com/tunnckoCoreHQ/owo/commit/4fcbf6af6ef6ae3b4e3241909eb84507e1950d02) The site [nightly.owo.wgw.lol](https://nightly.owo.wgw.lol/docs) has the docs of the newest nightly, and [owo.wgw.lol](https://owo.wgw.lol/docs) has the docs of the stable release. — Thanks @tunnckoCore!
- [530a127](https://github.com/tunnckoCoreHQ/owo/commit/530a127adf35f52f25348f65187c6f395e83fd92) The install page says which merges publish a nightly, and its command for the Linux binary works on x86_64 and arm64. — Thanks @tunnckoCore!
- Updated dependencies: owo-core@0.1.0

