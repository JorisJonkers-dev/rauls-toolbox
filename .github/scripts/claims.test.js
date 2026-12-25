// SPDX-License-Identifier: GPL-3.0-only

// Unit tests of claims.js. The bot runs against a made-up GitHub, never the real one.
// Run: node --test .github/scripts/claims.test.js

'use strict';

const test = require('node:test');
const assert = require('node:assert');
const claims = require('./claims.js');
const { globsOverlap, firstOverlap, taskPaths, pathsToCompare, readState, renderStatus } = claims;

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

test('a glob that starts with a star keeps it, and a fence with a language is no path', () => {
  const body = '### Paths\n\n```text\n**/Cargo.toml\n* *.md\n```\n';
  assert.deepStrictEqual(taskPaths(body), ['**/Cargo.toml', '*.md']);
  assert.ok(firstOverlap(taskPaths(body), ['docs/a.md']));
});

test('a lock file does not count for a Task that can change a manifest of its workspace', () => {
  for (const paths of [
    ['crates/a/'], ['crates/a/Cargo.toml'], ['Cargo.toml'], ['crates/**'], ['**/Cargo.toml'], ['crates/a-*'],
    ['crates/a/*.toml'], ['xtask/'], ['workspace-hack/'],
  ]) {
    assert.deepStrictEqual(pathsToCompare(['Cargo.lock', ...paths]), paths);
  }
  for (const paths of [['engine/crates/a/'], ['engine/Cargo.toml'], ['engine/'], ['**/Cargo.toml']]) {
    assert.deepStrictEqual(pathsToCompare([...paths, './engine/Cargo.lock']), paths);
  }
  // Every other workspace is built from crates of the root workspace.
  const others = ['engine/Cargo.lock', 'apps/raul-desktop/Cargo.lock', 'fuzz/a/Cargo.lock', 'crates/a/fuzz/Cargo.lock'];
  for (const lock of others) {
    for (const own of [lock.replace('.lock', '.toml'), lock.replace('Cargo.lock', '')]) {
      assert.deepStrictEqual(pathsToCompare([lock, own]), [own]);
    }
  }
  assert.deepStrictEqual(pathsToCompare(['Cargo.lock', ...others, 'workspace-hack/Cargo.toml']), ['workspace-hack/Cargo.toml']);
});

test('a lock file counts when the Task names no manifest of its workspace', () => {
  for (const paths of [
    ['Cargo.lock'],
    ['Cargo.lock', 'crates/a/src/lib.rs'],
    ['Cargo.lock', 'crates/a/src/'],
    ['Cargo.lock', 'crates/a/src/*.rs'],
    ['Cargo.lock', 'docs/'],
    // The fuzz workspaces and some scripts have a lock file of their own.
    ['Cargo.lock', 'fuzz/a/'],
    ['Cargo.lock', 'crates/a/fuzz/Cargo.toml'],
    ['Cargo.lock', 'scripts/loot/oracle/a/Cargo.toml'],
    ['Cargo.lock', 'engine/crates/a/'],
    ['engine/Cargo.lock', 'crates/a/src/'],
    ['engine/Cargo.lock', 'apps/raul-desktop/'],
    ['apps/raul-desktop/Cargo.lock', 'apps/raul-desktop/src/'],
    ['apps/raul-desktop/Cargo.lock', 'engine/crates/a/'],
    ['fuzz/a/Cargo.lock', 'fuzz/b/Cargo.toml'],
    ['crates/a/fuzz/Cargo.lock', 'crates/b/fuzz/'],
    // A program of its own that is built from no crate of the repository.
    ['scripts/loot/oracle/a/Cargo.lock', 'scripts/loot/oracle/a/Cargo.toml'],
    // What the bot cannot read for certain does not excuse the lock file.
    ['Cargo.lock', '[a-z]*.toml'],
    ['Cargo.lock', 'crates/{a,b}/Cargo.toml'],
    ['Cargo.lock', 'Cargo.toml/'],
    // Quick to answer, however long the glob is.
    ['engine/Cargo.lock', `${'**/'.repeat(300)}none`],
  ]) {
    assert.deepStrictEqual(pathsToCompare(paths), paths);
  }
});

test('the page index does not count for a Task that can change a page', () => {
  const index = 'docs/features/INDEX.md';
  for (const paths of [['docs/features/a.md'], ['docs/features/'], ['docs/features/*.md'], ['docs/']]) {
    assert.deepStrictEqual(pathsToCompare([index, ...paths]), paths);
    assert.deepStrictEqual(pathsToCompare([...paths, `./${index}`]), paths);
  }
  for (const paths of [[index], [index, `./${index}`], [index, 'docs/tickets.md'], [index, 'docs/features/a.png']]) {
    assert.deepStrictEqual(pathsToCompare(paths), paths);
  }
});

/** A GitHub with these issues; `claims` maps an issue number to the state of its claim. */
function fakeGithub(issues, states) {
  const comments = {};
  for (const [number, state] of Object.entries(states)) {
    comments[number] = [{ id: Number(number), user: { type: 'Bot' }, body: renderStatus(state) }];
  }
  const reactions = [];
  const rest = {
    issues: {
      listComments: ({ issue_number: number }) => comments[number] || [],
      listForRepo: () => issues.filter((i) => i.labels.includes('claimed')),
      createComment: ({ issue_number: number, body }) => {
        comments[number] = [{ id: number, user: { type: 'Bot' }, body }];
      },
      updateComment: ({ comment_id: id, body }) => {
        comments[id][0].body = body;
      },
      addLabels: ({ issue_number: number }) => {
        issues.find((i) => i.number === number).labels.push('claimed');
      },
      removeLabel: () => {},
    },
    pulls: { list: () => [] },
    reactions: { createForIssueComment: ({ content }) => reactions.push(content) },
  };
  const paginate = async (endpoint, args) => (typeof endpoint === 'string' ? [] : endpoint(args));
  return { github: { rest, paginate }, comments, reactions };
}

function task(number, paths, labels = []) {
  const body = `### Paths\n\n\`\`\`\n${paths}\n\`\`\`\n\n### Lane\n\nagent\n`;
  return { number, state: 'open', labels, body };
}

const live = (agent) => ({ claimant: 'sam', agent, branch: 'feat/1-a', released_at: null });

/** Posts `/claim` on issue 2 while issue 1 has the given claim; returns the bot's answer. */
async function claimSecond(firstPaths, secondPaths, firstState) {
  const issues = [task(1, firstPaths, ['claimed']), task(2, secondPaths)];
  const fake = fakeGithub(issues, { 1: firstState });
  const context = {
    repo: { owner: 'o', repo: 'r' },
    eventName: 'issue_comment',
    payload: {
      issue: issues[1],
      comment: {
        id: 9,
        body: '/claim branch=feat/2-b agent=w2',
        user: { login: 'sam', type: 'User' },
        author_association: 'OWNER',
      },
    },
  };
  await claims({ github: fake.github, context, core: { warning() {} } });
  return { body: fake.comments[2][0].body, reactions: fake.reactions };
}

test('a claim that overlaps a live one is refused and names the issue', async () => {
  const { body, reactions } = await claimSecond('docs/', 'docs/a.md', live('w1'));
  assert.match(body, /\nLast request: refused: its Paths overlap those of #1 \(`docs\/a\.md` and `docs\/`\)/);
  assert.ok(!readState(body).claimant);
  assert.deepStrictEqual(reactions, ['-1']);
});

test('a claim that overlaps nothing, or only a released claim, is accepted', async () => {
  const released = { ...live('w1'), released_at: '2026-01-01T00:00:00Z' };
  for (const [paths, state] of [['docs/', live('w1')], ['xtask/', released]]) {
    const { body, reactions } = await claimSecond(paths, 'xtask/src/main.rs', state);
    assert.ok(body.endsWith('\nLast request: claim accepted. Work may start.'), body);
    assert.strictEqual(readState(body).agent, 'w2');
    assert.deepStrictEqual(reactions, ['+1']);
  }
});

test('two Tasks that each add a crate can be claimed at once, two updates of the lock file cannot', async () => {
  const crates = await claimSecond('Cargo.lock\ncrates/a/', 'Cargo.lock\ncrates/b/', live('w1'));
  assert.deepStrictEqual(crates.reactions, ['+1']);
  const update = await claimSecond('Cargo.lock\ncrates/a/', 'Cargo.lock', live('w1'));
  assert.deepStrictEqual(update.reactions, ['+1']);
  const updates = await claimSecond('Cargo.lock', 'Cargo.lock', live('w1'));
  assert.deepStrictEqual(updates.reactions, ['-1']);
});

test('the limit is still held: one live claim per agent id', async () => {
  const { body } = await claimSecond('docs/', 'xtask/', live('w2'));
  assert.match(body, /refused: the claimant already holds 1 open claim/);
});
