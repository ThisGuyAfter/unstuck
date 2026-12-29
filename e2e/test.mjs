// Run after `trunk build` in crates/web. Needs playwright and python3.
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import assert from 'node:assert/strict';

const url = 'http://localhost:8765/';
const server = spawn('python3', ['-m', 'http.server', '8765', '-d', 'crates/web/dist'], { stdio: 'ignore' });
const browser = await chromium.launch();
try {
  for (let i = 0; i < 50; i++) {
    if (await fetch(url).catch(() => null)) break;
    await new Promise(r => setTimeout(r, 100));
  }
  const page = await browser.newPage();
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('dialog', d => d.accept());
  await page.goto(url);

  const current = page.locator('section p').first();
  await page.getByLabel('What are you stuck on?').fill('do laundry');
  await page.getByRole('button', { name: 'Break it down' }).click();
  assert.match(await current.textContent(), /^Gather the clothes/);
  assert.equal(await page.getByRole('timer').textContent(), '4:00');
  await page.getByRole('button', { name: 'Start timer' }).click();
  await page.getByRole('timer').filter({ hasText: '3:5' }).waitFor();
  await page.getByRole('button', { name: 'Done' }).click();
  assert.match(await current.textContent(), /^Separate only/);
  console.log('ok: breakdown, timer, done');

  const dump = () => page.evaluate(() => new Promise(ok => {
    const r = indexedDB.open('unstuck-rust');
    r.onsuccess = () => {
      if (!r.result.objectStoreNames.contains('kv')) return ok('no store');
      const g = r.result.transaction('kv').objectStore('kv').get('unstuck.rust.state');
      g.onsuccess = () => ok(String(g.result).slice(0, 300));
    };
  }));
  // Saving is asynchronous, so wait for the write before reloading.
  for (let i = 0; !(await dump()).includes('"done":true'); i++) {
    assert(i < 50, 'Done was never saved');
    await page.waitForTimeout(100);
  }
  await page.reload();
  await current.filter({ hasText: 'Separate only' }).waitFor();
  console.log('ok: saved across reload');

  await page.getByText('Import a beta backup').click();
  const backup = { tasks: [{ id: 'a', title: 'From the beta', done: false }] };
  await page.locator('input[accept*=json]').setInputFiles({
    name: 'unstuck-backup.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(backup)),
  });
  await current.filter({ hasText: 'From the beta' }).waitFor();
  console.log('ok: import');

  await page.getByText('Routines', { exact: true }).click();
  await page.getByLabel('Routine name').fill('Bedtime');
  await page.getByLabel('Routine steps').fill('Charge phone\nBrush teeth');
  await page.getByRole('button', { name: 'Save routine' }).click();
  await page.getByRole('button', { name: 'Add its steps' }).click();
  await page.getByText('Brain dump', { exact: true }).click();
  await page.getByLabel('Everything on your mind').fill('Ring the bank\nabout the card');
  await page.getByRole('button', { name: 'Save brain dump' }).click();
  for (const next of ['Charge phone', 'Brush teeth', 'Ring the bank']) {
    await page.getByRole('button', { name: 'Done' }).click();
    await current.filter({ hasText: next }).waitFor();
  }
  console.log('ok: routines and brain dump');

  await page.getByText('Room reset', { exact: true }).click();
  const png = { name: 'room.png', mimeType: 'image/png', buffer: Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64') };
  await page.getByLabel('Before photo').setInputFiles(png);
  await page.getByRole('img', { name: 'Before' }).waitFor();
  await page.getByLabel('Which room?').selectOption({ label: 'Kitchen' });
  await page.getByRole('button', { name: 'Add room steps' }).click();
  await page.getByText('Added to your steps.').waitFor();
  await page.getByRole('button', { name: 'Done' }).click();
  await current.filter({ hasText: 'Collect dishes' }).waitFor();
  console.log('ok: room reset');

  for (const file of ['manifest.webmanifest', 'icon.svg', 'icon-180.png', 'icon-192.png', 'icon-512.png']) {
    assert((await fetch(url + file)).ok, file);
  }
  console.log('ok: manifest and icons');

  await page.waitForFunction(async () =>
    (await (await caches.open('unstuck-rust-v1')).keys()).some(r => r.url.endsWith('.wasm')));
  server.kill();
  await new Promise(r => server.once('exit', r));
  await page.reload();
  await current.filter({ hasText: 'Collect dishes' }).waitFor();
  console.log('ok: opens with the server gone');
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
  server.kill();
}
