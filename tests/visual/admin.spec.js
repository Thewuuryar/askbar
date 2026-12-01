const { test, expect } = require('@playwright/test');
const boot = require('../e2e/boot');

let base;
let page;

const WIDTHS = [1280, 390];
const SCHEMES = ['light', 'dark'];
const HEIGHTS = { 1280: 800, 390: 844 };

// Mask the dynamic parts that change between runs even with fixed seed data:
// relative times, live counts, boot/version identifiers, and live chart values.
const MASK_SELECTORS = [
  'time',
  '#attention-count',
  '#chart-summary',
  '#home-chart',
  '#chart-table-wrap',
  '#calls-count',
  '#services-summary',
  '#mcp-front-versions',
  '#mcp-key-version',
  '#mcp-calls',
  '#mcp-egress',
  '#egress-summary',
  '#egress-counts',
  '#search-usage-note',
  '#search-searxng-last',
];

test.beforeAll(async ({ browser }) => {
  base = (await boot.bootStack()).base;
  const context = await browser.newContext({ deviceScaleFactor: 1 });
  page = await context.newPage();
  await boot.signIn(page, base);
});

test.afterAll(async () => {
  await page?.context().close();
  boot.stop();
});

test('admin pages at 1280 and 390, light and dark', async () => {
  const response = await page.request.get(`${base}/admin/constants.json`);
  const { PAGE_SLUGS } = await response.json();
  if (!Array.isArray(PAGE_SLUGS) || PAGE_SLUGS.length === 0) {
    throw new Error('/admin/constants.json has no PAGE_SLUGS');
  }

  const mask = MASK_SELECTORS.map((s) => page.locator(s));
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: HEIGHTS[width] });
    for (const scheme of SCHEMES) {
      await page.emulateMedia({ colorScheme: scheme });
      for (const slug of PAGE_SLUGS) {
        await page.goto(`${base}/admin/${slug}/`, { waitUntil: 'networkidle' });
        await page.waitForSelector('#app:not([hidden])', { timeout: 15000 });
        await expect(page).toHaveScreenshot(`${slug.replace(/\//g, '-')}-${width}-${scheme}.png`, {
          mask,
          fullPage: true,
        });
      }
    }
  }
});
