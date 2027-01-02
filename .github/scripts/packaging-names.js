// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nv-rs-fork/packages-sha256sums
//
// The names of the packages and their checksum files, made in one place. The workflow, the
// scripts and the site all read them from here, so a name never differs between what is built
// and what is offered, and two systems never write the same checksum file.
//
// A package name says the product, the version, the system and the processor:
//   raul-0.1.0-linux-x86_64.tar.gz
//   nvengine-0.1.0-windows-x86_64.zip
//
// One package for each product. The package `raul` holds both programs of Raul: the command
// line `raul` and the window `raul-desktop` (apps/raul-desktop/tauri.conf.json has
// "bundle": {"active": false}, so the bundler of Tauri makes no package; the window is built
// with plain cargo, as .github/actions/window does). The package `nvengine` holds the engine.
//
// A checksum file is named for its system alone: each product has its own release, so the
// product in the name says nothing. In a trial the lists of the two products stay in
// artifacts of their own (packages-<product>-<system>) and never overwrite each other:
//   SHA256SUMS-linux
//   SHA256SUMS-windows
//   SHA256SUMS-macos

'use strict';

/** The products that are packaged. `raul` holds the command line and the window; `nvengine` is the engine. */
const PRODUCTS = ['raul', 'nvengine'];

/** The programs inside the package of a product, without the suffix of the system. */
const PROGRAMS = {
  raul: ['raul', 'raul-desktop'],
  nvengine: ['nvengine'],
};

/** The systems a package is built for. */
const SYSTEMS = ['linux', 'windows', 'macos'];

/** The processors a package is built for, per system. macOS packages are universal (both kinds, joined with lipo). */
const ARCHS = {
  linux: ['x86_64'],
  windows: ['x86_64'],
  macos: ['universal'],
};

/** The targets a macOS universal binary is joined from. */
const MACOS_TARGETS = ['aarch64-apple-darwin', 'x86_64-apple-darwin'];

/** The package formats per system and product. */
const FORMATS = {
  linux: { raul: ['tar.gz'], nvengine: ['tar.gz'] },
  windows: { raul: ['zip', 'exe'], nvengine: ['zip', 'exe'] },
  macos: { raul: ['tar.gz'], nvengine: ['tar.gz'] },
};

/** The extension of a program file on a system. */
const EXE_SUFFIX = { linux: '', windows: '.exe', macos: '' };

/**
 * The name of one package file.
 *
 * @param {string} product one of PRODUCTS
 * @param {string} version the version of the product, without a leading `v`
 * @param {string} system one of SYSTEMS
 * @param {string} arch one of ARCHS[system]
 * @param {string} format one of FORMATS[system][product]
 * @returns {string} the file name
 */
function packageName(product, version, system, arch, format) {
  if (!PRODUCTS.includes(product)) {
    throw new Error(`no product ${product}`);
  }
  if (!SYSTEMS.includes(system)) {
    throw new Error(`no system ${system}`);
  }
  if (!ARCHS[system].includes(arch)) {
    throw new Error(`no processor ${arch} on ${system}`);
  }
  if (!(FORMATS[system][product] || []).includes(format)) {
    throw new Error(`no format ${format} for ${product} on ${system}`);
  }
  if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
    throw new Error(`not a version: ${version}`);
  }
  return `${product}-${version}-${system}-${arch}.${format}`;
}

/**
 * The name of the checksum file of one system. Each product has its own release, so the
 * product is not in the name; in a trial the lists stay in artifacts of their own.
 */
function checksumName(system) {
  if (!SYSTEMS.includes(system)) {
    throw new Error(`no system ${system}`);
  }
  return `SHA256SUMS-${system}`;
}

/** The names of the program files inside the package of a product on a system. */
function programNames(product, system) {
  if (!PRODUCTS.includes(product)) {
    throw new Error(`no product ${product}`);
  }
  if (!SYSTEMS.includes(system)) {
    throw new Error(`no system ${system}`);
  }
  return PROGRAMS[product].map((name) => `${name}${EXE_SUFFIX[system]}`);
}

/** Every package of one product on one system, as [arch, format, name] rows. */
function packagesOf(product, version, system) {
  return ARCHS[system].flatMap((arch) =>
    FORMATS[system][product].map((format) => [arch, format, packageName(product, version, system, arch, format)]),
  );
}

module.exports = {
  PRODUCTS, PROGRAMS, SYSTEMS, ARCHS, MACOS_TARGETS, FORMATS, EXE_SUFFIX,
  packageName, checksumName, programNames, packagesOf,
};
