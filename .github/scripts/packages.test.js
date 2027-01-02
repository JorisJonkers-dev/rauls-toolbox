// SPDX-License-Identifier: GPL-3.0-only
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const { cargoArguments, divide, namedPackages, unoptimised, OPTIMISED, DRAWN, weight } = require('./packages.js');

const pkg = (name, programs) => ({
  name,
  targets: [
    ...Array.from({ length: programs }, () => ({ kind: ['test'] })),
    { kind: ['custom-build'] },
  ],
});
const metadata = { packages: [pkg('one', 1), pkg('nine', 9), pkg('four', 4), pkg('five', 5), pkg('none', 0)] };
/** The same workspace, with the crate that makes every part ask for the same features. */
const workspace = { packages: [...metadata.packages, pkg('nvengine-codemod-wasm', 1)] };
const names = (args) => args.split(' ').filter((word) => word !== '-p');
/** The packages whose tests run: the names after `-p`, without the crate that a `-E` filter leaves out. */
const running = (args) => {
  const words = args.split(' ');
  const packages = words.filter((word, at) => words[at - 1] === '-p');
  return words.includes('-E') ? packages.filter((name) => name !== 'nvengine-codemod-wasm') : packages;
};

test('every package is in exactly one part', () => {
  for (const parts of [1, 2, 3, 7]) {
    const all = divide(metadata.packages, parts).flat().sort();
    assert.deepEqual(all, ['five', 'four', 'nine', 'none', 'one']);
  }
});

test('the parts have about the same number of programs', () => {
  assert.deepEqual(divide(metadata.packages, 2), [['nine', 'none'], ['five', 'four', 'one']]);
});

test('the order of the packages does not change the parts', () => {
  assert.deepEqual(divide([...metadata.packages].reverse(), 2), divide(metadata.packages, 2));
});

test('only the packages of the filterset are built', () => {
  const filter = 'package(four) | package(one)';
  assert.deepEqual(namedPackages(filter), ['four', 'one']);
  assert.deepEqual([1, 2].map((part) => cargoArguments(metadata, filter, part, 2)), ['-p four', '-p one']);
});

test('any other filterset, and none, means every package', () => {
  for (const filter of [undefined, '', 'all()', 'package(one) & test(x)', 'package(o*)']) {
    assert.equal(names(cargoArguments(metadata, filter, 1, 1)).length, 5, String(filter));
  }
});

test('a part with nothing to do says so', () => {
  assert.equal(cargoArguments(metadata, 'package(one)', 2, 2), 'none');
});

test('a package that is not there, or a part that is not there, is an error', () => {
  assert.throws(() => cargoArguments(metadata, 'package(gone)', 1, 1), /does not have/);
  for (const part of [0, 3, NaN]) {
    assert.throws(() => cargoArguments(metadata, '', part, 2), /no part/);
  }
});

test('a part that misses the crate of the same features asks for it once, with its tests left out', () => {
  // The second part holds the crate, so it asks for it alone, without a filter.
  assert.deepEqual([1, 2].map((part) => cargoArguments(workspace, '', part, 2)), [
    '-p nine -p none -p one -p nvengine-codemod-wasm -E !package(=nvengine-codemod-wasm)',
    '-p five -p four -p nvengine-codemod-wasm',
  ]);
  // The filter of a pull request works the same way.
  assert.equal(
    cargoArguments(workspace, 'package(one)', 1, 1),
    '-p one -p nvengine-codemod-wasm -E !package(=nvengine-codemod-wasm)',
  );
});

test('the crate of the same features is not appended where a part does not miss it', () => {
  // A filterset that names it.
  assert.equal(cargoArguments(workspace, 'package(nvengine-codemod-wasm)', 1, 1), '-p nvengine-codemod-wasm');
  // A workspace without it, such as the root workspace.
  assert.equal(cargoArguments(metadata, 'package(one)', 1, 1), '-p one');
  // A part with nothing to do, next to a part that does ask for it.
  assert.deepEqual([1, 2].map((part) => cargoArguments(workspace, 'package(four)', part, 2)), [
    '-p four -p nvengine-codemod-wasm -E !package(=nvengine-codemod-wasm)',
    'none',
  ]);
  // The whole workspace in one part asks for every feature already.
  assert.equal(cargoArguments(workspace, '', 1, 1), '-p five -p four -p nine -p none -p nvengine-codemod-wasm -p one');
});

test('the settings name every package of ours and none of others', () => {
  const others = { name: 'serde', source: 'registry+https://github.com/rust-lang/crates.io-index' };
  const settings = unoptimised({ packages: [{ name: 'raul', source: null }, others, { name: 'loot-core', source: null }] });
  assert.equal(settings, '[profile.ci]\ndebug = 0\n\n[profile.ci.package]\nloot-core.opt-level = 1\nraul.opt-level = 0');
  assert.throws(() => unoptimised({ packages: [others] }), /no package of ours/);
});

/** The packages of the root workspace, or null where there is no Cargo. */
function real() {
  const read = ['metadata', '--no-deps', '--format-version', '1', '--locked', '--offline'];
  try {
    return JSON.parse(execFileSync('cargo', read, { maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] }));
  } catch {
    return null;
  }
}

test('every crate that stays optimised is there', () => {
  const there = real()?.packages.map((each) => each.name) ?? OPTIMISED;
  assert.deepEqual(OPTIMISED.filter((name) => !there.includes(name)), []);
});

test('the parts of this repository hold every package once', () => {
  const all = real();
  if (!all) {
    return;
  }
  const dealt = [1, 2].flatMap((part) => names(cargoArguments(all, '', part, 2)));
  assert.deepEqual(dealt.sort(), all.packages.map((each) => each.name).sort());
});

/** The packages of the engine workspace, or null where there is no Cargo. */
function realEngine() {
  const read = ['metadata', '--no-deps', '--format-version', '1', '--locked', '--offline'];
  try {
    return JSON.parse(execFileSync('cargo', read, { cwd: 'engine', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] }));
  } catch {
    return null;
  }
}

test('every crate in the table of the tests that draw is there', () => {
  const there = realEngine()?.packages.map((each) => each.name) ?? [...DRAWN.keys()];
  assert.deepEqual([...DRAWN.keys()].filter((name) => !there.includes(name)), []);
});

test('every package of the engine runs its tests exactly once, in five parts and in two', () => {
  const engine = realEngine();
  if (!engine) {
    return;
  }
  for (const parts of [5, 2]) {
    const outputs = Array.from({ length: parts }, (none, at) => cargoArguments(engine, '', at + 1, parts));
    // Every part but the one that holds the crate asks for it, with its tests left out.
    const filtered = outputs.filter((args) => args.includes('-E !package(=nvengine-codemod-wasm)'));
    assert.equal(filtered.length, parts - 1, `${parts} parts`);
    assert.deepEqual(outputs.flatMap(running).sort(), engine.packages.map((each) => each.name).sort(), `${parts} parts`);
  }
});

test('the crates that draw the most land in different parts', () => {
  // Made-up metadata: three crates that draw much more than the rest of their workspace.
  const heavy = [...DRAWN.keys()].slice(0, 3).map((name, at) => ({ name, targets: [{ kind: ['test'] }], at }));
  const small = Array.from({ length: 6 }, (none, at) => ({ name: `small${at}`, targets: [{ kind: ['test'] }] }));
  const dealt = divide([...heavy, ...small], 3);
  for (const pkg of heavy) {
    assert.equal(dealt.findIndex((part) => part.includes(pkg.name)), pkg.at);
  }
});

test('no part of the engine of this repository is much above its share, and each has a test that draws', () => {
  const engine = realEngine();
  if (!engine) {
    return;
  }
  // A crate is never split, so the part of the heaviest one may weigh as much as that crate alone.
  const heaviest = Math.max(...engine.packages.map(weight));
  // As many parts as the queue has of it on Windows, and on macOS.
  for (const count of [5, 2]) {
    const parts = divide(engine.packages, count).map((part) => ({
      names: part,
      weight: part.reduce((sum, name) => sum + weight(engine.packages.find((pkg) => pkg.name === name)), 0),
    }));
    const share = parts.reduce((sum, part) => sum + part.weight, 0) / parts.length;
    const most = Math.max(...parts.map((part) => part.weight));
    assert.ok(most <= Math.max(heaviest, share * 1.2), `the parts weigh ${JSON.stringify(parts)}`);
    // A name from the table of the tests that draw in every part, as `drawn.sh part` asks for.
    for (const part of parts) {
      assert.ok(part.names.some((name) => DRAWN.has(name)), `the part of ${part.names} draws nothing`);
    }
  }
});
