// SPDX-License-Identifier: GPL-3.0-only
//
// Which files go into a package, per product and system.
//
// One package for each product. The package `raul` holds both programs of Raul:
//
//   - `raul`, the command line. It carries its data files inside the program
//     (crates/raul-core/src/pinned.rs and crates/nvmod-tools/src/lock.rs read them with
//     include_str! at compile time). It downloads engines and tools into the player's own
//     data folder when asked; nothing is needed beside the program.
//   - `raul-desktop`, the window. It is a workspace of its own (apps/raul-desktop) around
//     the front end that apps/raul-ui builds; tauri.conf.json has "bundle": {"active": false},
//     so the bundler of Tauri makes no package and the window is built with plain cargo, as
//     .github/actions/window does. It needs the web view of the system at run time.
//
// The package `nvengine` holds the engine, which reads the player's game files at the paths
// a launch plan names; raul passes the plan. It needs nothing beside itself.
//
// Beside the programs every package carries the licence texts, the text on the ownership of
// the game, a read-me for its system, and a list of checksums. On Linux every package also
// carries install.sh, which puts the programs under a prefix; the package `raul` carries a
// desktop entry for the window too.

'use strict';

const { programNames } = require('./packaging-names.js');

/** The files every package carries beside its programs, as [source in the repository, name in the package]. */
const COMMON_FILES = [
  ['LICENSE', 'LICENSE.txt'],
  ['LEGAL.md', 'OWNERSHIP.md'],
];

/** The files of one system, as [source in the repository, name in the package]. */
const SYSTEM_FILES = {
  linux: [
    ['.github/packaging/linux/install.sh', 'install.sh'],
    ['.github/packaging/linux/README.txt', 'README.txt'],
  ],
  windows: [['.github/packaging/windows/README.txt', 'README.txt']],
  macos: [['.github/packaging/macos/README.txt', 'README.txt']],
};

/** The extra files of one product on one system, beyond the common and system files. */
const PRODUCT_FILES = {
  raul: {
    linux: [['.github/packaging/linux/raul-desktop.desktop', 'raul-desktop.desktop']],
  },
};

/**
 * The files of one package, as { from, to } entries. `from` is relative to the repository root
 * or absolute (a built program); `to` is the path inside the package.
 *
 * @param {string} product one of PRODUCTS
 * @param {string} system one of SYSTEMS
 * @param {Object<string, string>} binaries the built programs, by name without suffix
 *   (for example { raul: '/tmp/raul', 'raul-desktop': '/tmp/raul-desktop' })
 * @returns {{ from: string, to: string }[]}
 */
function contentsOf(product, system, binaries) {
  const entries = [];
  const names = programNames(product, system);
  const provided = new Set();
  for (const [name, path] of Object.entries(binaries)) {
    const program = `${name}${system === 'windows' ? '.exe' : ''}`;
    if (!names.includes(program)) {
      throw new Error(`no program ${program} in the package of ${product} on ${system}`);
    }
    provided.add(program);
    entries.push({ from: path, to: program });
  }
  // Every program of the product must be in the package; a missing one stops the pack.
  for (const name of names) {
    if (!provided.has(name)) {
      throw new Error(`the package of ${product} on ${system} lacks ${name}`);
    }
  }
  for (const [from, to] of COMMON_FILES) {
    entries.push({ from, to });
  }
  for (const [from, to] of SYSTEM_FILES[system] ?? []) {
    entries.push({ from, to });
  }
  for (const [from, to] of (PRODUCT_FILES[product] ?? {})[system] ?? []) {
    entries.push({ from, to });
  }
  return entries;
}

module.exports = { COMMON_FILES, SYSTEM_FILES, PRODUCT_FILES, contentsOf };
