// SPDX-License-Identifier: GPL-3.0-only
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { checkFile, checkFolder, sniff } = require('./packaging-guard.js');

test('the formats of a game are refused by extension', () => {
  for (const ext of ['esm', 'esp', 'bsa', 'nif', 'kf', 'dds', 'ogg', 'wav', 'mp3', 'lip', 'bik', 'fos']) {
    const findings = checkFile(`mods/file.${ext}`, Buffer.alloc(0));
    assert.ok(findings.length > 0, `.${ext} passes`);
    assert.match(findings[0], new RegExp(`\\.${ext}`));
  }
});

test('an image is refused; a package carries none', () => {
  for (const ext of ['png', 'jpg', 'svg', 'ico']) {
    assert.ok(checkFile(`picture.${ext}`, Buffer.alloc(0)).some((f) => f.includes('image')), `.${ext}`);
  }
});

test('the first bytes of a game file are refused, whatever the name', () => {
  assert.equal(sniff(Buffer.from('BSA\x00', 'latin1')), 'game archive (BSA)');
  assert.equal(sniff(Buffer.from('TES4', 'latin1')), 'game plugin');
  assert.equal(sniff(Buffer.from('DDS \x7c', 'latin1')), 'texture (DDS)');
  assert.equal(sniff(Buffer.from('OggS', 'latin1')), 'audio (Ogg)');
  assert.equal(sniff(Buffer.from('RIFF\x00\x00\x00\x00WAVE', 'latin1')), 'audio (WAV)');
  assert.equal(sniff(Buffer.from('BINK', 'latin1')), 'movie (Bink)');
  assert.ok(checkFile('data/bin', Buffer.from('TES4', 'latin1')).some((f) => f.includes('game plugin')));
});

test('the first bytes of a picture are refused', () => {
  assert.equal(sniff(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])), 'image');
  assert.equal(sniff(Buffer.from([0xff, 0xd8, 0xff, 0xe0])), 'image');
  assert.equal(sniff(Buffer.from('GIF89a', 'latin1')), 'image');
});

test('the project’s own programs and texts pass', () => {
  // An ELF program, a PE program and a Mach-O program: the project's own binaries.
  assert.deepEqual(checkFile('raul', Buffer.from([0x7f, 0x45, 0x4c, 0x46])), []);
  assert.deepEqual(checkFile('raul.exe', Buffer.from('MZ', 'latin1')), []);
  assert.deepEqual(checkFile('nvengine', Buffer.from([0xcf, 0xfa, 0xed, 0xfe])), []);
  assert.deepEqual(checkFile('LICENSE.txt', Buffer.from('GNU GENERAL PUBLIC LICENSE', 'latin1')), []);
  assert.deepEqual(checkFile('INSTALLED-FILES.sha256', Buffer.from('abc123  raul\n', 'latin1')), []);
  assert.deepEqual(checkFile('THIRD-PARTY.txt', Buffer.from('serde 1.0.0 MIT', 'latin1')), []);
});

test('a folder is walked and every refused file is named', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'guard-test-'));
  try {
    fs.mkdirSync(path.join(dir, 'mods'));
    fs.writeFileSync(path.join(dir, 'raul'), Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
    fs.writeFileSync(path.join(dir, 'LICENSE.txt'), 'text');
    fs.writeFileSync(path.join(dir, 'mods', 'plugin.esp'), 'TES4');
    fs.writeFileSync(path.join(dir, 'mods', 'notes.txt'), 'plain');
    const findings = checkFolder(dir);
    // The .esp extension and the TES4 bytes are two findings of the same file.
    assert.equal(findings.length, 2);
    assert.ok(findings.every((f) => f.includes('mods/plugin.esp')));
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a clean folder has no finding', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'guard-test-'));
  try {
    fs.writeFileSync(path.join(dir, 'raul'), Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
    fs.writeFileSync(path.join(dir, 'OWNERSHIP.md'), 'text');
    assert.deepEqual(checkFolder(dir), []);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
