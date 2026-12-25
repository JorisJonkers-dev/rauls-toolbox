// SPDX-License-Identifier: GPL-3.0-only
//
// Which packages one test job builds, as arguments for Cargo.
//
//   cargo metadata --no-deps --format-version 1 | node packages.js <part> <parts>
//
// FILTER, when it is set, is the filterset of the plan: `package(a) | package(b)`, or anything else for all of them.
// Cargo then builds only those packages, where `--workspace` with the same filterset would build every one and run a
// few. Prints `none` when this part has nothing to do.
//
// The parts are chosen by the number of programs that a package builds for its tests, because that is what takes the
// time: no compiler cache keeps them. The choice is the same on every runner.

'use strict';

/** The names in a filterset that only names packages, or null when it says anything else. */
function namedPackages(filter) {
  const parts = (filter || '').split('|').map((part) => part.trim());
  const names = parts.map((part) => /^package\(=?([A-Za-z0-9_-]+)\)$/.exec(part)?.[1]);
  return names.every(Boolean) ? names : null;
}

/** How many programs the tests of a package need: one for each target, and at least one. */
function weight(pkg) {
  return Math.max(1, pkg.targets.filter((target) => !target.kind.includes('custom-build')).length);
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

module.exports = { namedPackages, divide, cargoArguments };

if (require.main === module) {
  const [part, parts] = process.argv.slice(2).map(Number);
  const metadata = JSON.parse(require('node:fs').readFileSync(0, 'utf8'));
  console.log(cargoArguments(metadata, process.env.FILTER, part, parts));
}
