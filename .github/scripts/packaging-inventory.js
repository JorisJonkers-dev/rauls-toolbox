// SPDX-License-Identifier: GPL-3.0-only
// INSTALLED-FILES.sha256, the list of the files of a tarball and a zip. Raul's own update reads it
// (crates/raul-core/src/selfupdate/extract.rs: parse_inventory and check_unit) and installs nothing whose files and list
// differ. Its form: a line for each file of the package, in folders too, as `<sha-256><two spaces><path>`; the path is
// relative to the folder of the package and has `/`; the list does not name itself; every line ends with a line feed.
// The Windows installer leaves the file out (raul.iss): an installed copy is not updated by Raul.
//
//   node packaging-inventory.js <folder>     checks the folder against its list, as the update does
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');

const INVENTORY = 'INSTALLED-FILES.sha256';

/** Every file below `folder` but the list, as `/` paths in name order, each with its SHA-256. */
function filesOf(folder) {
  const found = [];
  const walk = (dir, prefix) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const full = path.join(dir, entry.name);
      const name = prefix ? `${prefix}/${entry.name}` : entry.name;
      if (entry.isDirectory()) walk(full, name);
      else if (!entry.isFile()) throw new Error(`${name} is no file, and a package holds nothing else`);
      else if (name !== INVENTORY) found.push([name, crypto.createHash('sha256').update(fs.readFileSync(full)).digest('hex')]);
    }
  };
  walk(folder, '');
  return found;
}

/** Writes the list of a package's folder. */
function writeInventory(folder) {
  fs.writeFileSync(path.join(folder, INVENTORY), filesOf(folder).map(([name, hash]) => `${hash}  ${name}\n`).join(''));
}

/** Ends with an error unless the folder holds exactly what its list says. */
function checkInventory(folder) {
  const listed = fs.readFileSync(path.join(folder, INVENTORY), 'utf8');
  const present = filesOf(folder).map(([name, hash]) => `${hash}  ${name}\n`).join('');
  if (listed !== present) throw new Error(`${folder} does not match its ${INVENTORY}`);
}

module.exports = { INVENTORY, writeInventory, checkInventory };

if (require.main === module) {
  checkInventory(process.argv[2]);
  console.log(`ok   the files are those of ${INVENTORY}`);
}
