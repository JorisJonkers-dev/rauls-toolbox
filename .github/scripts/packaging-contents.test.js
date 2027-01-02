// SPDX-License-Identifier: GPL-3.0-only
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { contentsOf, COMMON_FILES, SYSTEM_FILES } = require('./packaging-contents.js');
const { gather, thirdPartyText, linkedPackageIds, renderThirdParty, NO_LICENSE_EXCEPTIONS } = require('./packaging-licenses.js');

test('the package raul holds both programs, the licences, the ownership text and the system files', () => {
  for (const system of ['linux', 'windows', 'macos']) {
    const suffix = system === 'windows' ? '.exe' : '';
    const entries = contentsOf('raul', system, { raul: '/tmp/raul', 'raul-desktop': '/tmp/raul-desktop' });
    const names = entries.map((entry) => entry.to);
    assert.ok(names.includes(`raul${suffix}`), `raul on ${system}`);
    assert.ok(names.includes(`raul-desktop${suffix}`), `raul-desktop on ${system}`);
    assert.ok(names.includes('LICENSE.txt'), 'the licence');
    assert.ok(names.includes('OWNERSHIP.md'), 'the ownership text');
    assert.ok(names.includes('README.txt'), `the read-me on ${system}`);
    const cli = entries.find((entry) => entry.to === `raul${suffix}`);
    assert.equal(cli.from, '/tmp/raul');
    const window = entries.find((entry) => entry.to === `raul-desktop${suffix}`);
    assert.equal(window.from, '/tmp/raul-desktop');
  }
});

test('the package nvengine holds the engine and the common files', () => {
  for (const system of ['linux', 'windows', 'macos']) {
    const suffix = system === 'windows' ? '.exe' : '';
    const entries = contentsOf('nvengine', system, { nvengine: '/tmp/nvengine' });
    const names = entries.map((entry) => entry.to);
    assert.ok(names.includes(`nvengine${suffix}`), `nvengine on ${system}`);
    assert.ok(!names.includes('raul'), 'no command line in the engine package');
    assert.ok(names.includes('LICENSE.txt'));
    assert.ok(names.includes('README.txt'));
  }
});

test('a Linux package carries install.sh; the package raul carries a desktop entry too', () => {
  const raul = contentsOf('raul', 'linux', { raul: '/tmp/raul', 'raul-desktop': '/tmp/raul-desktop' }).map((e) => e.to);
  assert.ok(raul.includes('install.sh'), 'raul has install.sh');
  assert.ok(raul.includes('raul-desktop.desktop'), 'raul has a desktop entry for the window');
  const engine = contentsOf('nvengine', 'linux', { nvengine: '/tmp/nvengine' }).map((e) => e.to);
  assert.ok(engine.includes('install.sh'), 'nvengine has install.sh');
  assert.ok(!engine.includes('raul-desktop.desktop'), 'nvengine has no desktop entry');
});

test('a program that is not in the package is an error', () => {
  assert.throws(() => contentsOf('raul', 'linux', { raul: '/tmp/raul', other: '/tmp/other' }), /no program other/);
  assert.throws(() => contentsOf('nvengine', 'linux', { raul: '/tmp/raul' }), /no program raul/);
});

test('a package without every program of the product is an error', () => {
  assert.throws(() => contentsOf('raul', 'linux', { raul: '/tmp/raul' }), /lacks raul-desktop/);
  assert.throws(() => contentsOf('raul', 'windows', { 'raul-desktop': '/tmp/raul-desktop' }), /lacks raul\.exe/);
});

test('only crates reachable through normal and build dependencies are linked in', () => {
  const metadata = {
    packages: [
      { id: 'root', name: 'raul', version: '0.1.0', source: null },
      { id: 'serde', name: 'serde', version: '1.0.0', source: 'registry+...' },
      { id: 'dev-dep', name: 'dev-dep', version: '1.0.0', source: 'registry+...' },
      { id: 'build-dep', name: 'build-dep', version: '1.0.0', source: 'registry+...' },
    ],
    resolve: {
      root: 'root',
      nodes: [
        {
          id: 'root',
          deps: [
            { pkg: 'serde', dep_kinds: [{ kind: null }] },
            { pkg: 'dev-dep', dep_kinds: [{ kind: 'dev' }] },
            { pkg: 'build-dep', dep_kinds: [{ kind: 'build' }] },
          ],
        },
        { id: 'serde', deps: [] },
        { id: 'dev-dep', deps: [] },
        { id: 'build-dep', deps: [] },
      ],
    },
  };
  const linked = linkedPackageIds(metadata);
  assert.ok(linked.has('root'), 'the root is linked');
  assert.ok(linked.has('serde'), 'a normal dependency is linked');
  assert.ok(linked.has('build-dep'), 'a build dependency is linked');
  assert.ok(!linked.has('dev-dep'), 'a dev-dependency is not linked');
});

test('equal licence texts appear once with the list of crates they belong to', () => {
  const mit = 'Permission is hereby granted, free of charge...';
  const apache = 'Apache License Version 2.0...';
  const items = [
    { name: 'serde', version: '1.0.0', license: 'MIT', texts: [mit] },
    { name: 'anyhow', version: '1.0.0', license: 'MIT OR Apache-2.0', texts: [mit, apache] },
  ];
  const text = renderThirdParty(items);
  // The MIT text appears once, with both crates named.
  assert.equal(text.split(mit).length - 1, 1, 'the MIT text appears once');
  assert.ok(text.includes('anyhow 1.0.0') && text.includes('serde 1.0.0'), 'both crates are named');
});

test('the lists carry the texts, so they are read where the programs are not built', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'licenses-test-'));
  try {
    const npmDir = path.join(dir, 'node_modules', '@vue', 'shared');
    fs.mkdirSync(npmDir, { recursive: true });
    fs.writeFileSync(path.join(npmDir, 'LICENSE'), 'MIT npm licence\n');
    fs.writeFileSync(path.join(npmDir, 'package.json'), JSON.stringify({ license: 'MIT' }));
    const crateDir = path.join(dir, 'serde-1.0.0');
    fs.mkdirSync(crateDir);
    fs.writeFileSync(path.join(crateDir, 'LICENSE-MIT'), 'MIT licence text\n');
    const crates = gather('crates', {
      packages: [{ id: 'app', name: 'app', version: '0.0.0', source: null }, {
        id: 'serde', name: 'serde', version: '1.0.0', license: 'MIT', source: 'registry+...',
        manifest_path: path.join(crateDir, 'Cargo.toml'),
      }],
      resolve: { root: null, nodes: [{ id: 'app', deps: [{ pkg: 'serde' }] }, { id: 'serde', deps: [] }] },
    }, 'app');
    const npm = gather('npm', [{ name: '@vue/shared', version: '3.0.0', path: npmDir }]);
    const lists = { 'crates.json': crates, 'window-crates.json': crates, 'npm.json': npm };
    const paths = Object.entries(lists).map(([name, items]) => {
      fs.writeFileSync(path.join(dir, name), JSON.stringify(items));
      return path.join(dir, name);
    });
    fs.rmSync(path.join(dir, 'node_modules'), { recursive: true });
    fs.rmSync(crateDir, { recursive: true });

    const text = thirdPartyText(paths, 'raul');
    assert.ok(text.includes('MIT licence text') && text.includes('serde 1.0.0'), 'the crate and its text');
    assert.ok(text.includes('MIT npm licence') && text.includes('@vue/shared 3.0.0'), 'the npm package and its text');
    assert.ok(!thirdPartyText(paths, 'nvengine').includes('MIT npm licence'), 'no npm text for nvengine');

    assert.throws(() => thirdPartyText(paths.slice(0, 2), 'raul'), /lacks the list npm\.json/);
    fs.writeFileSync(paths[2], '[]');
    assert.throws(() => thirdPartyText(paths, 'raul'), /npm\.json of raul is empty/);
    assert.throws(() => gather('npm', []), /the list of npm is empty/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a crate that states no licence ends the build with its name', () => {
  const items = [
    { name: 'mystery', version: '0.1.0', license: 'NO LICENSE STATED', texts: ['some text'] },
  ];
  assert.throws(() => renderThirdParty(items), /mystery 0\.1\.0 states no licence/);
});

test('a crate with a licence expression but no licence file is named with its expression', () => {
  const items = [
    { name: 'no-file', version: '1.0.0', license: 'MIT', texts: [] },
    { name: 'with-file', version: '2.0.0', license: 'Apache-2.0', texts: ['Apache text'] },
  ];
  const text = renderThirdParty(items);
  assert.ok(text.includes('no-file 1.0.0 MIT'), 'named with its expression');
  const same = renderThirdParty([
    { name: 'no-file', version: '1.0.0', license: 'MIT', texts: [] },
    { name: 'same', version: '1.0.0', license: 'MIT', texts: ['MIT text'] },
  ]);
  assert.ok(same.includes('no-file 1.0.0 MIT; for the text of this expression see the one of same 1.0.0 above'));
});

test('an empty list of texts for the whole package ends the build', () => {
  const items = [
    { name: 'a', version: '1.0.0', license: 'MIT', texts: [] },
    { name: 'b', version: '2.0.0', license: 'Apache-2.0', texts: [] },
  ];
  assert.throws(() => renderThirdParty(items), /no licence text was found for any crate/);
});

test('a named exception may be published without a licence text', () => {
  // The exception list is empty today; this test uses a temporary entry.
  NO_LICENSE_EXCEPTIONS.add('exempt 1.0.0');
  try {
    const items = [
      { name: 'exempt', version: '1.0.0', license: 'NO LICENSE STATED', texts: [] },
      { name: 'with-file', version: '2.0.0', license: 'MIT', texts: ['MIT text'] },
    ];
    const text = renderThirdParty(items);
    assert.ok(text.includes('exempt 1.0.0'), 'the exception is named in the text');
  } finally {
    NO_LICENSE_EXCEPTIONS.delete('exempt 1.0.0');
  }
});

test('only what the product depends on counts, not what another member of the workspace does', () => {
  const metadata = {
    packages: [
      { id: 'a', name: 'raul', source: null },
      { id: 'b', name: 'another', source: null },
      { id: 'c', name: 'in', source: 'registry' },
      { id: 'd', name: 'out', source: 'registry' },
    ],
    workspace_members: ['a', 'b'],
    resolve: { root: null, nodes: [{ id: 'a', deps: [{ pkg: 'c' }] }, { id: 'b', deps: [{ pkg: 'd' }] }] },
  };
  assert.deepEqual([...linkedPackageIds(metadata, 'raul')], ['a', 'c']);
  assert.throws(() => linkedPackageIds(metadata, 'missing'), /no package missing/);
});
