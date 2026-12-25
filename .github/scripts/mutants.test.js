// SPDX-License-Identifier: GPL-3.0-only
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const run = require('./mutants.js');
const { LONGEST_BODY, MARK, item, readResult, section, withNight } = run;

const place = { prefix: 'engine/', url: 'https://example.org/o/r', sha: 'abc' };
const lineOf = (n) => `crates/a/src/lib.rs:${n}:5: replace one -> u32 with 0`;

/** A folder as cargo-mutants leaves it: `made` holds the lines of each list, and `all` how many mutants there were. */
function leave(folder, all, made) {
  fs.mkdirSync(folder, { recursive: true });
  fs.writeFileSync(path.join(folder, 'mutants.json'), JSON.stringify(Array(all).fill({})));
  for (const [name, list] of Object.entries(made)) fs.writeFileSync(path.join(folder, `${name}.txt`), list.join('\n') + '\n');
}

function world(issues = []) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'mutants-'));
  const done = [];
  const github = {
    paginate: async (_, query) => { done.push(['list', query.creator]); return issues; },
    rest: { issues: {
      listForRepo: null,
      update: async (call) => done.push(['update', call.issue_number, call.body]),
      create: async (call) => { done.push(['create', call.title, call.body]); return { data: { number: 9 } }; },
    } },
  };
  const context = { repo: { owner: 'o', repo: 'r' }, serverUrl: 'https://example.org', sha: 'abc', runId: 7 };
  return { folder, done, go: () => run({ github, context, core: { info() {} }, folder }) };
}
const bot = { login: 'github-actions[bot]' };

test('a mutant links to its line in the commit, with the folder of its workspace', () => {
  assert.equal(item(lineOf(3), place),
    '- [`engine/crates/a/src/lib.rs:3`](https://example.org/o/r/blob/abc/engine/crates/a/src/lib.rs#L3) `replace one -> u32 with 0`');
});

test('what a mutant says cannot leave its code span', () => {
  assert.equal(item('a.rs:1:1: replace `x` with @someone', place).split('`').length - 1, 4);
  assert.equal(item('no place `at all`', place), "- `no place 'at all'`");
});

test('mutants without a place in the time are counted, and none is called noticed', () => {
  const { folder } = world();
  leave(folder, 10, { missed: [lineOf(1), lineOf(2)], caught: [lineOf(3)], timeout: [lineOf(4)], unviable: [lineOf(5)] });
  const result = readResult(folder);
  assert.deepEqual([result.all, result.tried, result.missed.length, result.slow.length], [10, 5, 2, 1]);
  const text = section({ ...place, day: 'd', runUrl: 'u', results: [{ name: 'root', prefix: '', result }] });
  assert.match(text, /2 of 5 mutants went unnoticed\. The time was up before the other 5 were tried\./);
});

test('a folder without a list of mutants is no result', () => {
  assert.equal(readResult(world().folder), null);
  const text = section({ ...place, day: 'd', runUrl: 'u', results: [{ name: 'engine', prefix: '', result: null }] });
  assert.match(text, /No mutant was tried:/);
});

test('the first survivors open an issue, and the next night writes to the same one', async () => {
  const first = world();
  leave(path.join(first.folder, 'root'), 1, { missed: [lineOf(1)] });
  await first.go();
  assert.deepEqual(first.done.map(([what]) => what), ['list', 'create']);
  const body = first.done[1][2];
  assert.ok(body.startsWith(MARK));

  const next = world([{ number: 4, user: bot, body: body.replace(/^## .*$/m, '## 2026-01-01') }]);
  leave(path.join(next.folder, 'engine'), 1, { missed: [lineOf(8)] });
  await next.go();
  const [, [what, number, both]] = next.done;
  assert.deepEqual([what, number], ['update', 4]);
  assert.ok(both.indexOf('lib.rs:8`') > 0 && both.indexOf('lib.rs:8`') < both.indexOf('lib.rs:1`'));
});

test('a night without survivors is written down, but opens nothing', async () => {
  const quiet = world();
  leave(path.join(quiet.folder, 'root'), 1, { caught: [lineOf(1)] });
  await quiet.go();
  assert.deepEqual(quiet.done.map(([what]) => what), ['list']);
  const open = world([{ number: 4, user: bot, body: MARK }]);
  leave(path.join(open.folder, 'root'), 1, { caught: [lineOf(1)] });
  await open.go();
  assert.match(open.done[1][2], /0 of 1 mutants went unnoticed/);
});

test('a night in which nothing was tried changes nothing', async () => {
  const none = world([{ number: 4, user: bot, body: MARK }]);
  leave(path.join(none.folder, 'root'), 0, {});
  await none.go();
  assert.deepEqual(none.done, []);
});

test('an issue of somebody else with the mark, and a pull request, are left alone', async () => {
  const other = world([
    { number: 1, user: { login: 'somebody' }, body: MARK },
    { number: 2, user: bot, body: MARK, pull_request: {} },
  ]);
  leave(path.join(other.folder, 'root'), 1, { missed: [lineOf(1)] });
  await other.go();
  assert.equal(other.done[1][0], 'create');
});

test('the nights before stay as long as they fit, and one day has one section', () => {
  const night = (day, size = 0) => `<!-- night -->\n## ${day}\n${'x'.repeat(size)}\n`;
  let body = '';
  for (let day = 1; day <= 9; day++) body = withNight(body, night(`day ${day}`));
  assert.deepEqual([...body.matchAll(/^## day (\d)$/gm)].map((found) => found[1]), ['9', '8', '7', '6', '5', '4', '3']);
  assert.equal(withNight(body, night('day 9')).match(/^## day 9$/gm).length, 1);
  body = withNight(withNight('', night('old', 40000)), night('new', 40000));
  assert.ok(body.includes('## new') && !body.includes('## old'));
  body = withNight('', `${night('long')}${'a line\n'.repeat(20000)}`);
  assert.ok(body.length < LONGEST_BODY + 100 && body.endsWith('\nThe list is cut here.\n'));
});
