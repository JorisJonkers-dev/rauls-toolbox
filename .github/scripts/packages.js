// SPDX-License-Identifier: GPL-3.0-only
//
// Which packages one test job builds, as arguments for Cargo, and how it builds our own.
//
//   cargo metadata --no-deps --format-version 1 | node packages.js <part> <parts>
//   cargo metadata --format-version 1 | node packages.js unoptimised > settings.toml
//
// FILTER, when it is set, is the filterset of the plan: `package(a) | package(b)`, or anything else for all of them.
// Cargo then builds only those packages, where `--workspace` with the same filterset would build every one and run a
// few. Prints `none` when this part has nothing to do.
//
// The parts are chosen by the time that the tests take: a crate whose tests draw weighs its share of that time, and the
// others by the number of programs that a package builds for its tests, because that is what takes the time: no compiler
// cache keeps them. The choice is the same on every runner.
//
// `unoptimised` prints Cargo settings, for `--config`, that build our own crates without optimisation (docs/ci.md, "Our own
// crates without optimisation"). It names each one, also those that the engine and the window take from `crates/`: Cargo
// counts these as dependencies there, which are built with all optimisation. The packages of others stay as they are, so
// that the job reads the same Cargo cache as every other.

'use strict';

/** The names in a filterset that only names packages, or null when it says anything else. */
function namedPackages(filter) {
  const parts = (filter || '').split('|').map((part) => part.trim());
  const names = parts.map((part) => /^package\(=?([A-Za-z0-9_-]+)\)$/.exec(part)?.[1]);
  return names.every(Boolean) ? names : null;
}

// Crates whose tests draw, with their time on Windows as a weight. The unit is that of the program counts of the other
// crates: one test program of an ordinary crate is about 5 s with its build, so the weight is the seconds divided by 5,
// rounded. From a run of the merge queue on 2 January 2027.
const DRAWN = new Map([
  ['nvengine-wgpu-water', 260],
  ['nvengine-wgpu-preview', 170],
  ['nvengine-render-wgpu', 140],
  ['nvengine-app', 105],
  ['nvengine-wgpu-screen', 100],
  ['nvengine-ui-bevy', 60],
  ['nvengine-wgpu-plants', 20],
]);

/** How long the tests of a package take, in units of one test program of an ordinary crate with its build. */
function weight(pkg) {
  return DRAWN.get(pkg.name) ?? Math.max(1, pkg.targets.filter((target) => !target.kind.includes('custom-build')).length);
}

/** Deals the packages out, the largest first and each to the part with the least so far. */
function divide(packages, parts) {
  const dealt = Array.from({ length: parts }, () => ({ weight: 0, names: [] }));
  const order = [...packages].sort((a, b) => weight(b) - weight(a) || (a.name < b.name ? -1 : 1));
  for (const pkg of order) {
    const least = dealt.reduce((best, part) => (part.weight < best.weight ? part : best));
    least.weight += weight(pkg);
    least.names.push(pkg.name);
  }
  return dealt.map((part) => part.names.sort());
}

/** The arguments for Cargo of part `part` of `parts`, counted from 1. */
function cargoArguments(metadata, filter, part, parts) {
  if (!(part >= 1 && part <= parts)) {
    throw new Error(`there is no part ${part} of ${parts}`);
  }
  const named = namedPackages(filter);
  const packages = metadata.packages.filter((pkg) => !named || named.includes(pkg.name));
  if (named && packages.length !== new Set(named).size) {
    throw new Error(`the filterset names a package that this workspace does not have: ${filter}`);
  }
  const names = divide(packages, parts)[part - 1];
  return names.length === 0 ? 'none' : names.map((name) => `-p ${name}`).join(' ');
}

/**
 * Our crates that calculate much. Without optimisation their tests take four to eight times as long, and those are the
 * longest there are: a test may take three minutes, and some hold a sort or a search against a clock.
 * And `ttwright-media`, because it holds `unsafe` code, which the optimiser may change.
 */
const OPTIMISED = [
  'loot-api', 'loot-core', 'lodwright-core', 'lodwright-gen', 'nvbase-digest', 'nvdata-inflate', 'nvdata-resolve', 'nvsim-core',
  'ttwright-media',
];

/** Cargo settings that build the packages without a source, which are ours, without optimisation. */
function unoptimised(metadata) {
  const ours = metadata.packages.filter((pkg) => pkg.source === null).map((pkg) => pkg.name).sort();
  if (ours.length === 0) {
    throw new Error('the metadata holds no package of ours');
  }
  // No job prints a backtrace, and a panic names its file and line without debug information.
  return ['[profile.ci]', 'debug = 0', '', '[profile.ci.package]',
    ...ours.map((name) => `${name}.opt-level = ${OPTIMISED.includes(name) ? 1 : 0}`)].join('\n');
}

module.exports = { namedPackages, divide, cargoArguments, unoptimised, OPTIMISED, DRAWN, weight };

if (require.main === module) {
  const args = process.argv.slice(2);
  const metadata = JSON.parse(require('node:fs').readFileSync(0, 'utf8'));
  console.log(args[0] === 'unoptimised' ? unoptimised(metadata)
    : cargoArguments(metadata, process.env.FILTER, ...args.map(Number)));
}
