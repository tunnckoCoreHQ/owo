import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "owo-site",
    compatibilityDate: "2026-12-01",
    // A preview is served at `<name>.owo.wgw.lol`: `pr-<number>` for a pull request, and `nightly` for `master`.
    domains: [{ hostname: "owo.wgw.lol", production: true, previews: true }],
    workersDev: false,
    previewUrls: false,
    assets: {
      // Blume links pages without a trailing slash.
      htmlHandling: "drop-trailing-slash",
      notFoundHandling: "404-page",
    },
  },
});
