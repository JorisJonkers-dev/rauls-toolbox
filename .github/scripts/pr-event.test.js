// SPDX-License-Identifier: GPL-3.0-only

const assert = require('node:assert');
const test = require('node:test');
const { variables, envFile } = require('./pr-event.js');

const pull = (changes = {}) => ({
  number: 7,
  state: 'open',
  title: 'chore: release main',
  body: null,
  user: { login: 'github-actions[bot]' },
  head: { sha: 'aaa', ref: 'release-please--branches--main', repo: { full_name: 'o/r' } },
  base: { sha: 'bbb', ref: 'main' },
  ...changes,
});
const run = { sha: 'aaa', repository: 'o/r' };

test('the variables are those of the event', () => {
  const values = variables(pull(), run);
  assert.strictEqual(values.EVENT_BASE, 'bbb');
  assert.strictEqual(values.PR_AUTHOR, 'github-actions[bot]');
  assert.strictEqual(values.PR_BODY, '');
});

test('only the pull request whose head is checked is taken', () => {
  assert.throws(() => variables(pull(), { ...run, sha: 'ccc' }), /not the head/);
  assert.throws(() => variables(pull({ state: 'closed' }), run), /not open/);
  const fork = { sha: 'aaa', ref: 'x', repo: { full_name: 'other/r' } };
  assert.throws(() => variables(pull({ head: fork }), run), /another repository/);
});

test('a value cannot end itself and set another variable', () => {
  const text = envFile({ PR_BODY: 'a\nEOF\nBASE=x' });
  const [first, ...rest] = text.split('\n');
  const end = first.split('<<')[1];
  assert.strictEqual(rest.indexOf(end), 3);
});
