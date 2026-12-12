import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "orckales-site",
    compatibilityDate: "2026-12-01",
    // A preview of a pull request is served at `pr-<number>.orckales.wgw.lol`.
    domains: [{ hostname: "orckales.wgw.lol", production: true, previews: true }],
    workersDev: false,
    previewUrls: false,
    assets: {
      // Blume links pages without a trailing slash.
      htmlHandling: "drop-trailing-slash",
      notFoundHandling: "404-page",
    },
  },
});
