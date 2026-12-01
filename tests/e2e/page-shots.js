// Run: node tests/e2e/page-shots.js [outdir] [--docs]   (needs `cargo build` for target/debug, and playwright with Chromium)
//
// Not part of `npm test`. Boots the real stack (server, admin, auditor, model gateway, alerter, mock LLM) from
// target/debug, on a throwaway data directory, makes some traffic (a plain reply, one that needed a retry, one that
// fell back, a failure, a long provider name), signs in and visits every page in the admin's PAGE_SLUGS (read from
// /admin/constants.json) plus one reference article, at 1280 and 390 wide. Each visit saves one image:
// <outdir>/<slug with / as ->-1280.png and -390.png (default outdir: os.tmpdir()/page-shots, or the first argument).
//
// Each page must load (no HTTP error on the page or a 5xx from the admin, no JS exception, no #page-error message, the
// signed-in app shown), must not scroll sideways, and must not have text under SMALL_PX (the threshold the Audit
// screenshots used). The sideways and small-text checks run on every page and width. A table that scrolls inside its own
// box is a note, not a failure. The script exits 1 and prints every failing page, and exits 2 if the stack itself
// cannot start.
//
// --docs also saves four 1280-wide viewport shots into docs/reference/admin-ui/img/ for the reference pages. A PNG over
// DOCS_MAX_BYTES is saved as a JPEG instead, and the script says so. Commit those only after looking at them.
//
// Stray processes: the script kills the stack it started on exit (including on Ctrl-C). Check with
//   pgrep -af "target/debug/tetera-|page-shots"
// after a run; it should print nothing.
const { chromium } = require('playwright');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const boot = require('./boot');

const ROOT = path.resolve(__dirname, '../..');
const args = process.argv.slice(2);
const DOCS = args.includes('--docs');
const OUT = path.resolve(args.find((a) => !a.startsWith('--')) || path.join(os.tmpdir(), 'page-shots'));
const DOCS_DIR = path.join(ROOT, 'docs/reference/admin-ui/img');
const DOCS_MAX_BYTES = 150 * 1024;
// The docs set: the page slug (or reference article) and the image name it is saved as.
const DOCS_SHOTS = [
  ['home', 'home'],
  ['audit/calls', 'audit-calls'],
  ['general', 'general'],
  ['reference/settings/network', 'reference-network'],
];
const REFERENCE_ARTICLE = 'reference/settings/network';
const SMALL_PX = 11;
const WIDTHS = [[1280, 800], [390, 844]];

process.on('exit', () => boot.stop());
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => process.exit(130));

// Visits one page and returns what is wrong with it (an empty list is a pass). Saves the image to `file`.
async function visit(page, base, slug, file, docsFile) {
  const problems = [];
  const errors = [];
  const onError = (e) => errors.push('JS exception: ' + e.message.split('\n')[0]);
  const onResponse = (r) => {
    const u = new URL(r.url());
    if (r.status() >= 500 && (u.pathname.startsWith('/admin/') || u.pathname.startsWith('/api/admin/'))) errors.push(`HTTP ${r.status()} from ${u.pathname}`);
  };
  page.on('pageerror', onError);
  page.on('response', onResponse);
  try {
    const url = `${base}/admin/${slug}/`;
    const res = await page.goto(url, { waitUntil: 'load', timeout: 15000 });
    if (!res || res.status() >= 400) problems.push(`HTTP ${res ? res.status() : 'no response'} for the page`);
    await page.waitForSelector('#app:not([hidden])', { timeout: 15000 }).catch(() => problems.push('the signed-in app is not shown'));
    await page.waitForLoadState('networkidle', { timeout: 5000 }).catch(() => {});
    await page.waitForTimeout(400);
    const r = await page.evaluate((small) => {
      const out = { pageError: '', sideways: document.documentElement.scrollWidth - window.innerWidth, small: [], clipped: [], appHidden: !document.getElementById('app') || document.getElementById('app').hidden };
      const pe = document.getElementById('page-error');
      if (pe && !pe.hidden && pe.textContent.trim()) out.pageError = pe.textContent.trim().slice(0, 120);
      for (const n of document.querySelectorAll('#app *')) {
        if (n.offsetParent === null || !n.childNodes.length || ![...n.childNodes].some((c) => c.nodeType === 3 && c.textContent.trim())) continue;
        const fs = parseFloat(getComputedStyle(n).fontSize);
        if (fs < small) out.small.push(n.tagName.toLowerCase() + ' "' + n.textContent.trim().slice(0, 30) + '" ' + fs + 'px');
      }
      for (const n of document.querySelectorAll('.table-wrap')) if (n.scrollWidth > n.clientWidth + 1) out.clipped.push((n.querySelector('table')?.id || 'a table') + ' scrolls inside its box by ' + (n.scrollWidth - n.clientWidth) + 'px');
      return out;
    }, SMALL_PX);
    if (r.appHidden && !problems.length) problems.push('the signed-in app is not shown');
    if (r.pageError) problems.push('page error shown: ' + r.pageError);
    if (r.sideways > 1) problems.push(`the page scrolls sideways by ${r.sideways}px`);
    for (const s of r.small) problems.push(`text smaller than ${SMALL_PX}px: ${s}`);
    problems.push(...errors);
    await page.screenshot({ path: file, fullPage: true });
    if (docsFile) {
      await page.screenshot({ path: docsFile.png, type: 'png' });
      const size = fs.statSync(docsFile.png).size;
      if (size > DOCS_MAX_BYTES) {
        fs.rmSync(docsFile.png);
        await page.screenshot({ path: docsFile.jpg, type: 'jpeg', quality: 80 });
        console.log(`  docs: ${path.basename(docsFile.png)} was ${(size / 1024).toFixed(0)} KB, saved ${path.basename(docsFile.jpg)} instead`);
      }
    }
    return { problems, notes: r.clipped };
  } catch (e) {
    problems.push('did not load: ' + String(e.message).split('\n')[0]);
    return { problems, notes: [] };
  } finally {
    page.off('pageerror', onError);
    page.off('response', onResponse);
  }
}

(async () => {
  const { base } = await boot.bootStack();
  fs.mkdirSync(OUT, { recursive: true });
  if (DOCS) fs.mkdirSync(DOCS_DIR, { recursive: true });

  const browser = await chromium.launch();
  const failed = [];
  let shots = 0;
  let targets = [];
  try {
    for (const [width, height] of WIDTHS) {
      const label = String(width);
      const ctx = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 });
      const page = await ctx.newPage();
      await boot.signIn(page, base);
      if (targets.length === 0) {
        // The page list comes from the running admin, not from a copy here.
        const constants = await (await page.request.get(base + '/admin/constants.json')).json();
        const slugs = constants.PAGE_SLUGS;
        if (!Array.isArray(slugs) || slugs.length === 0) throw new Error('/admin/constants.json has no PAGE_SLUGS');
        targets = [...slugs, REFERENCE_ARTICLE];
        console.log(`${slugs.length} pages from constants.json, and the reference article ${REFERENCE_ARTICLE}`);
      }
      for (const slug of targets) {
        const name = slug.replace(/\//g, '-');
        const file = path.join(OUT, `${name}-${label}.png`);
        const docs = DOCS && width === 1280 && DOCS_SHOTS.find(([s]) => s === slug);
        const docsFile = docs ? { png: path.join(DOCS_DIR, `${docs[1]}.png`), jpg: path.join(DOCS_DIR, `${docs[1]}.jpg`) } : null;
        const { problems, notes } = await visit(page, base, slug, file, docsFile);
        shots++;
        for (const n of notes) console.log(`note  ${slug} at ${label}: ${n}`);
        if (problems.length) {
          failed.push(...problems.map((p) => `${slug} at ${label}: ${p}`));
          console.log(`FAIL  ${slug} at ${label}`);
        } else {
          console.log(`ok    ${slug} at ${label}`);
        }
      }
      await ctx.close();
    }
  } finally {
    await browser.close();
  }
  console.log(`\n${shots} screenshot(s) in ${OUT}`);
  if (failed.length) {
    console.log('\nProblems:');
    for (const f of failed) console.log('  ' + f);
    console.log(`\n${failed.length} problem(s)`);
    process.exit(1);
  }
  console.log('all pages loaded, none scrolls sideways, no text under ' + SMALL_PX + 'px');
  process.exit(0);
})().catch((e) => { console.error(e); process.exit(2); });
