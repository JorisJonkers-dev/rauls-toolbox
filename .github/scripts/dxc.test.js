// SPDX-License-Identifier: GPL-3.0-only
//
// Unit tests of dxc.sh, with a made-up Windows SDK. Run:
// node --test .github/scripts/dxc.test.js

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const SCRIPT = path.join(__dirname, 'dxc.sh');

/** A folder that goes away with the test. */
function folder(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'dxc-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

/** Runs dxc.sh in `cwd` with the given environment; returns status, stdout and stderr. */
function run(t, args, cwd, env) {
  const dir = folder(t);
  const files = {
    GITHUB_ENV: path.join(dir, 'env'),
    GITHUB_PATH: path.join(dir, 'path'),
    RUNNER_TEMP: path.join(dir, 'temp'),
  };
  for (const file of [files.GITHUB_ENV, files.GITHUB_PATH]) fs.writeFileSync(file, '');
  fs.mkdirSync(files.RUNNER_TEMP, { recursive: true });
  const result = spawnSync('bash', [SCRIPT, ...args], {
    cwd,
    encoding: 'utf8',
    env: { ...process.env, ...files, ...env },
  });
  const read = (name) => fs.readFileSync(files[name], 'utf8');
  return { ...result, env: read('GITHUB_ENV'), path: read('GITHUB_PATH'), temp: files.RUNNER_TEMP };
}

/** A made-up SDK with a bin folder that holds the given versions, each with the named files. */
function sdk(t, versions) {
  const root = folder(t);
  for (const [version, files] of Object.entries(versions)) {
    const dir = path.join(root, 'bin', version, 'x64');
    fs.mkdirSync(dir, { recursive: true });
    for (const [name, content] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), content);
    }
  }
  return root;
}

test('the newest pair of the SDK is copied, put on PATH and set for the next steps', (t) => {
  const root = sdk(t, {
    '10.0.22621.0': { 'dxcompiler.dll': 'old compiler', 'dxil.dll': 'old il' },
    '10.0.26100.0': { 'dxcompiler.dll': 'new compiler', 'dxil.dll': 'new il' },
  });
  const work = folder(t);
  const result = run(t, [], work, { DXC_SDK: root });
  assert.equal(result.status, 0, result.stderr);
  const dest = path.join(result.temp, 'dxc');
  assert.equal(fs.readFileSync(path.join(dest, 'dxcompiler.dll'), 'utf8'), 'new compiler');
  assert.equal(fs.readFileSync(path.join(dest, 'dxil.dll'), 'utf8'), 'new il');
  assert.match(result.path, new RegExp(dest.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
  assert.match(result.env, /^WGPU_DX12_COMPILER=Dxc$/m);
  const lines = result.stdout.trim().split('\n');
  assert.equal(lines.length, 1, result.stdout);
  assert.match(lines[0], /10\.0\.26100\.0/);
});

test('a newest folder without dxil.dll is skipped for an older complete pair', (t) => {
  const root = sdk(t, {
    '10.0.22621.0': { 'dxcompiler.dll': 'old compiler', 'dxil.dll': 'old il' },
    '10.0.26100.0': { 'dxcompiler.dll': 'new compiler' },
  });
  const result = run(t, [], folder(t), { DXC_SDK: root });
  assert.equal(result.status, 0, result.stderr);
  const dest = path.join(result.temp, 'dxc');
  assert.equal(fs.readFileSync(path.join(dest, 'dxcompiler.dll'), 'utf8'), 'old compiler');
  assert.match(result.stdout, /10\.0\.22621\.0/);
});

test('without a dxcompiler.dll the job goes on with the old compiler and says so in one line', (t) => {
  for (const root of [sdk(t, {}), path.join(folder(t), 'no-such-sdk')]) {
    const result = run(t, [], folder(t), { DXC_SDK: root });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.env, '');
    assert.equal(result.path, '');
    const lines = result.stdout.trim().split('\n');
    assert.equal(lines.length, 1, result.stdout);
    assert.match(lines[0], /go on with the old compiler/);
  }
});

test('a folder without a version is not taken for the newest', (t) => {
  const root = sdk(t, {
    '10.0.26100.0': { 'dxcompiler.dll': 'new compiler', 'dxil.dll': 'new il' },
  });
  const bare = path.join(root, 'bin', 'x64');
  fs.mkdirSync(bare, { recursive: true });
  for (const name of ['dxcompiler.dll', 'dxil.dll']) fs.writeFileSync(path.join(bare, name), 'of no version');
  const result = run(t, [], folder(t), { DXC_SDK: root });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(fs.readFileSync(path.join(result.temp, 'dxc', 'dxcompiler.dll'), 'utf8'), 'new compiler');
});
