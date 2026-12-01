const { test, expect } = require('@playwright/test');
const { open, ask, waitIdle } = require('../../clients/desktop/tests/popup');

const WIDTHS = [390, 900];
const SCHEMES = ['light', 'dark'];

// Mask the relative-time labels that change from run to run because the mock's
// clock starts at Date.now()/1000.
const MASK_SELECTORS = ['time.when', '.history-group'];

for (const width of WIDTHS) {
  for (const scheme of SCHEMES) {
    test.describe(`popup ${width}/${scheme}`, () => {
      test.use({
        viewport: { width, height: 760 },
        colorScheme: scheme,
      });

      const opts = () => ({
        width,
        colorScheme: scheme,
        theme: scheme === 'dark' ? 'dark' : undefined,
      });

      test('01-idle', async ({ browser }) => {
        const page = await open(browser, opts());
        try {
          const mask = MASK_SELECTORS.map((s) => page.locator(s));
          await expect(page).toHaveScreenshot(`popup-${width}-${scheme}-01-idle.png`, { mask, fullPage: false });
        } finally {
          await page.context().close();
        }
      });

      test('02-streaming', async ({ browser }) => {
        const page = await open(browser, opts());
        try {
          await ask(page, 'How do I format strings?');
          await page.waitForSelector('.msg.assistant.streaming');
          const mask = MASK_SELECTORS.map((s) => page.locator(s));
          await expect(page).toHaveScreenshot(`popup-${width}-${scheme}-02-streaming.png`, { mask, fullPage: false });
        } finally {
          await page.context().close();
        }
      });

      test('03-answer', async ({ browser }) => {
        const page = await open(browser, opts());
        try {
          await ask(page, 'How do I format strings?');
          await waitIdle(page);
          const mask = MASK_SELECTORS.map((s) => page.locator(s));
          await expect(page).toHaveScreenshot(`popup-${width}-${scheme}-03-answer.png`, { mask, fullPage: false });
        } finally {
          await page.context().close();
        }
      });

      test('04-history-open', async ({ browser }) => {
        const page = await open(browser, opts());
        try {
          await ask(page, 'How do I format strings?');
          await waitIdle(page);
          await page.click('#history-toggle');
          await page.waitForSelector('#history .conv');
          const mask = MASK_SELECTORS.map((s) => page.locator(s));
          await expect(page).toHaveScreenshot(`popup-${width}-${scheme}-04-history-open.png`, { mask, fullPage: false });
        } finally {
          await page.context().close();
        }
      });

      test('05-history-empty', async ({ browser }) => {
        const page = await open(browser, opts());
        try {
          await page.click('#history-toggle');
          await page.waitForSelector('.history-empty');
          const mask = MASK_SELECTORS.map((s) => page.locator(s));
          await expect(page).toHaveScreenshot(`popup-${width}-${scheme}-05-history-empty.png`, { mask, fullPage: false });
        } finally {
          await page.context().close();
        }
      });

      test('06-error', async ({ browser }) => {
        const page = await open(browser, opts());
        try {
          await ask(page, 'please fail');
          await page.waitForSelector('.msg.error');
          const mask = MASK_SELECTORS.map((s) => page.locator(s));
          await expect(page).toHaveScreenshot(`popup-${width}-${scheme}-06-error.png`, { mask, fullPage: false });
        } finally {
          await page.context().close();
        }
      });
    });
  }
}
