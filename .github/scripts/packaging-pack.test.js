// SPDX-License-Identifier: GPL-3.0-only
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { execFileSync } = require('node:child_process');
const { baseName, stage, sha256 } = require('./packaging-pack.js');
const { gather } = require('./packaging-licenses.js');

/** The lists of licences that a build writes, each with one made-up item. */
function madeUpLists() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-lists-'));
  return ['crates.json', 'window-crates.json', 'npm.json'].map((name) => {
    fs.writeFileSync(path.join(dir, name), JSON.stringify([{ name: 'made-up', version: '1.0.0', license: 'MIT', texts: ['a text'] }]));
    return path.join(dir, name);
  });
}

/** A repository root with the files a package needs, in a temporary folder. */
function madeUpRoot() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-test-'));
  fs.writeFileSync(path.join(root, 'LICENSE'), 'GNU GENERAL PUBLIC LICENSE\n');
  fs.writeFileSync(path.join(root, 'LEGAL.md'), 'Playing needs a purchased copy.\n');
  // The system files every package carries.
  for (const system of ['linux', 'windows', 'macos']) {
    const dir = path.join(root, '.github', 'packaging', system);
    fs.mkdirSync(dir, { recursive: true });
    fs.writeFileSync(path.join(dir, 'README.txt'), `read-me for ${system}\n`);
  }
  fs.writeFileSync(path.join(root, '.github', 'packaging', 'linux', 'install.sh'), '#!/bin/sh\n');
  fs.writeFileSync(path.join(root, '.github', 'packaging', 'linux', 'raul-desktop.desktop'), '[Desktop Entry]\n');
  return root;
}

test('the base name is the file name without the format', () => {
  assert.equal(baseName('raul', '0.1.0', 'linux', 'x86_64', 'tar.gz'), 'raul-0.1.0-linux-x86_64');
  assert.equal(baseName('raul', '0.1.0', 'windows', 'x86_64', 'zip'), 'raul-0.1.0-windows-x86_64');
});

test('the staging folder of raul holds both programs, the licences, the system files and the checksums', () => {
  const root = madeUpRoot();
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-out-'));
  const cli = path.join(out, 'raul');
  const window = path.join(out, 'raul-desktop');
  fs.writeFileSync(cli, Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
  fs.writeFileSync(window, Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
  try {
    const folder = stage({
      root, product: 'raul', version: '0.1.0', system: 'linux', arch: 'x86_64', format: 'tar.gz',
      binaries: { raul: cli, 'raul-desktop': window }, out, lists: madeUpLists(),
    });
    assert.equal(path.basename(folder), 'raul-0.1.0-linux-x86_64');
    for (const name of ['raul', 'raul-desktop', 'LICENSE.txt', 'OWNERSHIP.md', 'install.sh', 'README.txt', 'raul-desktop.desktop', 'INSTALLED-FILES.sha256']) {
      assert.ok(fs.existsSync(path.join(folder, name)), `${name} is missing`);
    }
    // The checksums name every file but themselves, with the right digest.
    const sums = fs.readFileSync(path.join(folder, 'INSTALLED-FILES.sha256'), 'utf8').trim().split('\n');
    assert.equal(sums.length, 8);
    const line = sums.find((each) => each.endsWith('  raul'));
    assert.ok(line, 'raul is in the checksums');
    assert.equal(line.split(' ')[0], sha256(path.join(folder, 'raul')));
    assert.ok(sums.some((each) => each.endsWith('  raul-desktop')), 'raul-desktop is in the checksums');
    assert.ok(!sums.some((each) => each.includes('INSTALLED-FILES')), 'the list does not name itself');
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
    fs.rmSync(out, { recursive: true, force: true });
  }
});

test('the staging folder of nvengine holds the engine and the common files', () => {
  const root = madeUpRoot();
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-out-'));
  const engine = path.join(out, 'nvengine');
  fs.writeFileSync(engine, Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
  try {
    const folder = stage({
      root, product: 'nvengine', version: '0.1.0', system: 'linux', arch: 'x86_64', format: 'tar.gz',
      binaries: { nvengine: engine }, out, lists: madeUpLists(),
    });
    for (const name of ['nvengine', 'LICENSE.txt', 'OWNERSHIP.md', 'install.sh', 'README.txt', 'INSTALLED-FILES.sha256']) {
      assert.ok(fs.existsSync(path.join(folder, name)), `${name} is missing`);
    }
    assert.ok(!fs.existsSync(path.join(folder, 'raul')), 'no command line in the engine package');
    assert.ok(!fs.existsSync(path.join(folder, 'raul-desktop.desktop')), 'no desktop entry in the engine package');
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
    fs.rmSync(out, { recursive: true, force: true });
  }
});

test('a file of a game in the package stops the staging', () => {
  const root = madeUpRoot();
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-out-'));
  const engine = path.join(out, 'nvengine');
  fs.writeFileSync(engine, Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
  try {
    const folder = stage({
      root, product: 'nvengine', version: '0.1.0', system: 'linux', arch: 'x86_64', format: 'tar.gz',
      binaries: { nvengine: engine }, out, lists: madeUpLists(),
    });
    fs.writeFileSync(path.join(folder, 'mod.esp'), 'TES4');
    // Re-checking the folder refuses the plugin.
    const { checkFolder } = require('./packaging-guard.js');
    const findings = checkFolder(folder);
    assert.ok(findings.some((f) => f.includes('mod.esp')));
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
    fs.rmSync(out, { recursive: true, force: true });
  }
});

test('the third-party text comes from the lists of licences', () => {
  const root = madeUpRoot();
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-out-'));
  const engine = path.join(out, 'nvengine');
  fs.writeFileSync(engine, Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
  // A crate with a licence file beside its manifest.
  const crateDir = path.join(out, 'serde-1.0.0');
  fs.mkdirSync(crateDir, { recursive: true });
  fs.writeFileSync(path.join(crateDir, 'LICENSE-MIT'), 'MIT licence text\n');
  fs.writeFileSync(path.join(crateDir, 'Cargo.toml'), '[package]\nname = "serde"\n');
  const list = path.join(out, 'crates.json');
  fs.writeFileSync(list, JSON.stringify(gather('crates', {
    packages: [
      { id: 'raul', name: 'raul', version: '0.1.0', license: 'GPL-3.0-only', source: null },
      {
        id: 'serde', name: 'serde', version: '1.0.0', license: 'MIT',
        source: 'registry+https://example.test',
        manifest_path: path.join(crateDir, 'Cargo.toml'),
      },
    ],
    resolve: { root: 'raul', nodes: [{ id: 'raul', deps: [{ pkg: 'serde' }] }, { id: 'serde', deps: [] }] },
  }, 'raul')));
  try {
    const folder = stage({
      root, product: 'nvengine', version: '0.1.0', system: 'linux', arch: 'x86_64', format: 'tar.gz',
      binaries: { nvengine: engine }, out, lists: [list],
    });
    const text = fs.readFileSync(path.join(folder, 'THIRD-PARTY.txt'), 'utf8');
    assert.ok(text.includes('MIT licence text'), 'the licence text is in');
    assert.ok(text.includes('serde 1.0.0'), 'the crate is named');
    assert.ok(!text.includes('raul 0.1.0'), 'our own crate is not listed');
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
    fs.rmSync(out, { recursive: true, force: true });
  }
});

test('two archives of the same files are the same, and hold long names, modes and the folder', () => {
  const { archive } = require('./packaging-pack.js');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-tar-'));
  try {
    const folder = path.join(dir, 'raul-0.1.0-linux-x86_64');
    const long = path.join('NOTICES', 'a'.repeat(60), 'b'.repeat(60));
    fs.mkdirSync(path.dirname(path.join(folder, long)), { recursive: true });
    fs.writeFileSync(path.join(folder, long), 'a notice\n');
    fs.writeFileSync(path.join(folder, 'raul'), 'a program\n', { mode: 0o755 });
    process.env.SOURCE_DATE_EPOCH = '1700000000';
    const first = fs.readFileSync(archive(folder, 'tar.gz', dir));
    fs.utimesSync(path.join(folder, 'raul'), new Date(), new Date(0));
    assert.deepEqual(fs.readFileSync(archive(folder, 'tar.gz', dir)), first);
    const into = path.join(dir, 'unpacked');
    fs.mkdirSync(into);
    execFileSync('tar', ['-xzf', path.join(dir, 'raul-0.1.0-linux-x86_64.tar.gz'), '-C', into]);
    const unpacked = path.join(into, 'raul-0.1.0-linux-x86_64');
    assert.equal(fs.readFileSync(path.join(unpacked, long), 'utf8'), 'a notice\n');
    assert.equal(fs.statSync(path.join(unpacked, 'raul')).mtimeMs, 1700000000000);
    if (process.platform !== 'win32') assert.ok(fs.statSync(path.join(unpacked, 'raul')).mode & 0o100, 'raul can be run');
  } finally {
    delete process.env.SOURCE_DATE_EPOCH;
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the list of files has the form that the update of Raul reads (crates/raul-core/src/selfupdate/extract.rs)', () => {
  const { INVENTORY, writeInventory, checkInventory } = require('./packaging-inventory.js');
  const reader = fs.readFileSync(path.join(__dirname, '..', '..', 'crates', 'raul-core', 'src', 'selfupdate', 'extract.rs'), 'utf8');
  assert.ok(reader.includes(`pub const INVENTORY: &str = "${INVENTORY}";`), 'the name the update looks for');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-inventory-'));
  try {
    fs.mkdirSync(path.join(dir, 'NOTICES', 'one'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'raul'), 'a program\n');
    fs.writeFileSync(path.join(dir, 'NOTICES', 'one', 'LICENSE'), 'a notice\n');
    writeInventory(dir);
    const lines = fs.readFileSync(path.join(dir, INVENTORY), 'utf8');
    assert.match(lines, /^([0-9a-f]{64}  [^\\:\r\n]+\n)+$/, 'a hash, two spaces, a path with /, a line feed');
    assert.deepEqual(lines.trim().split('\n').map((line) => line.slice(66)), ['NOTICES/one/LICENSE', 'raul'], 'every file, not itself');
    checkInventory(dir);
    fs.writeFileSync(path.join(dir, 'unlisted'), 'more\n');
    assert.throws(() => checkInventory(dir), /does not match/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a zip that cannot be written names the limit', () => {
  const { archive, zipLimits } = require('./packaging-pack.js');
  assert.throws(() => zipLimits(65536, 0), /at most 65,535 files/);
  assert.throws(() => zipLimits(1, 2 ** 32), /at most 4 GiB/);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pack-limit-'));
  try {
    const folder = path.join(dir, 'raul');
    fs.mkdirSync(folder);
    process.env.SOURCE_DATE_EPOCH = '1';
    assert.throws(() => archive(folder, 'zip', dir), /before 1980/);
  } finally {
    delete process.env.SOURCE_DATE_EPOCH;
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
