// SPDX-License-Identifier: GPL-3.0-only
//
// Assembles one package: a staging folder with the programs, the licence texts and the
// checksums, checked by the game-content rules, and then the archive itself.
//
//   node .github/scripts/packaging-pack.js <product> <version> <system> <arch> <format> <out-dir> <name=path>... <list.json>...
//
// Each <name=path> is one built program: its name without the suffix of the system (for
// example raul=/tmp/raul raul-desktop=/tmp/raul-desktop), and the path it was built to. The
// package `raul` takes two, the command line and the window; the package `nvengine` takes one.
//
// The staging folder is written to <out-dir>/<base>/ (the name without the format), the archive
// to <out-dir>/<base>.<format>. The archive holds the folder <base>, so unpacking it gives a
// clean folder. Formats `tar.gz` and `zip` are made here; `exe` (the Inno Setup installer, made
// by .github/packaging/windows/build-installer.ps1) comes from the tool and is not made here.

'use strict';

const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const zlib = require('node:zlib');
const { execFileSync } = require('node:child_process');
const { packageName } = require('./packaging-names.js');
const { contentsOf } = require('./packaging-contents.js');
const { copyLicenses } = require('./packaging-licenses.js');
const { checkFolder } = require('./packaging-guard.js');
const { writeInventory } = require('./packaging-inventory.js');

/** The SHA-256 of a file, as 64 lower-case hex digits. */
function sha256(file) {
  return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
}

/** The base name of a package: the file name without the format. */
function baseName(product, version, system, arch, format) {
  return packageName(product, version, system, arch, format).replace(new RegExp(`\\.${format}$`), '');
}

/**
 * Assembles the staging folder of one package and returns its path.
 *
 * @param {object} options
 * @param {string} options.root the repository root
 * @param {string} options.product one of PRODUCTS
 * @param {string} options.version the version of the product
 * @param {string} options.system one of SYSTEMS
 * @param {string} options.arch one of ARCHS[system]
 * @param {string} options.format one of FORMATS[system][product]
 * @param {Object<string, string>} options.binaries the built programs, by name without suffix
 * @param {string} options.out the folder the package is written to
 * @param {string[]} options.lists the lists of licences that the build wrote (packaging-licenses.js)
 * @returns {string} the path of the staging folder
 */
function stage(options) {
  const { root, product, version, system, arch, format, binaries, out, lists = [] } = options;
  const base = baseName(product, version, system, arch, format);
  const folder = path.join(out, base);
  fs.rmSync(folder, { recursive: true, force: true });
  fs.mkdirSync(folder, { recursive: true });
  for (const entry of contentsOf(product, system, binaries)) {
    const from = path.isAbsolute(entry.from) ? entry.from : path.join(root, entry.from);
    const to = path.join(folder, entry.to);
    fs.mkdirSync(path.dirname(to), { recursive: true });
    fs.copyFileSync(from, to);
  }
  copyLicenses(root, folder, lists, product);
  writeInventory(folder);
  // Nothing of a game may be in the package; a finding stops the build.
  const findings = checkFolder(folder);
  if (findings.length > 0) {
    for (const finding of findings) console.error(`refused: ${finding}`);
    throw new Error(`${findings.length} file(s) of the package are refused; see LEGAL.md, copyright rule 1`);
  }
  return folder;
}

/** The time of the commit that is built (seconds), so that two builds of it date their files alike. */
function commitTime() {
  const time = Number(process.env.SOURCE_DATE_EPOCH
    || execFileSync('git', ['-C', __dirname, 'log', '-1', '--format=%ct'], { stdio: ['ignore', 'pipe', 'pipe'] }));
  if (!Number.isInteger(time) || time <= 0) throw new Error('no time of the commit: SOURCE_DATE_EPOCH is not a time in seconds');
  return time;
}

/** The checksum that a zip keeps of each file. */
function crc32(data) {
  let crc = 0xffffffff;
  for (const byte of data) crc = CRC[(crc ^ byte) & 0xff] ^ (crc >>> 8);
  return (crc ^ 0xffffffff) >>> 0;
}
const CRC = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let bit = 0; bit < 8; bit++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

/** Ends with the limit that is passed: this writer makes no zip64. */
function zipLimits(count, bytes) {
  if (count > 0xffff) throw new Error(`a zip holds at most 65,535 files, and the package has ${count}`);
  if (bytes > 0xffffffff) throw new Error('a zip holds at most 4 GiB, in one file and in all, and the package is larger');
}

/**
 * A zip of the folder itself: the files sorted by name, with forward slashes, dated `mtime`. Written here because
 * `Compress-Archive` of Windows PowerShell 5.1 writes backslashes into the names.
 */
function zip(folder, mtime) {
  const at = new Date(mtime * 1000);
  if (at.getUTCFullYear() < 1980) throw new Error('a zip cannot date a file before 1980, and the time of the commit is earlier');
  const time = (at.getUTCHours() << 11) | (at.getUTCMinutes() << 5) | (at.getUTCSeconds() >> 1);
  const date = ((at.getUTCFullYear() - 1980) << 9) | ((at.getUTCMonth() + 1) << 5) | at.getUTCDate();
  const files = [];
  const walk = (full, name) => {
    if (fs.statSync(full).isDirectory()) {
      for (const entry of fs.readdirSync(full).sort()) walk(path.join(full, entry), `${name}/${entry}`);
    } else {
      files.push([name, fs.readFileSync(full)]);
    }
  };
  walk(folder, path.basename(folder));
  zipLimits(files.length, 0);
  const parts = [];
  const central = [];
  let offset = 0;
  for (const [name, data] of files) {
    zipLimits(files.length, Math.max(data.length, offset));
    const packed = zlib.deflateRawSync(data, { level: 9 });
    const bytes = Buffer.from(name, 'utf8');
    // What the local header and the entry of the directory share: version, flags (UTF-8 names), method, time, sizes.
    const shared = Buffer.alloc(26);
    shared.writeUInt16LE(20, 0);
    shared.writeUInt16LE(0x800, 2);
    shared.writeUInt16LE(8, 4);
    shared.writeUInt16LE(time, 6);
    shared.writeUInt16LE(date, 8);
    shared.writeUInt32LE(crc32(data), 10);
    shared.writeUInt32LE(packed.length, 14);
    shared.writeUInt32LE(data.length, 18);
    shared.writeUInt16LE(bytes.length, 22);
    const local = Buffer.alloc(4);
    local.writeUInt32LE(0x04034b50);
    parts.push(local, shared, bytes, packed);
    const entry = Buffer.alloc(6);
    entry.writeUInt32LE(0x02014b50);
    entry.writeUInt16LE(20, 4);
    const rest = Buffer.alloc(14);
    rest.writeUInt32LE(offset, 10);
    central.push(entry, shared, rest, bytes);
    offset += 30 + bytes.length + packed.length;
  }
  const directory = Buffer.concat(central);
  zipLimits(files.length, offset);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(files.length, 8);
  end.writeUInt16LE(files.length, 10);
  end.writeUInt32LE(directory.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...parts, directory, end]);
}

/** One 512-byte ustar header. A name over 100 bytes is split at a slash into prefix and name. */
function tarHeader(name, mode, size, mtime, type) {
  let prefix = '';
  let rest = name;
  while (Buffer.byteLength(rest) > 100) {
    const at = rest.indexOf('/');
    if (at < 0 || at === rest.length - 1) throw new Error(`a name too long for a tar: ${name}`);
    prefix = prefix ? `${prefix}/${rest.slice(0, at)}` : rest.slice(0, at);
    rest = rest.slice(at + 1);
  }
  if (Buffer.byteLength(prefix) > 155) throw new Error(`a name too long for a tar: ${name}`);
  const header = Buffer.alloc(512);
  const octal = (value, at, width) => header.write(`${value.toString(8).padStart(width - 1, '0')}\0`, at);
  header.write(rest, 0);
  octal(mode, 100, 8);
  octal(0, 108, 8);
  octal(0, 116, 8);
  octal(size, 124, 12);
  octal(mtime, 136, 12);
  header.fill(' ', 148, 156);
  header.write(type, 156);
  header.write('ustar\x0000', 257);
  header.write(prefix, 345);
  octal(header.reduce((sum, byte) => sum + byte, 0), 148, 7);
  return header;
}

/**
 * A tar of the folder itself: sorted by name, owned by nobody in particular, every file dated `mtime`. Written here because
 * the tar of macOS and the one of Linux share no options for this.
 */
function tar(folder, mtime) {
  const blocks = [];
  const add = (full, name) => {
    const stat = fs.statSync(full);
    if (stat.isDirectory()) {
      blocks.push(tarHeader(`${name}/`, 0o755, 0, mtime, '5'));
      for (const entry of fs.readdirSync(full).sort()) add(path.join(full, entry), `${name}/${entry}`);
    } else {
      const data = fs.readFileSync(full);
      blocks.push(tarHeader(name, stat.mode & 0o111 ? 0o755 : 0o644, data.length, mtime, '0'), data);
      blocks.push(Buffer.alloc((512 - (data.length % 512)) % 512));
    }
  };
  add(folder, path.basename(folder));
  blocks.push(Buffer.alloc(1024));
  return Buffer.concat(blocks);
}

/**
 * Makes the archive of a staging folder. The archive holds the folder itself, so unpacking it
 * gives a clean folder of the base name.
 *
 * @param {string} folder the staging folder, made by stage()
 * @param {string} format `tar.gz` or `zip`
 * @param {string} out the folder the archive is written to
 * @returns {string} the path of the archive
 */
function archive(folder, format, out) {
  const base = path.basename(folder);
  const target = path.join(out, `${base}.${format}`);
  fs.rmSync(target, { force: true });
  if (format === 'tar.gz') {
    fs.writeFileSync(target, zlib.gzipSync(tar(folder, commitTime()), { level: 9 }));
  } else if (format === 'zip') {
    fs.writeFileSync(target, zip(folder, commitTime()));
  } else {
    throw new Error(`this script makes no ${format}; that format comes from the tools`);
  }
  return target;
}

module.exports = { sha256, baseName, stage, archive, zipLimits };

if (require.main === module) {
  const [product, version, system, arch, format, out, ...rest] = process.argv.slice(2);
  if (!product || !version || !system || !arch || !format || !out || rest.length === 0) {
    console.error('usage: node .github/scripts/packaging-pack.js <product> <version> <system> <arch> <format> <out-dir> <name=path>... <list.json>...');
    process.exit(2);
  }
  // The arguments with an `=` are the built programs; the others are the lists of licences.
  const pairs = rest.filter((each) => each.includes('='));
  const lists = rest.filter((each) => !each.includes('='));
  const binaries = {};
  for (const pair of pairs) {
    const at = pair.indexOf('=');
    if (at < 1) {
      console.error(`not a name=path pair: ${pair}`);
      process.exit(2);
    }
    binaries[pair.slice(0, at)] = pair.slice(at + 1);
  }
  const root = path.join(__dirname, '..', '..');
  const folder = stage({ root, product, version, system, arch, format, binaries, out, lists });
  if (format === 'tar.gz' || format === 'zip') {
    const target = archive(folder, format, out);
    console.log(target);
  } else {
    console.log(folder);
  }
}
