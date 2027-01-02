// SPDX-License-Identifier: GPL-3.0-only
//
// The game-content rules of `cargo xtask guard` (xtask/src/guard/rules.rs) over the folder that
// is packed, so that no file of a game goes into a package (LEGAL.md, copyright rule 1).
//
// The guard itself checks the tracked files of the repository and refuses every executable,
// because no program may be committed. A package exists to carry this project's own programs,
// so the rules here refuse what is of a game and let the project's own binaries through:
//
//   - refused: the game's formats by extension and by magic bytes (plugins, archives, meshes,
//     animations, textures, audio, movies, saves), and images, which a package has no use for;
//   - allowed: the project's own executables (raul, nvengine, raul-desktop and what the bundler
//     of Tauri puts beside them), the licence texts and the checksums.
//
// The game lists stay next to the ones of the guard: a change to one asks for a change to the
// other.

'use strict';

const fs = require('node:fs');
const path = require('node:path');

/** Extensions of the game's own formats, refused outright, whatever the file contains. */
const GAME_EXTENSIONS = new Map([
  ['esm', 'game plugin'],
  ['esp', 'game plugin'],
  ['bsa', 'game archive'],
  ['nif', 'game mesh'],
  ['kf', 'game animation'],
  ['egm', 'FaceGen file'],
  ['egt', 'FaceGen file'],
  ['tri', 'FaceGen file'],
  ['dds', 'texture'],
  ['ogg', 'audio'],
  ['wav', 'audio'],
  ['mp3', 'audio'],
  ['lip', 'lip-sync file'],
  ['bik', 'movie'],
  ['fos', 'game save'],
]);

/** Extensions of image files. A package carries none; every image is refused. */
const IMAGE_EXTENSIONS = new Set(['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'tga', 'tif', 'tiff', 'ico', 'icns', 'svg']);

/** What a file's first bytes say it is: `game` for a format of the game, `image` for a picture. */
function sniff(head) {
  const text = head.toString('latin1');
  if (head.length >= 3 && head[0] === 0x42 && head[1] === 0x53 && head[2] === 0x41) return 'game archive (BSA)';
  if (text.startsWith('TES4') || text.startsWith('TES5') || text.startsWith('FalloutNV')) return 'game plugin';
  if (head.length >= 4 && head[0] === 0x44 && head[1] === 0x44 && head[2] === 0x53 && head[3] === 0x20) return 'texture (DDS)';
  if (text.startsWith('OggS')) return 'audio (Ogg)';
  if (text.startsWith('RIFF') && text.slice(8, 12).includes('WAVE')) return 'audio (WAV)';
  if (text.startsWith('BINK') || text.startsWith('BIKi')) return 'movie (Bink)';
  if (head.length >= 8 && head[0] === 0x89 && head[1] === 0x50 && head[2] === 0x4e && head[3] === 0x47) return 'image';
  if (head.length >= 3 && head[0] === 0xff && head[1] === 0xd8 && head[2] === 0xff) return 'image';
  if (text.startsWith('GIF8')) return 'image';
  return null;
}

/**
 * Checks one file of a package and returns every reason to refuse it, as strings.
 *
 * @param {string} name the path of the file inside the package, with forward slashes
 * @param {Buffer} head at least its first 64 bytes, or the whole file when it is shorter
 * @returns {string[]} the reasons to refuse the file; empty when it passes
 */
function checkFile(name, head) {
  const findings = [];
  const ext = name.includes('.') ? name.split('.').pop().toLowerCase() : '';
  if (GAME_EXTENSIONS.has(ext)) {
    findings.push(`${name}: ${GAME_EXTENSIONS.get(ext)} (.${ext})`);
  }
  if (IMAGE_EXTENSIONS.has(ext)) {
    findings.push(`${name}: an image (.${ext}); a package carries none`);
  }
  const sniffed = sniff(head);
  if (sniffed !== null) {
    findings.push(`${name}: ${sniffed} by its first bytes`);
  }
  return findings;
}

/**
 * Checks every file of a folder and returns every reason to refuse one.
 *
 * @param {string} folder the folder that is packed
 * @returns {string[]} the reasons; empty when every file passes
 */
function checkFolder(folder) {
  const findings = [];
  const walk = (dir, prefix) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const full = path.join(dir, entry.name);
      const name = prefix ? `${prefix}/${entry.name}` : entry.name;
      if (entry.isDirectory()) {
        walk(full, name);
      } else if (entry.isFile()) {
        const size = fs.statSync(full).size;
        const fd = fs.openSync(full, 'r');
        const head = Buffer.alloc(Math.min(size, 64));
        try {
          fs.readSync(fd, head, 0, head.length, 0);
        } finally {
          fs.closeSync(fd);
        }
        findings.push(...checkFile(name, head));
      }
    }
  };
  walk(folder, '');
  return findings;
}

module.exports = { GAME_EXTENSIONS, IMAGE_EXTENSIONS, sniff, checkFile, checkFolder };
