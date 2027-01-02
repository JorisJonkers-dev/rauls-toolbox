// SPDX-License-Identifier: GPL-3.0-only
//
// The licence texts that go into a package: the text of this project, the text on the ownership
// of the game, the notices of ported code, and the licences of every crate and npm package the
// program is built from. There is no `cargo about` here; the list of crates comes from
// `cargo metadata`, and cargo-deny (deny.toml) has already checked that every licence fits into
// GPL-3.0-only.
//
// Most licences ask for their text to be passed on. For every crate that is linked in (normal
// and build dependencies, no dev-dependencies), the files LICENSE*, LICENCE*, COPYING* and
// NOTICE* beside its manifest are read; equal texts appear once, with the list of crates they
// belong to. A crate without such a file is named with its licence expression. For `raul` the
// window's own workspace (apps/raul-desktop) and the npm packages whose code is in the built
// front end (apps/raul-ui/scripts/bundled.ts) are read too.

'use strict';

const fs = require('node:fs');
const path = require('node:path');

/** The names of the files that hold a licence text, beside a crate's manifest. */
const LICENSE_FILES = /^(LICENSE|LICENCE|COPYING|NOTICE)([.\-_]|$)/i;

/**
 * The crates and packages that may be published without a licence text, each with its reason.
 * Every entry here is a deliberate exception; a new one needs a reason that survives reading.
 * The key is `<name> <version>` as it appears in THIRD-PARTY.txt.
 */
const NO_LICENSE_EXCEPTIONS = new Set([
  // None today; a crate that states no licence or has no licence file stops the build.
]);

/**
 * The ids of the packages that are linked in: reachable from the root through normal and build
 * dependencies, not through dev-dependencies. When the metadata has no resolve graph (an old
 * cargo), every package with a source is taken.
 *
 * @param {object} metadata the parsed output of `cargo metadata --format-version 1`
 * @param {string} [root] the package of the workspace that is the product; without it, every member counts
 * @returns {Set<string>} the ids of the linked packages
 */
function linkedPackageIds(metadata, root) {
  if (!metadata.resolve || !Array.isArray(metadata.resolve.nodes)) {
    return new Set(metadata.packages.filter((pkg) => pkg.source !== null).map((pkg) => pkg.id));
  }
  const nodeById = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const seen = new Set();
  const visit = (id) => {
    if (seen.has(id)) return;
    seen.add(id);
    const node = nodeById.get(id);
    if (!node) return;
    for (const dep of node.deps || []) {
      // A dependency is linked in when at least one of its kinds is normal (null) or build.
      const kinds = Array.isArray(dep.dep_kinds) && dep.dep_kinds.length > 0
        ? dep.dep_kinds
        : [{ kind: null }];
      if (kinds.some((dk) => dk.kind === null || dk.kind === 'build')) visit(dep.pkg);
    }
  };
  // A single package has resolve.root; a workspace has null there and workspace_members instead.
  let roots = metadata.resolve.root ? [metadata.resolve.root] : (metadata.workspace_members || []);
  if (root !== undefined) {
    roots = metadata.packages.filter((pkg) => pkg.name === root && pkg.source === null).map((pkg) => pkg.id);
    if (roots.length !== 1) throw new Error(`no package ${root} in this workspace`);
  }
  for (const id of roots) visit(id);
  return seen;
}

/**
 * Reads the licence texts beside a crate's manifest and returns them with the crate's name.
 * Files whose name starts with LICENSE, LICENCE, COPYING or NOTICE are taken; equal texts are
 * returned once.
 *
 * @param {object} pkg one package of a `cargo metadata` document
 * @returns {{name: string, version: string, license: string, texts: string[]}}
 */
function licenseTextsOf(pkg) {
  const texts = [];
  if (!pkg.manifest_path) {
    return {
      name: pkg.name,
      version: pkg.version,
      license: (pkg.license || 'NO LICENSE STATED').replace(/\n/g, ' '),
      texts,
    };
  }
  const dir = path.dirname(pkg.manifest_path);
  let entries = [];
  try {
    entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    // The manifest folder is not readable: the crate is named with its expression below.
  }
  for (const entry of entries.sort((a, b) => (a.name < b.name ? -1 : 1))) {
    if (!entry.isFile() || !LICENSE_FILES.test(entry.name)) continue;
    try {
      const text = fs.readFileSync(path.join(dir, entry.name), 'utf8').trim();
      if (text && !texts.includes(text)) texts.push(text);
    } catch {
      // A file that cannot be read is left out; the expression still names the crate.
    }
  }
  return {
    name: pkg.name,
    version: pkg.version,
    license: (pkg.license || 'NO LICENSE STATED').replace(/\n/g, ' '),
    texts,
  };
}

/**
 * The licence texts of an npm package, from the files LICENSE*, LICENCE*, COPYING* and NOTICE*
 * in its folder.
 *
 * @param {{name: string, version: string, path: string}} pkg one npm package
 * @returns {{name: string, version: string, license: string, texts: string[]}}
 */
function npmLicenseTextsOf(pkg) {
  const texts = [];
  let entries = [];
  try {
    entries = fs.readdirSync(pkg.path, { withFileTypes: true });
  } catch {
    // The package folder is not readable.
  }
  for (const entry of entries.sort((a, b) => (a.name < b.name ? -1 : 1))) {
    if (!entry.isFile() || !LICENSE_FILES.test(entry.name)) continue;
    try {
      const text = fs.readFileSync(path.join(pkg.path, entry.name), 'utf8').trim();
      if (text && !texts.includes(text)) texts.push(text);
    } catch {
      // Left out; the package is named below.
    }
  }
  // The licence expression of an npm package is in its package.json.
  let license = 'NO LICENSE STATED';
  try {
    const manifest = JSON.parse(fs.readFileSync(path.join(pkg.path, 'package.json'), 'utf8'));
    if (manifest.license) {
      license = typeof manifest.license === 'string'
        ? manifest.license
        : (manifest.license.type || JSON.stringify(manifest.license));
    } else if (manifest.licenses) {
      license = manifest.licenses.map((l) => l.type || l).join(' OR ');
    }
  } catch {
    // No package.json or no licence in it.
  }
  return { name: pkg.name, version: pkg.version, license, texts };
}

/**
 * Renders the collected licence information as the text of THIRD-PARTY.txt. Equal texts appear
 * once, with the list of crates and packages they belong to; what has no text is named with its
 * licence expression.
 *
 * A linked crate or npm package that states no licence at all ends the build with its name: a
 * programme may not be published without knowing the licence of every part. The few known
 * exceptions are named in NO_LICENSE_EXCEPTIONS. An empty list of texts for the whole package
 * (no crate had a licence file) also ends the build: the detection would be broken.
 *
 * @param {{name: string, version: string, license: string, texts: string[]}[]} items
 * @returns {string}
 */
function renderThirdParty(items) {
  // A crate or package with no licence expression stops the build.
  for (const item of items) {
    const key = `${item.name} ${item.version}`;
    if (NO_LICENSE_EXCEPTIONS.has(key)) continue;
    if (item.license === 'NO LICENSE STATED' || item.license === '') {
      throw new Error(`${key} states no licence; name it in NO_LICENSE_EXCEPTIONS with its reason, or add its licence`);
    }
  }
  // Group by identical text: one block per distinct text, with the crates that carry it.
  const byText = new Map();
  const withoutText = [];
  for (const item of items) {
    if (item.texts.length === 0) {
      withoutText.push(item);
      continue;
    }
    for (const text of item.texts) {
      if (!byText.has(text)) byText.set(text, []);
      byText.get(text).push(`${item.name} ${item.version}`);
    }
  }
  // An empty list of texts for the whole package means the detection is broken.
  if (items.length > 0 && byText.size === 0 && withoutText.length === items.length) {
    throw new Error('no licence text was found for any crate; the detection of licence files is broken');
  }
  const lines = [
    'The licences of the crates and packages this program is built from. Most licences ask',
    'for their text to be passed on; every distinct text appears once below, with the names',
    'of the crates and packages it belongs to. What has no licence file beside its manifest',
    'is named with its licence expression. The licence of this project itself is in',
    'LICENSE.txt. cargo-deny has checked that every licence here fits into GPL-3.0-only',
    '(deny.toml).',
    '',
  ];
  // Texts sorted by the first crate that carries them, so the file is stable.
  const blocks = [...byText.entries()].sort((a, b) => {
    const firstA = a[1][0] || '';
    const firstB = b[1][0] || '';
    return firstA < firstB ? -1 : firstA > firstB ? 1 : 0;
  });
  for (const [text, names] of blocks) {
    lines.push(`=== ${[...new Set(names)].sort().join(', ')} ===`);
    lines.push('');
    lines.push(text);
    lines.push('');
  }
  if (withoutText.length > 0) {
    lines.push('=== No licence file; the licence expression as the manifest states it ===');
    lines.push('');
    const rows = withoutText.sort((a, b) => (a.name < b.name ? -1 : 1)).map((item) => {
      // The text of the same expression stands above already, when another one ships it.
      const other = items.find((each) => each.license === item.license && each.texts.length > 0);
      const where = other ? `; for the text of this expression see the one of ${other.name} ${other.version} above` : '';
      return `${item.name} ${item.version} ${item.license}${where}`;
    });
    lines.push(...new Set(rows));
    lines.push('');
  }
  return `${lines.join('\n')}\n`;
}

/**
 * The licence lines of every linked crate in a `cargo metadata` document, with the texts of the
 * licence files beside each manifest. Crates of this project itself (no source) are left out:
 * their licence is the project's own LICENSE.
 *
 * @param {object} metadata the parsed output of `cargo metadata --format-version 1`
 * @returns {{name: string, version: string, license: string, texts: string[]}[]}
 */
function crateLicenses(metadata, root) {
  const linked = linkedPackageIds(metadata, root);
  return metadata.packages
    .filter((pkg) => pkg.source !== null && linked.has(pkg.id))
    .map(licenseTextsOf);
}

/**
 * Turns what a build says it is made of into the list of licences that goes with the programs. This runs on the machine
 * that built them: the texts are read from its cargo registry and its node_modules, which the job that packs a universal
 * macOS package does not have.
 *
 * @param {'crates'|'npm'} kind `crates` for a `cargo metadata` document, `npm` for the packages of the front end's bundle
 *   (apps/raul-ui/scripts/bundled.ts)
 * @param {object|object[]} document the parsed document
 * @param {string} [root] for `crates`, the package that is the product (linkedPackageIds)
 * @returns {{name: string, version: string, license: string, texts: string[]}[]}
 */
function gather(kind, document, root) {
  const items = kind === 'npm' ? document.map(npmLicenseTextsOf) : crateLicenses(document, root);
  if (items.length === 0) throw new Error(`the list of ${kind} is empty; a program without any is not believed`);
  const silent = items.filter((item) => item.texts.length === 0);
  if (silent.length > 0) {
    console.log(`no licence file, named by expression alone: ${silent.map((item) => `${item.name} ${item.version} (${item.license})`).join(', ')}`);
  }
  return items;
}

/** The lists of each product, by file name: what the build wrote beside the programs, in the folder `lists`. */
const LISTS = {
  raul: ['crates.json', 'window-crates.json', 'npm.json'],
  nvengine: ['crates.json'],
};

/**
 * The text of THIRD-PARTY.txt for a package, from the lists that gather() made.
 *
 * @param {string[]} lists the paths of the lists
 * @param {'raul'|'nvengine'} product the product being packed; every list of it must be there and hold something
 * @returns {string}
 */
function thirdPartyText(lists, product) {
  return renderThirdParty(LISTS[product].flatMap((name) => {
    const found = lists.find((list) => path.basename(list) === name);
    if (!found) throw new Error(`the package of ${product} lacks the list ${name}`);
    const items = JSON.parse(fs.readFileSync(found, 'utf8'));
    if (items.length === 0) throw new Error(`the list ${name} of ${product} is empty`);
    return items;
  }));
}

/**
 * Copies the licence files of the repository into a package folder.
 *
 * @param {string} root the repository root
 * @param {string} out the package folder
 * @param {string[]} lists the lists of licences (gather())
 * @param {'raul'|'nvengine'} product the product being packed
 * @returns {string[]} the names of the files written, relative to the package folder
 */
function copyLicenses(root, out, lists, product) {
  const written = [];
  const copy = (from, to) => {
    fs.copyFileSync(path.join(root, from), path.join(out, to));
    written.push(to);
  };
  copy('LICENSE', 'LICENSE.txt');
  copy('LEGAL.md', 'OWNERSHIP.md');
  const notices = path.join(root, 'notices');
  if (fs.existsSync(notices)) {
    const copyTree = (from, to, prefix) => {
      for (const entry of fs.readdirSync(from, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
        const source = path.join(from, entry.name);
        const target = path.join(to, entry.name);
        const name = prefix ? `${prefix}/${entry.name}` : entry.name;
        if (entry.isDirectory()) {
          fs.mkdirSync(target, { recursive: true });
          copyTree(source, target, name);
        } else if (entry.isFile()) {
          fs.copyFileSync(source, target);
          written.push(`NOTICES/${name}`);
        }
      }
    };
    for (const entry of fs.readdirSync(notices, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      if (!entry.isDirectory()) continue;
      const target = path.join(out, 'NOTICES', entry.name);
      fs.mkdirSync(target, { recursive: true });
      copyTree(path.join(notices, entry.name), target, entry.name);
    }
  }
  // No package goes without: a list that is missing ends the packing.
  fs.writeFileSync(path.join(out, 'THIRD-PARTY.txt'), thirdPartyText(lists, product));
  written.push('THIRD-PARTY.txt');
  return written;
}

module.exports = { gather, thirdPartyText, copyLicenses, linkedPackageIds, crateLicenses, renderThirdParty, NO_LICENSE_EXCEPTIONS };

// node packaging-licenses.js crates <metadata.json> <list.json> <package>
// node packaging-licenses.js npm <packages.json> <list.json>
if (require.main === module) {
  const [kind, from, to, root] = process.argv.slice(2);
  if (!(kind === 'npm' || (kind === 'crates' && root)) || !from || !to) {
    console.error('usage: node .github/scripts/packaging-licenses.js crates <metadata.json> <list.json> <package> | npm <packages.json> <list.json>');
    process.exit(2);
  }
  fs.writeFileSync(to, JSON.stringify(gather(kind, JSON.parse(fs.readFileSync(from, 'utf8')), root)));
}
