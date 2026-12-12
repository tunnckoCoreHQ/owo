# Architecture decision records

Each page in this folder records one general decision that shapes many parts of owo, with the reason for it. Read the decision before you change what it decided.

- [[0001-identity-is-plain-markdown-files]] — Identity is plain Markdown files, and the path decides the kind
- [[0002-small-dependency-set]] — Small in-crate code instead of a crate
- [[0003-mcp-runs-the-cli]] — MCP runs the CLI
- [[0004-library-core-thin-adapters]] — Library core, thin adapters
- [[0005-typed-library-api]] — Typed core with request types; the CLI builds from it
- [[0006-every-write-is-all-or-nothing]] — Every write is all or nothing
- [[0007-a-dry-run-keeps-writes-in-memory]] — A dry run keeps writes in memory
- [[0008-one-owo-dir-and-whole-identity-folders]] — One owo dir, and an identity folder that holds all of its own data
