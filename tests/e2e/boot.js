'use strict';
// Shared boot and sign-in for admin screenshot tests. Boots the real stack from
// target/debug, does first-run setup over the admin HTTP API, makes deterministic
// traffic (mock LLM), and returns { base }. Call stop() to tear it down.
const { spawn, spawnSync, execFileSync } = require('node:child_process');
const fs = require('node:fs');
const net = require('node:net');
const os = require('node:os');
const path = require('node:path');
const { freePort } = require('./ports');

const ROOT = path.resolve(__dirname, '../..');
const PASSWORD = 'correct horse battery';
const AUDIT_PASS = 'correct horse battery staple 42';
const BACKUP_PASS = 'shots backup passphrase, its own 1';

let dataDir;
const children = [];
let forwarder;

function stop() {
  for (const c of children) c.kill();
  children.length = 0;
  if (forwarder) { forwarder.close(); forwarder = undefined; }
  if (dataDir) {
    spawnSync('chmod', ['-R', 'u+rwx', dataDir]);
    fs.rmSync(dataDir, { recursive: true, force: true });
    dataDir = undefined;
  }
}

async function waitForPort(port) {
  for (let i = 0; i < 100; i++) {
    const ok = await new Promise((r) => {
      const c = net.connect(port, '127.0.0.1', () => { c.end(); r(true); });
      c.on('error', () => r(false));
    });
    if (ok) return;
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error('port ' + port + ' never opened');
}

// Boots the real stack and makes the traffic. Returns the admin's base URL.
async function bootStack() {
  const [api, adminPort, serverApiPort, mockPort] = [await freePort(), await freePort(), await freePort(), await freePort()];
  dataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'tetera-page-shots-'));
  const data = dataDir;
  const d = {
    serverData: path.join(data, 'data'), serverSecrets: path.join(data, 'data', 'secrets'),
    adminData: path.join(data, 'admin-data'), adminSecrets: path.join(data, 'admin-secrets'),
    creds: path.join(data, 'credentials'), run: path.join(data, 'run'),
  };
  for (const dir of [d.run, path.join(data, 'audit'), path.join(data, 'backup'), path.join(data, 'alerter-data'), path.join(data, 'cpa-config')]) {
    fs.mkdirSync(dir, { recursive: true });
  }
  execFileSync(path.join(ROOT, 'target/debug/tetera-bootstrap'), [], { env: { ...process.env, TETERA_BOOTSTRAP_ROOT: d.creds }, stdio: 'inherit' });
  const sock = path.join(d.run, 'admin.sock');
  const run = (cmd, argv, env) => {
    const c = spawn(cmd, argv, { env: { ...process.env, ...env }, stdio: 'ignore' });
    children.push(c);
    return c;
  };

  const [gatewayAdminPort, gatewayServerPort, auditPort, alerterAuditorPort, alerterAdminPort, ntfyPort, smtpPort, smtpSeenPort, releasesPort, cpaPort] = await Promise.all(Array.from({ length: 10 }, freePort));
  run('python3', ['-u', path.join(ROOT, 'tests/e2e/mock_llm.py'), String(mockPort)], {});
  run(path.join(ROOT, 'target/debug/tetera-auditor'), [], { TETERA_AUDIT_API_ADDR: '127.0.0.1:' + auditPort, TETERA_AUDIT_DIR: path.join(data, 'audit'), TETERA_AUDITOR_TOKEN_DIR: path.join(d.creds, 'auditor-token') });
  run('python3', ['-u', path.join(ROOT, 'tests/e2e/ntfy_sink.py'), String(ntfyPort)], {});
  run('python3', ['-u', path.join(ROOT, 'tests/e2e/smtp_sink.py'), String(smtpPort), String(smtpSeenPort)], {});
  run('python3', ['-u', path.join(ROOT, 'tests/e2e/releases_mock.py'), String(releasesPort)], {});
  await waitForPort(releasesPort);
  run(path.join(ROOT, 'target/debug/tetera-alerter'), [], {
    TETERA_ALERTER_AUDITOR_ADDR: '127.0.0.1:' + alerterAuditorPort, TETERA_ALERTER_ADMIN_ADDR: '127.0.0.1:' + alerterAdminPort,
    TETERA_ALERTER_TOKEN_DIR: path.join(d.creds, 'alerter-token'), TETERA_ALERTER_DATA_DIR: path.join(data, 'alerter-data'),
    TETERA_ALERTER_RELEASES_URL: 'http://127.0.0.1:' + releasesPort + '/repos/Thewuuryar/tetera/releases/latest',
    TETERA_AUDIT_API_URL: 'http://127.0.0.1:' + auditPort,
  });
  run(path.join(ROOT, 'target/debug/tetera-model-gateway'), [], {
    TETERA_GATEWAY_SERVER_ADDR: '127.0.0.1:' + gatewayServerPort, TETERA_GATEWAY_ADMIN_ADDR: '127.0.0.1:' + gatewayAdminPort,
    TETERA_GATEWAY_TOKEN_DIR: path.join(d.creds, 'model-gateway-token'), TETERA_AUDIT_API_URL: 'http://127.0.0.1:' + auditPort,
  });
  run(path.join(ROOT, 'target/debug/tetera-admin'), [], {
    TETERA_ADMIN_SOCKET: sock, TETERA_ADMIN_DATA_DIR: d.adminData, TETERA_ADMIN_SECRETS_DIR: d.adminSecrets,
    TETERA_ADMIN_TOKEN_DIR: path.join(d.creds, 'admin-token'), TETERA_SERVER_API_URL: 'http://127.0.0.1:' + serverApiPort,
    TETERA_GATEWAY_URL: 'http://127.0.0.1:' + gatewayAdminPort, TETERA_AUDIT_API_URL: 'http://127.0.0.1:' + auditPort,
    TETERA_ALERTER_URL: 'http://127.0.0.1:' + alerterAdminPort, TETERA_PUBLIC_URL: 'http://localhost:' + api,
    TETERA_BACKUP_DIR: path.join(data, 'backup'),
    TETERA_CPA_CONFIG_DIR: path.join(data, 'cpa-config'), TETERA_CPA_URL: 'http://127.0.0.1:' + cpaPort,
  });
  for (let i = 0; i < 100 && !fs.existsSync(sock); i++) await new Promise((r) => setTimeout(r, 50));
  forwarder = net.createServer((c) => {
    const u = net.connect(sock);
    c.pipe(u); u.pipe(c);
    c.on('error', () => u.destroy());
    u.on('error', () => c.destroy());
  }).on('error', (e) => { console.error('forwarder cannot listen on ' + adminPort + ': ' + e.message); process.exit(1); }).listen(adminPort, '127.0.0.1');
  run(path.join(ROOT, 'target/debug/tetera-server'), [], {
    TETERA_CLIENT_API_ADDR: '127.0.0.1:' + api, TETERA_SERVER_API_ADDR: '127.0.0.1:' + serverApiPort,
    TETERA_SERVER_TOKEN_HASH_FILE: path.join(d.creds, 'server-token', 'accept', 'admin-server.sha256'),
    TETERA_DATA_DIR: d.serverData, TETERA_SECRETS_DIR: d.serverSecrets, TETERA_AUDIT_DIR: path.join(data, 'audit'),
    TETERA_SERVER_TOKEN_DIR: path.join(d.creds, 'server-token'), TETERA_GATEWAY_URL: 'http://127.0.0.1:' + gatewayServerPort, TETERA_AUDIT_API_URL: 'http://127.0.0.1:' + auditPort,
  });
  await Promise.all([waitForPort(adminPort), waitForPort(api), waitForPort(mockPort)]);

  // First-run setup over the admin API, so the browser lands in the app.
  const base = `http://127.0.0.1:${adminPort}`;
  const H = { 'x-tetera-admin': '1', 'content-type': 'application/json' };
  let cookie = '';
  const admin = async (method, p, body) => {
    const r = await fetch(base + p, { method, headers: { ...H, cookie }, body: body === undefined ? undefined : JSON.stringify(body) });
    const sc = r.headers.get('set-cookie'); if (sc) cookie = sc.split(';')[0];
    const t = await r.text();
    return { status: r.status, body: t ? JSON.parse(t) : null };
  };
  await admin('POST', '/api/admin/v1/session', { username: 'admin', password: 'admin' });
  await admin('PUT', '/api/admin/v1/password', { current: 'admin', new: PASSWORD });
  await admin('PUT', '/api/admin/v1/setup/audit-key', { passphrase: AUDIT_PASS, confirm: AUDIT_PASS });
  const bk = await admin('PUT', '/api/admin/v1/setup/backup-key', { passphrase: BACKUP_PASS, confirm: BACKUP_PASS });
  if (bk.status >= 300) console.warn('backup key setup returned ' + bk.status + ' (the Backup page may show its setup step)');
  const mock = `http://127.0.0.1:${mockPort}/v1`;
  const mk = (name, extra = {}) => admin('POST', '/api/admin/v1/providers', { name, type: 'openai', base_url: mock, model: 'mock-model', api_key: 'sk-x', ...extra });
  await mk('Primary mock', { price_in: 2.5, price_out: 10 });
  await mk('Backup provider with a really quite long display name to test wrapping', { model: 'm-backup-model-with-a-long-name', price_in: 1, price_out: 4 });
  const providers = (await admin('GET', '/api/admin/v1/providers')).body;
  const pid = (n) => providers.find((p) => p.name.startsWith(n)).id;
  await admin('PUT', '/api/admin/v1/catalog', {
    models: [{ provider_id: pid('Primary'), model: 'mock-model' }, { provider_id: pid('Backup'), model: 'm-backup-model-with-a-long-name' }],
    default: pid('Primary') + '/mock-model',
  });
  await admin('PUT', '/api/admin/v1/settings', { system_prompt: 'x', display: (await admin('GET', '/api/admin/v1/settings')).body.display });
  await admin('POST', '/api/admin/v1/users', { name: 'shots' }).then(async (u) => {
    const pairing = (await admin('POST', '/api/admin/v1/users/' + u.body.id + '/pairing-keys', { name: 'shots' })).body.pairing;
    const { code } = JSON.parse(Buffer.from(pairing.slice('tetera-pair:'.length), 'base64url').toString());
    const h = { 'content-type': 'application/json', 'x-tetera-client-version': '0.6.0' };
    const { token } = await (await fetch(`http://127.0.0.1:${api}/api/client/v1/pairings`, { method: 'POST', headers: h, body: JSON.stringify({ code }) })).json();
    const spaces = await (await fetch(`http://127.0.0.1:${api}/api/client/v1/spaces`, { headers: { ...h, authorization: 'Bearer ' + token } })).json();
    const space = spaces.find((s) => s.kind === 'personal').id;
    const chat = async (provider, text) => (await fetch(`http://127.0.0.1:${api}/api/client/v1/spaces/${space}/chat`, { method: 'POST', headers: { ...h, authorization: 'Bearer ' + token }, body: JSON.stringify({ model: provider + '/mock-model', text }) })).text();
    await new Promise((r) => setTimeout(r, 6000));
    await chat(pid('Primary'), 'hello there');
    await chat(pid('Primary'), 'a cached prompt about caching');
    await chat(pid('Primary'), 'hello 429once screenshot');
    await chat(pid('Primary'), 'please fail');
    await chat(pid('Primary'), 'another plain one');
    await new Promise((r) => setTimeout(r, 600));
  });
  return { base };
}

// Signs the given Playwright page into the admin.
async function signIn(page, base) {
  await page.goto(base + '/admin/');
  await page.fill('#password', PASSWORD);
  await page.click('#login-form button');
  await page.waitForSelector('#app:not([hidden])', { timeout: 15000 });
}

module.exports = { bootStack, stop, signIn };
