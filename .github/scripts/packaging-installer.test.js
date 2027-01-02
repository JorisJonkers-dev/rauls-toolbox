// SPDX-License-Identifier: GPL-3.0-only
'use strict';

// Checks that the Pascal strings of the [Code] section of raul.iss are closed after the
// preprocessor variables {#…} are replaced, for both products. Inno Setup is not on every
// machine; this test catches an apostrophe in a name that would end a string early, as
// `Raul's Toolbox` did before AppTitleCode doubled it.

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ISS = path.join(__dirname, '..', 'packaging', 'windows', 'raul.iss');

/** The define values for one product, as the preprocessor would make them. */
function definesFor(product) {
  const appTitle = product === 'raul' ? "Raul's Toolbox" : product;
  return {
    Product: product,
    Version: '0.1.0',
    AppTitle: appTitle,
    // AppTitleCode is StringChange(AppTitle, "'", "''"): every apostrophe doubled.
    AppTitleCode: appTitle.replace(/'/g, "''"),
    AppId: product === 'raul'
      ? '{8F3A2B1C-9D4E-4F6A-B7C8-1E2D3F4A5B6C}'
      : '{3A7B9C2D-1E4F-4A6B-8C9D-2E3F4A5B6C7D}',
    MainExe: product === 'raul' ? 'raul-desktop.exe' : `${product}.exe`,
  };
}

/** Replaces {#Name} with the value of the define. */
function expand(text, defines) {
  return text.replace(/\{#(\w+)\}/g, (match, name) => {
    const value = defines[name];
    if (value === undefined) throw new Error(`no define for {#${name}}`);
    return value;
  });
}

/** The [Code] section of the script (the section header at the start of a line). */
function codeSection(text) {
  const match = text.match(/^\[Code\]$/m);
  assert.ok(match, 'the script has a [Code] section');
  return text.slice(match.index);
}

/**
 * Checks that every single-quoted Pascal string in the text is closed. Inside a string, two
 * single quotes are one escaped quote; a single quote outside a string opens one. Comments
 * (// and ;) are skipped.
 */
function assertStringsClosed(text, what) {
  let inString = false;
  let inComment = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (inComment) {
      if (c === '\n') inComment = false;
      continue;
    }
    if (!inString && c === '/' && text[i + 1] === '/') {
      inComment = true;
      i++;
      continue;
    }
    if (!inString && c === ';') {
      inComment = true;
      continue;
    }
    if (c !== "'") continue;
    if (inString && text[i + 1] === "'") {
      i++; // An escaped quote inside a string.
      continue;
    }
    inString = !inString;
  }
  assert.ok(!inString, `${what}: a Pascal string is not closed`);
}

for (const product of ['raul', 'nvengine']) {
  test(`the Pascal strings of [Code] are closed for ${product}`, () => {
    const text = fs.readFileSync(ISS, 'utf8');
    const defines = definesFor(product);
    const code = expand(codeSection(text), defines);
    assertStringsClosed(code, product);
  });

  test(`the [Code] section uses AppTitleCode, not AppTitle, for ${product}`, () => {
    const text = fs.readFileSync(ISS, 'utf8');
    const code = codeSection(text);
    // In [Code], the name must go through AppTitleCode (apostrophes doubled), never AppTitle.
    assert.ok(
      !code.includes('{#AppTitle}'),
      `${product}: [Code] must not use {#AppTitle} directly`,
    );
  });
}
