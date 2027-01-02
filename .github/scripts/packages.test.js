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
const names = (args) => args.split(' ').filter((word) => word !== '-p');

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
  const parts = divide(engine.packages, 5).map((part) => ({
    names: part,
    weight: part.reduce((sum, name) => sum + weight(engine.packages.find((pkg) => pkg.name === name)), 0),
  }));
  // A crate is never split, so the part of the heaviest one may weigh as much as that crate alone.
  const heaviest = Math.max(...engine.packages.map(weight));
  const share = parts.reduce((sum, part) => sum + part.weight, 0) / parts.length;
  const most = Math.max(...parts.map((part) => part.weight));
  assert.ok(most <= Math.max(heaviest, share * 1.2), `the parts weigh ${JSON.stringify(parts)}`);
  // A name from the table of the tests that draw in every part, as `drawn.sh part` asks for.
  for (const part of parts) {
    assert.ok(part.names.some((name) => DRAWN.has(name)), `the part of ${part.names} draws nothing`);
  }
});
