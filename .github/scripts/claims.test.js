// SPDX-License-Identifier: GPL-3.0-only

// Unit tests of the pure functions of claims.js. Run: node --test .github/scripts/

'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { globsOverlap, firstOverlap, taskPaths } = require('./claims.js');

test('a folder overlaps what is below it and the other way round', () => {
  assert.ok(globsOverlap('xtask/src/hook/', 'xtask/src/hook/decide.rs'));
  assert.ok(globsOverlap('xtask/src/hook/decide.rs', 'xtask/src/hook/'));
  assert.ok(globsOverlap('xtask/', 'xtask/src/hook/'));
  assert.ok(globsOverlap('.claude/**', '.claude/skills/claim/SKILL.md'));
});

test('globs with a common fixed prefix overlap', () => {
  assert.ok(globsOverlap('crates/nv*', 'crates/nvdata/**'));
  assert.ok(globsOverlap('docs/**', 'docs/features/**'));
  assert.ok(globsOverlap('**', 'anything/at/all.rs'));
});

test('globs with different fixed parts do not overlap', () => {
  assert.ok(!globsOverlap('xtask/src/hook/', 'xtask/src/agent.rs'));
  assert.ok(!globsOverlap('crates/data/**', 'crates/raul/**'));
  assert.ok(!globsOverlap('docs/a*', 'docs/b/**'));
});

test('two plain paths overlap only when they are the same', () => {
  assert.ok(globsOverlap('AGENTS.md', 'AGENTS.md'));
  assert.ok(!globsOverlap('AGENTS.md', 'AGENTS.mdx'));
  assert.ok(!globsOverlap('xtask/src/main.rs', 'xtask/src/main.rs.bak'));
});

test('the first overlapping pair is named and no overlap gives null', () => {
  assert.deepStrictEqual(firstOverlap(['a/x.rs', 'b/'], ['c/', 'b/y.rs']), {
    mine: 'b/',
    theirs: 'b/y.rs',
  });
  assert.strictEqual(firstOverlap(['a/'], ['b/']), null);
  assert.strictEqual(firstOverlap([], ['b/']), null);
});

test('the paths of an issue form lose fences and list marks', () => {
  const body = '### Area\n\nxtask\n\n### Paths\n\n```\nxtask/src/claim.rs\n- `docs/tickets.md`\n```\n\n### Done when\n\nx';
  assert.deepStrictEqual(taskPaths(body), ['xtask/src/claim.rs', 'docs/tickets.md']);
  assert.deepStrictEqual(taskPaths('no form'), []);
});
