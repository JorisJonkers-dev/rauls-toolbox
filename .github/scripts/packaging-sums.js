// SPDX-License-Identifier: GPL-3.0-only
// The checksum list of a system: one line for each file, two spaces, a line feed alone at the end and no byte order mark,
// as sha256sum reads it on any system. Windows PowerShell writes carriage returns, which the check refuses. The check is
// here too, because a macOS runner need not have sha256sum.
//
//   node packaging-sums.js <list> <file>...      writes the list
//   node packaging-sums.js --check <system> <dir>
//     the folder holds SHA256SUMS-<system> and the files it names, each whole, and nothing else but other lists
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');

const sha256 = (file) => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');

/** Writes the list of `files` to `list`. */
function write(list, files) {
  fs.writeFileSync(list, files.map((file) => `${sha256(file)}  ${path.basename(file)}\n`).join(''));
}

/** Ends with an error unless the list of `system` in `dir` and the files beside it agree. */
function check(system, dir) {
  const sums = `SHA256SUMS-${system}`;
  const list = path.join(dir, sums);
  if (!fs.existsSync(list)) throw new Error(`no checksum list for ${system}`);
  const text = fs.readFileSync(list, 'utf8');
  if (text.includes('\r')) throw new Error(`${sums} has carriage returns; a checksum list has line feeds alone`);
  if (!text.endsWith('\n')) throw new Error(`${sums} is empty or its last line is cut off`);
  const listed = new Set();
  for (const line of text.slice(0, -1).split('\n')) {
    const [, hash, name] = /^([0-9a-f]{64})  ([^/\\]+)$/.exec(line) ?? [];
    if (!name || listed.has(name)) throw new Error(`${sums} has a line that cannot be read or names a file twice: ${line}`);
    listed.add(name);
    const file = path.join(dir, name);
    if (!fs.statSync(file, { throwIfNoEntry: false })?.isFile()) throw new Error(`${name} is in ${sums} and is no file here`);
    if (sha256(file) !== hash) throw new Error(`${name} does not match its checksum in ${sums}`);
    console.log(`${name}: OK`);
  }
  for (const name of fs.readdirSync(dir)) {
    if (!name.startsWith('SHA256SUMS-') && !listed.has(name)) throw new Error(`${name} is not in the checksum list for ${system}`);
  }
}

if (require.main === module) {
  const args = process.argv.slice(2);
  try {
    if (args[0] === '--check' && args.length === 3) check(args[1], args[2]);
    else if (args.length >= 2 && !args[0].startsWith('-')) write(args[0], args.slice(1));
    else throw new Error('usage: node .github/scripts/packaging-sums.js <list> <file>... | --check <system> <dir>');
  } catch (error) {
    console.error(`::error::${error.message}`);
    process.exit(1);
  }
}
