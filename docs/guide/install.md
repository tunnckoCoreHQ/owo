---
description: Install the cargo subcommand, the library, and the tools that the gap check and the lints need.
---

# Install

Orckales has a cargo subcommand and a library. Install both from crates.io, with the tools that the subcommand runs.

## The subcommand and its tools

```sh
cargo install --locked orckales-cli
cargo install --locked cargo-mutants
cargo install --locked cargo-llvm-cov             # optional: the gap check needs it for the class `unreached`
rustup component add llvm-tools-preview           # optional: cargo-llvm-cov needs it
cargo install --locked cargo-dylint dylint-link   # only for `cargo orckales lint`
```

The crate `orckales-cli` builds one binary, `cargo-orckales`, which cargo runs as `cargo orckales`. The gap check runs on Unix systems.

## The library

Add the library to the package that holds your oracle files.

```toml
[dev-dependencies]
orckales-core = "0.1"

# Only when production counts work or reports a state:
[dependencies]
orckales-core = { version = "0.1", default-features = false }
```

Use the same version of `orckales-cli` and `orckales-core`. The gap check refuses a library whose evidence protocol differs from its own.

## A nightly

A merge to `master` that changes the crates publishes a nightly, a prerelease such as `0.2.0-nightly.20261209.40`. Cargo picks a nightly only by its exact version.

```sh
cargo install --locked orckales-cli --version 0.2.0-nightly.20261209.40
```

```toml
[dev-dependencies]
orckales-core = "=0.2.0-nightly.20261209.40"
```

## Next

Write [a property](property.md). When an install or a run goes wrong, see [Problems](../reference/problems.md).
