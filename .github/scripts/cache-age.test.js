// SPDX-License-Identifier: GPL-3.0-only
// Runs cache-age.sh on made-up build folders, and looks at the jobs that save a Cargo cache.

'use strict';

const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');

const SCRIPT = path.join(__dirname, 'cache-age.sh');
const DAY = 24 * 3600 * 1000;

test('every file and folder of a build folder has one time, which is the present one', (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cache-age-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const files = ['target/ci/build/serde/a/out/libserde.rlib', 'engine/target/ci/build/bevy/b/out/lib bevy.rlib'];
  const outside = path.join(root, 'engine/src/lib.rs');
  for (const [index, name] of [...files, 'engine/src/lib.rs'].entries()) {
    const file = path.join(root, name);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, name);
    const old = new Date(Date.now() - (10 + index) * DAY);
    fs.utimesSync(file, old, old);
  }
  const before = fs.statSync(outside).mtimeMs;
  const start = Date.now();
  execFileSync('bash', [SCRIPT], { cwd: root });

  const times = new Set();
  for (const dir of ['target', 'engine/target']) {
    times.add(fs.statSync(path.join(root, dir)).mtimeMs);
    for (const name of fs.readdirSync(path.join(root, dir), { recursive: true })) {
      times.add(fs.statSync(path.join(root, dir, name)).mtimeMs);
    }
  }
  assert.equal(times.size, 1);
  assert.ok(Math.abs([...times][0] - start) < 60 * 1000);
  assert.equal(fs.statSync(outside).mtimeMs, before);
});

test('without a build folder there is nothing to do', (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cache-age-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  assert.equal(execFileSync('bash', [SCRIPT], { cwd: root, encoding: 'utf8' }), '');
});
