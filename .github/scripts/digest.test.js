// SPDX-License-Identifier: GPL-3.0-only

// Tests of digest.js with a made-up GitHub: no Discussion yet, one, several, one on the second
// page, the category missing, one by a stranger, and no `@` in the comment.
// Run: node --test .github/scripts/digest.test.js

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const run = require('./digest.js');

const CATEGORY = { id: 'cat-1', name: 'Announcements' };

/**
 * A Discussion as the GraphQL API returns it. By default it is the workflow's own: the API was asked on
 * 2 January 2027 for the author of a comment of the workflows here and answered with these three values.
 */
function discussion(number, { title = 'Daily digest', type = 'Bot', login = 'github-actions', association = 'NONE' } = {}) {
  return {
    id: `d-${number}`, number, title, author: { __typename: type, login }, authorAssociation: association,
  };
}

/**
 * A made-up GitHub. `categories` are the repository's Discussion categories, `pages` the pages
 * of Discussions in the category (one array per page), `pulls`, `issues` and `runs` what the
 * REST calls answer. Everything is recorded in `calls`.
 */
function world({ categories = [CATEGORY], pages = [[]], pulls = [], issues = {}, runs = [],
  created = { id: 'd-new', number: 99 } } = {}) {
  const calls = { comments: [], created: [], info: [], failed: null };
  const pullsList = () => {};
  const issuesList = () => {};
  const github = {
    graphql: async (query, vars) => {
      if (query.includes('discussionCategories')) {
        return { repository: { id: 'repo-1', discussionCategories: { nodes: categories } } };
      }
      if (query.includes('createDiscussion')) {
        calls.created.push(vars);
        return { createDiscussion: { discussion: created } };
      }
      if (query.includes('addDiscussionComment')) {
        calls.comments.push(vars);
        return { addDiscussionComment: { comment: { id: 'c-1' } } };
      }
      const page = vars.after == null ? 0 : Number(vars.after) + 1;
      return {
        repository: {
          discussions: {
            nodes: pages[page] || [],
            pageInfo: { hasNextPage: page + 1 < pages.length, endCursor: String(page) },
          },
        },
      };
    },
    paginate: async (fn, params) => (fn === pullsList ? pulls : issues[params.labels] || []),
    rest: {
      pulls: { list: pullsList },
      issues: { listForRepo: issuesList },
      repos: { get: async () => ({ data: { default_branch: 'main' } }) },
      actions: { listWorkflowRunsForRepo: async () => ({ data: { workflow_runs: runs } }) },
    },
  };
  const context = { repo: { owner: 'o', repo: 'r' } };
  const core = {
    info: (message) => calls.info.push(message),
    setFailed: (message) => { calls.failed = message; },
  };
  return { calls, go: () => run({ github, context, core }) };
}

test('no Discussion yet: the script opens one in the category and comments on it', async () => {
  const w = world();
  await w.go();
  assert.equal(w.calls.failed, null);
  assert.equal(w.calls.created.length, 1);
  const [vars] = w.calls.created;
  assert.equal(vars.repositoryId, 'repo-1');
  assert.equal(vars.categoryId, 'cat-1');
  assert.equal(vars.title, 'Daily digest');
  // The body says what the comments hold and which workflow writes them.
  assert.match(vars.body, /one comment per day/);
  assert.match(vars.body, /digest\.yml/);
  assert.equal(w.calls.comments.length, 1);
  assert.equal(w.calls.comments[0].id, 'd-new');
});

test('one Discussion by the workflow itself is taken, and none is opened', async () => {
  const w = world({ pages: [[discussion(4)]] });
  await w.go();
  assert.equal(w.calls.failed, null);
  assert.equal(w.calls.created.length, 0);
  assert.equal(w.calls.comments.length, 1);
  assert.equal(w.calls.comments[0].id, 'd-4');
});

test('one Discussion by a maintainer is taken', async () => {
  const w = world({ pages: [[discussion(7, { type: 'User', login: 'someone', association: 'OWNER' })]] });
  await w.go();
  assert.equal(w.calls.failed, null);
  assert.equal(w.calls.comments[0].id, 'd-7');
});

test('several: the oldest is taken, and the log says so', async () => {
  const w = world({ pages: [[discussion(9), discussion(3), discussion(5)]] });
  await w.go();
  assert.equal(w.calls.failed, null);
  assert.equal(w.calls.created.length, 0);
  assert.equal(w.calls.comments[0].id, 'd-3');
  assert.ok(w.calls.info.some((m) => m.includes('Several') && m.includes('#3')), w.calls.info.join('\n'));
});

test('a Discussion on the second page is found', async () => {
  const other = (n) => discussion(n, { title: 'Something else' });
  const w = world({ pages: [[other(1), other(2)], [discussion(8)]] });
  await w.go();
  assert.equal(w.calls.failed, null);
  assert.equal(w.calls.comments[0].id, 'd-8');
});

test('the category missing fails with one plain sentence that says what to do', async () => {
  const w = world({ categories: [{ id: 'cat-9', name: 'General' }] });
  await w.go();
  assert.match(w.calls.failed, /Announcements/);
  assert.match(w.calls.failed, /create/i);
  assert.match(w.calls.failed, /Announcement/);
  assert.ok(!w.calls.failed.includes('. '), 'one sentence: ' + w.calls.failed);
  assert.equal(w.calls.comments.length, 0);
  assert.equal(w.calls.created.length, 0);
});

test('one by a stranger is not taken, and no second one is opened', async () => {
  const w = world({ pages: [[discussion(5, { type: 'User', login: 'stranger', association: 'NONE' })]] });
  await w.go();
  assert.match(w.calls.failed, /#5/);
  assert.equal(w.calls.comments.length, 0);
  assert.equal(w.calls.created.length, 0);
  assert.ok(w.calls.info.some((m) => m.includes('#5')), w.calls.info.join('\n'));
});

test('only the workflow or a member with write access may be taken', () => {
  assert.equal(run.mayTake(discussion(1)), true);
  assert.equal(run.mayTake(discussion(1, { type: 'User', login: 'someone', association: 'MEMBER' })), true);
  assert.equal(run.mayTake(discussion(1, { type: 'User', login: 'someone', association: 'COLLABORATOR' })), true);
  assert.equal(run.mayTake(discussion(1, { type: 'User', login: 'stranger', association: 'NONE' })), false);
  assert.equal(run.mayTake(discussion(1, { type: 'User', login: 'stranger', association: 'CONTRIBUTOR' })), false);
  assert.equal(run.mayTake(discussion(1, { type: 'User', login: 'stranger', association: 'FIRST_TIMER' })), false);
  assert.equal(run.mayTake(discussion(1, { login: 'another-app' })), false);
  assert.equal(run.mayTake({ ...discussion(1), author: null }), false);
});

test('a run from a fork says nothing about `main`', async () => {
  const at = (full_name, name, conclusion) => ({
    name, conclusion, html_url: `https://example.org/${name}`, head_repository: { full_name },
  });
  const w = world({
    pages: [[discussion(4)]],
    runs: [at('stranger/r', 'hidden', 'success'), at('stranger/r', 'planted', 'failure'), at('o/r', 'hidden', 'failure')],
  });
  await w.go();
  const { body } = w.calls.comments[0];
  assert.match(body, /hidden/);
  assert.doesNotMatch(body, /planted/);
});

test('nobody is named with an `@` in the comment', async () => {
  const now = new Date().toISOString();
  const w = world({
    pages: [[discussion(4)]],
    pulls: [{
      number: 1, title: 'Fix the thing @someone asked', merged_at: now, updated_at: now,
      labels: [{ name: 'area:ci' }],
    }],
    issues: { claimed: [{ number: 2, title: 'A task for @other' }], 'needs-owner': [] },
    runs: [{ name: 'nightly @home', conclusion: 'failure', html_url: 'https://example.org/run/1', head_repository: { full_name: 'o/r' } }],
  });
  await w.go();
  assert.equal(w.calls.failed, null);
  const body = w.calls.comments[0].body;
  assert.ok(!/@[A-Za-z0-9]/.test(body), body);
  // The text is still readable, only the mention is broken.
  assert.match(body, /someone/);
  assert.match(body, /nightly/);
});
