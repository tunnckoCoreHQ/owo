import { copyFileSync } from "node:fs";
import { defineConfig } from "blume";
import { cloudflare } from "blume/deploy";

// The logo of the site. The other one is "logo-loop".
const logo = "logo-eye";

// Blume has no favicon option. It takes the favicon from `public/icon.svg`.
copyFileSync(
  new URL(`public/${logo}.svg`, import.meta.url),
  new URL("public/icon.svg", import.meta.url),
);

export default defineConfig({
  title: "owo",
  description:
    "owo keeps the identity and the memory of a bot in plain files that you own. Any app, agent or bot can load them.",
  logo: `/${logo}.svg`,
  basePath: "/docs",
  content: {
    root: "../docs",
    // A skill has frontmatter that is not page frontmatter. The site publishes the skills through `agents.skills`.
    exclude: ["skills/**"],
  },
  github: {
    owner: "tunnckoCoreHQ",
    repo: "owo",
    branch: "master",
    dir: "site",
  },
  theme: {
    accent: "#22d3ee",
    background: "#050b1a",
    mode: "dark",
    toggle: false,
    fonts: {
      display: "space-grotesk",
    },
  },
  navigation: {
    actions: [{ href: "/", label: "Docs" }],
    sidebar: {
      display: "group",
      items: [
        "/",
        {
          label: "Guide",
          icon: "book-marked",
          collapsed: false,
          items: [
            "/guide/install",
            "/guide/first-identity",
            "/guide/commands",
            "/guide/sync",
            "/guide/reflection",
            "/guide/export",
          ],
        },
        {
          label: "Connect an app",
          icon: "plug",
          collapsed: false,
          items: [
            "/connect",
            "/connect/claude-code",
            "/connect/acp",
            "/connect/mcp",
            "/connect/remote",
            "/connect/your-bot",
            "/connect/skill",
          ],
        },
        {
          label: "Reference",
          icon: "library",
          collapsed: false,
          items: [
            "/reference/configuration",
            "/reference/cli",
            "/reference/mcp-tools",
            "/reference/files",
            "/reference/lint",
            "/reference/problems",
            "/reference/glossary",
          ],
        },
      ],
    },
  },
  footer: {
    copyright: "Released under the Apache-2.0 License.",
    links: [
      { label: "owo-cli", href: "https://crates.io/crates/owo-cli" },
      { label: "owo-core", href: "https://crates.io/crates/owo-core" },
    ],
  },
  agents: {
    llmsTxt: {
      details:
        "Use owo to give a bot or an agent an identity that lasts across apps and chats. An identity is a folder of Markdown and JSON files with three parts: `persona/`, `life/` and `work/`. The files live on the computer where the `owo` command runs. Install it with `cargo install --locked owo-cli`, or with the exact version of a nightly while crates.io has no stable release. An agent on that computer runs `owo` commands. An app that runs ACP agents starts the agent with `owo acp -- <agent command>`. Any other app uses the MCP server `owo mcp`. The HTTP mode `owo mcp --remote` has no authentication. An agent starts with `owo guide`, or the MCP tool `guide`, which prints the skill for its task. The setting `auto_ingest` is off by default.",
    },
    skills: "../docs/skills",
  },
  deployment: cloudflare({
    output: "static",
    site: "https://owo.wgw.lol",
  }),
});
