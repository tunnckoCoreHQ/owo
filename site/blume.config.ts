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
    "Oracle testing for Rust. You state a law of your code, and Orckales proves that your tests enforce it.",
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
    actions: [
      { href: "/", label: "Docs" },
      { href: "https://crates.io/crates/owo-cli", label: "owo-cli" },
      { href: "https://crates.io/crates/owo-core", label: "owo-core" },
      { href: "https://github.com/tunnckoCoreHQ/owo", label: "GitHub" },
    ],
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
            "/guide/property",
            "/guide/gap-check",
            "/guide/commands",
            "/guide/agents",
          ],
        },
        {
          label: "Reference",
          icon: "library",
          items: [
            "/reference/guide",
            "/reference/api",
            "/reference/gaps",
            "/reference/glossary",
            "/reference/checklist",
            "/reference/law-block",
            "/reference/law-worksheet",
            "/reference/model-styles",
            "/reference/problems",
          ],
        },
        {
          label: "Cards",
          icon: "layers",
          items: [
            "/reference/law-discovery",
            "/reference/challenge-review",
            "/reference/tension-scan",
            "/reference/law-restructuring",
            "/reference/design-grammar",
            "/reference/mutant-gap-search",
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
        "Use Orckales when Rust code has a promise that tests must enforce, and when you must know which production code no test judges. You write an oracle with the library `owo-core`: a model, a driver, a check, and a calibration for one law. The command `cargo orckales gaps` then changes the owned production code, one mutant at a time, and reports each change that no law rejects. Orckales is not a fuzzer and not a proof tool, and it does not generate concurrent schedules. Install it with `cargo install --locked owo-cli cargo-mutants` and add `owo-core` to the dev-dependencies. A coding agent starts with `cargo orckales skill`, which prints the skill that names every other skill and reference document.",
    },
    skills: "../docs/skills",
  },
  deployment: cloudflare({
    output: "static",
    site: "https://owo.wgw.lol",
  }),
});
