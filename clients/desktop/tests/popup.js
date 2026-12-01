// Shared helpers for driving the desktop popup in a browser (Playwright).
const path = require('node:path');

const ROOT = path.resolve(__dirname, '..');

async function open(browser, opts = {}) {
  const ctx = await browser.newContext({
    viewport: { width: opts.width || 900, height: 760 },
    colorScheme: opts.colorScheme || 'light',
  });
  await ctx.addInitScript(`window.__opts = ${JSON.stringify(opts)};`);
  await ctx.addInitScript({ path: path.join(ROOT, 'tests/mock-tauri.js') });
  const page = await ctx.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  await page.goto('file://' + path.join(ROOT, 'ui/index.html'));
  await page.addStyleTag({ content: 'html{background:#7d8088 !important}' });
  await page.waitForFunction(() => window.__calls.some((c) => c[0] === 'list_conversations'));
  page.errors = errors;
  return page;
}

async function ask(page, text) {
  await page.fill('#input', text);
  await page.press('#input', 'Enter');
}

async function waitIdle(page) {
  await page.waitForFunction(() => document.getElementById('stop').hidden && !document.querySelector('.msg.streaming'));
}

module.exports = { open, ask, waitIdle };
