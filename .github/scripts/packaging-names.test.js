// SPDX-License-Identifier: GPL-3.0-only
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const {
  PRODUCTS, PROGRAMS, SYSTEMS, ARCHS, MACOS_TARGETS, FORMATS,
  packageName, checksumName, programNames, packagesOf,
} = require('./packaging-names.js');

test('a name says the product, the version, the system and the processor', () => {
  assert.equal(packageName('raul', '0.1.0', 'linux', 'x86_64', 'tar.gz'), 'raul-0.1.0-linux-x86_64.tar.gz');
  assert.equal(packageName('nvengine', '0.2.1', 'windows', 'x86_64', 'zip'), 'nvengine-0.2.1-windows-x86_64.zip');
  assert.equal(packageName('raul', '0.1.0-rc.1', 'macos', 'universal', 'tar.gz'), 'raul-0.1.0-rc.1-macos-universal.tar.gz');
});

test('one package for each product: raul holds the command line and the window', () => {
  assert.deepEqual(PRODUCTS, ['raul', 'nvengine']);
  assert.deepEqual(PROGRAMS.raul, ['raul', 'raul-desktop']);
  assert.deepEqual(PROGRAMS.nvengine, ['nvengine']);
});

test('every product has a format on every system', () => {
  for (const product of PRODUCTS) {
    for (const system of SYSTEMS) {
      assert.ok(FORMATS[system][product].length > 0, `${product} on ${system}`);
      for (const arch of ARCHS[system]) {
        for (const format of FORMATS[system][product]) {
          const name = packageName(product, '1.2.3', system, arch, format);
          assert.ok(name.startsWith(`${product}-1.2.3-${system}-${arch}.`), name);
        }
      }
    }
  }
});

test('a product, system, processor or format that is not there is an error', () => {
  assert.throws(() => packageName('raul-desktop', '1.2.3', 'linux', 'x86_64', 'tar.gz'), /no product/);
  assert.throws(() => packageName('other', '1.2.3', 'linux', 'x86_64', 'tar.gz'), /no product/);
  assert.throws(() => packageName('raul', '1.2.3', 'plan9', 'x86_64', 'tar.gz'), /no system/);
  assert.throws(() => packageName('raul', '1.2.3', 'windows', 'aarch64', 'zip'), /no processor/);
  assert.throws(() => packageName('raul', '1.2.3', 'linux', 'x86_64', 'dmg'), /no format/);
  assert.throws(() => packageName('raul', 'one', 'linux', 'x86_64', 'tar.gz'), /not a version/);
  assert.throws(() => packageName('raul', '1.2', 'linux', 'x86_64', 'tar.gz'), /not a version/);
});

test('the checksum file is named for its system alone: each product has its own release', () => {
  assert.equal(checksumName('linux'), 'SHA256SUMS-linux');
  assert.equal(checksumName('windows'), 'SHA256SUMS-windows');
  assert.equal(checksumName('macos'), 'SHA256SUMS-macos');
  const names = new Set(SYSTEMS.map((system) => checksumName(system)));
  assert.equal(names.size, SYSTEMS.length, 'every system has its own name');
  assert.throws(() => checksumName('plan9'), /no system/);
});

test('macOS joins two targets into one universal binary', () => {
  assert.deepEqual(MACOS_TARGETS, ['aarch64-apple-darwin', 'x86_64-apple-darwin']);
  assert.deepEqual(ARCHS.macos, ['universal']);
});

test('the program files inside a package have the suffix of their system', () => {
  assert.deepEqual(programNames('raul', 'linux'), ['raul', 'raul-desktop']);
  assert.deepEqual(programNames('raul', 'windows'), ['raul.exe', 'raul-desktop.exe']);
  assert.deepEqual(programNames('raul', 'macos'), ['raul', 'raul-desktop']);
  assert.deepEqual(programNames('nvengine', 'linux'), ['nvengine']);
  assert.deepEqual(programNames('nvengine', 'windows'), ['nvengine.exe']);
  assert.throws(() => programNames('raul-desktop', 'linux'), /no product/);
});

test('packagesOf lists every package of one product on one system', () => {
  assert.deepEqual(packagesOf('raul', '0.1.0', 'linux').map(([, , name]) => name), ['raul-0.1.0-linux-x86_64.tar.gz']);
  assert.deepEqual(packagesOf('raul', '0.1.0', 'windows').map(([, , name]) => name), [
    'raul-0.1.0-windows-x86_64.zip',
    'raul-0.1.0-windows-x86_64.exe',
  ]);
  assert.deepEqual(packagesOf('nvengine', '0.1.0', 'macos').map(([, , name]) => name), ['nvengine-0.1.0-macos-universal.tar.gz']);
});
