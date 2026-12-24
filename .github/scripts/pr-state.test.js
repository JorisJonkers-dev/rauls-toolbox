// SPDX-License-Identifier: GPL-3.0-only

// Unit tests of pr-base.sh and pr-labels.sh, in repositories made by the test and with a made-up `gh`.
// Run: node --test .github/scripts/pr-state.test.js

'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

/** A folder that goes away with the test. */
function folder(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pr-state-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

/** Runs a script with an empty GITHUB_ENV and GITHUB_OUTPUT; returns what it wrote to them. */
function run(t, script, cwd, env) {
  const dir = folder(t);
  const files = { GITHUB_ENV: path.join(dir, 'env'), GITHUB_OUTPUT: path.join(dir, 'output') };
  for (const file of Object.values(files)) fs.writeFileSync(file, '');
  const { status, stdout, stderr } = spawnSync('bash', [path.join(__dirname, script)], {
    cwd,
    encoding: 'utf8',
    env: { ...process.env, ...files, ...env },
  });
  const read = (name) => fs.readFileSync(files[name], 'utf8');
  return { status, stdout, stderr, env: read('GITHUB_ENV'), output: read('GITHUB_OUTPUT') };
}

/**
 * A pull request that stayed open: `old` is main when it was opened, `main` is main today, `head` is the
 * pull request, and the merge of `head` into `main` is checked out.
 */
function openPullRequest(t) {
  const dir = folder(t);
  const git = (...args) => {
    const result = spawnSync('git', args, {
      cwd: dir,
      encoding: 'utf8',
      env: {
        ...process.env,
        GIT_CONFIG_GLOBAL: os.devNull,
        GIT_CONFIG_SYSTEM: os.devNull,
        GIT_AUTHOR_NAME: 't',
        GIT_AUTHOR_EMAIL: 't@example.invalid',
        GIT_COMMITTER_NAME: 't',
        GIT_COMMITTER_EMAIL: 't@example.invalid',
      },
    });
    assert.strictEqual(result.status, 0, result.stderr);
    return result.stdout.trim();
  };
  const commit = (file) => {
    fs.writeFileSync(path.join(dir, file), file);
    git('add', file);
    git('commit', '-qm', file);
    return git('rev-parse', 'HEAD');
  };
  git('init', '-q', '-b', 'main');
  const old = commit('old');
  git('switch', '-qc', 'change');
  const head = commit('mine');
  git('switch', '-q', 'main');
  const main = commit('merged-by-others');
  git('switch', '-q', '--detach', 'main');
  git('merge', '-q', '--no-ff', '-m', 'merge', 'change');
  return { dir, git, old, main, head };
}

test('the base is the main that the pull request is merged with, not the one it was opened on', (t) => {
  const { dir, git, old, main, head } = openPullRequest(t);
  const result = run(t, 'pr-base.sh', dir, { EVENT_BASE: old, EVENT_HEAD: head });
  assert.strictEqual(result.status, 0, result.stderr);
  assert.strictEqual(result.env, `BASE=${main}\n`);
  assert.strictEqual(git('diff', '--name-only', `${main}...HEAD`), 'mine');
  assert.strictEqual(git('diff', '--name-only', `${old}...HEAD`), 'merged-by-others\nmine');
});

test('a checkout that is not the merge of this pull request keeps the base of the event', (t) => {
  const { dir, git, old, head } = openPullRequest(t);
  const other = run(t, 'pr-base.sh', dir, { EVENT_BASE: old, EVENT_HEAD: old });
  assert.strictEqual(other.env, `BASE=${old}\n`);
  assert.match(other.stdout, /^::warning /);
  git('switch', '-q', 'change');
  const plain = run(t, 'pr-base.sh', dir, { EVENT_BASE: old, EVENT_HEAD: head });
  assert.strictEqual(plain.status, 0, plain.stderr);
  assert.strictEqual(plain.env, `BASE=${old}\n`);
});

test('without any base the script fails', (t) => {
  const { dir } = openPullRequest(t);
  const result = run(t, 'pr-base.sh', dir, { EVENT_BASE: '', EVENT_HEAD: '' });
  assert.notStrictEqual(result.status, 0);
  assert.strictEqual(result.env, '');
});

/** Runs pr-labels.sh with a `gh` that is this shell text. The event knows the label `from-event` only. */
function labels(t, gh) {
  const bin = folder(t);
  fs.writeFileSync(path.join(bin, 'gh'), `#!/usr/bin/env bash\n${gh}\n`, { mode: 0o755 });
  return run(t, 'pr-labels.sh', bin, {
    PATH: `${bin}${path.delimiter}${process.env.PATH}`,
    GITHUB_REPOSITORY: 'o/r',
    PR_NUMBER: '7',
    EVENT_LABELS: '[\n  "from-event"\n]',
  });
}

test('the labels are those the pull request has now', (t) => {
  const result = labels(t, `echo "$*" >&2; echo '[{"name":"cross-cutting"},{"name":"a \\"b\\" $c"}]'`);
  assert.strictEqual(result.status, 0, result.stderr);
  assert.match(result.stderr, /repos\/o\/r\/issues\/7\/labels/);
  const line = '["cross-cutting","a \\"b\\" $c"]';
  assert.strictEqual(result.env, `PR_LABELS=${line}\n`);
  assert.strictEqual(result.output, `labels=${line}\n`);
});

test('a pull request without labels has an empty list', (t) => {
  assert.strictEqual(labels(t, "echo '[]'").env, 'PR_LABELS=[]\n');
});

test('when GitHub does not answer, or not with a list, the labels of the event count', (t) => {
  for (const gh of ['exit 1', 'echo "not json"', `echo '{"message":"no"}'; exit 0`, 'true']) {
    const result = labels(t, gh);
    assert.strictEqual(result.status, 0, result.stderr);
    assert.strictEqual(result.env, 'PR_LABELS=["from-event"]\n', gh);
    assert.match(result.stdout, /^::warning /);
  }
});
