---
description: Every command of Orckales, and what the oracle lints report.
---

# Commands

Orckales has one cargo subcommand, `cargo orckales`, and the properties run under `cargo test`.

| Command | What it does |
| --- | --- |
| `cargo test` | Runs every property. |
| `cargo test -p <package> -- --exact <test>` | Runs one property. |
| `PROPTEST_RNG_SEED=<n> cargo test -p <package> -- --exact <test>` | Replays a random campaign. The failure prints this line with its seed. |
| `ORCKALES_RUNS_MULTIPLIER=<n> cargo test` | Runs the random campaign of every property with `<n>` times its run budget. |
| `cargo orckales gaps` | Finds the owned code that can change with no law rejecting the change. |
| `cargo orckales lint` | Keeps oracle files to properties only. |
| `cargo orckales skill` | Prints the main agent skill, which names the other skills and the reference documents. |
| `cargo orckales skill <name>` | Prints one skill, such as `explore`, `design`, `setup`, or `review`. |
| `cargo orckales skill --json` | Prints every skill as one line of JSON each. With a name, it prints that skill only. |
| `cargo orckales skill --write` | Writes a pointer to each skill under `.agents/skills`. With `--claude`, under `.claude/skills` too. It skips the files that exist and names them. |
| `cargo orckales docs` | Lists the reference documents: the name of each one and what it is. |
| `cargo orckales docs <name>` | Prints one reference document, such as `api` or `gaps`. |
| `cargo orckales docs --json` | Prints every reference document as one line of JSON each. With a name, it prints that document only. |

## The lints

The command `cargo orckales lint` runs the oracle lints through `cargo dylint`. It needs `cargo-dylint` and `dylint-link`. The first run fetches the lints from the Orckales repository and builds them with a pinned nightly toolchain.

The lints act inside oracle files only. A Rust file is an oracle file when it calls the macro `oracle_property!`. The lints report four things in such a file:

- a plain test
- an `#[ignore]` or a `#[should_panic]` attribute
- a raw proptest campaign
- a clock, randomness, a sleep, or the environment inside `model`, `check`, or `reached`

Each lint is forbidden, so an `#[allow]` attribute in the code cannot silence it.

## The reference documents

Each reference document is a page of this site, and the binary prints the same text.

| Name | Page |
| --- | --- |
| `guide` | [Oracle guide](../reference/guide.md) |
| `glossary` | [Glossary](../reference/glossary.md) |
| `checklist` | [Checklist](../reference/checklist.md) |
| `api` | [API](../reference/api.md) |
| `gaps` | [The gap check](../reference/gaps.md) |
| `law-block` | [Law block](../reference/law-block.md) |
| `law-worksheet` | [Law worksheet](../reference/law-worksheet.md) |
| `model-styles` | [Model styles](../reference/model-styles.md) |
| `problems` | [Problems](../reference/problems.md) |
| `law-discovery` | [Law discovery](../reference/law-discovery.md) |
| `challenge-review` | [Challenge review](../reference/challenge-review.md) |
| `tension-scan` | [Tension scan](../reference/tension-scan.md) |
| `law-restructuring` | [Law restructuring](../reference/law-restructuring.md) |
| `design-grammar` | [Design grammar](../reference/design-grammar.md) |
| `mutant-gap-search` | [Mutant gap search](../reference/mutant-gap-search.md) |
