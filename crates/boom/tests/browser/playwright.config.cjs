// The browser test of boom's page script: the specs of this folder, in the
// Chromium of devenv.nix, against the `boom page` that BOOM_PAGE_BASE names.
// The end-to-end test `page::the_figures_in_a_browser` serves the page and
// runs it (narrative-page). Nix's browsers hold no headless shell, so the
// test runs Chromium itself, in the channel `chromium`, as
// site/scripts/shots.mjs does. CommonJS: the `playwright` of devenv.nix
// gives `@playwright/test` through NODE_PATH, which `require` reads.
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const { defineConfig } = require("@playwright/test");

module.exports = defineConfig({
  testDir: __dirname,
  testMatch: "*.spec.cjs",
  workers: 1,
  fullyParallel: false,
  retries: 0,
  forbidOnly: true,
  reporter: "line",
  // What a failed test leaves goes outside the tree.
  outputDir: process.env.BOOM_PAGE_RESULTS ?? join(tmpdir(), "boom-page-results"),
  use: {
    browserName: "chromium",
    channel: "chromium",
  },
});
