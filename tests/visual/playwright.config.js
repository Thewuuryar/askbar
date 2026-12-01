'use strict';
// Playwright config for admin visual regression tests. Baselines live in
// tests/visual/snapshots and are produced only inside the pinned Docker image.
const { defineConfig } = require('@playwright/test');

module.exports = defineConfig({
  testDir: __dirname,
  snapshotDir: 'snapshots',
  outputDir: 'output',
  fullyParallel: false,
  workers: 1,
  use: {
    browserName: 'chromium',
    channel: undefined,
    deviceScaleFactor: 1,
    reducedMotion: 'reduce',
    // colorScheme is driven per test (light and dark), not forced globally.
  },
  expect: {
    toHaveScreenshot: {
      maxDiffPixelRatio: 0.01,
      threshold: 0.2,
    },
  },
  projects: [
    {
      name: 'chromium',
      use: { launchOptions: { args: ['--force-color-profile=srgb'] } },
    },
  ],
});
