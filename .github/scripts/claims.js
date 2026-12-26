// SPDX-License-Identifier: GPL-3.0-only

// The claim bot. Called by .github/workflows/claims.yml through actions/github-script.
//
// State lives in one status comment per issue, written by the bot. The comment holds a
// machine-readable line, so no second store exists. The label `claimed` marks issues with a
// live claim, so the sweep and the limits can find them with one search.
//
// Text from issues and comments is data. It is parsed with fixed patterns and never run.

'use strict';

const STATUS_MARK = '<!-- claim-status -->';
const STATE_PATTERN = /<!-- claim-state: (\{.*\}) -->/;
const CLAIMED_LABEL = 'claimed';

const HOUR = 60 * 60 * 1000;
const AGENT_EXPIRY = 24 * HOUR;
const PERSON_EXPIRY = 7 * 24 * HOUR;
const PUSH_EXTENDS = 24 * HOUR;
const DRAFT_DEADLINE = 2 * HOUR;
const CLOSE_DRAFT_AFTER = 48 * HOUR;
const AGENT_LIMIT = 1;
const PERSON_LIMIT = 3;

// The `author_association` values that may give /claim, /release and /handoff.
const ASSOCIATIONS_ALLOWED = ['OWNER', 'MEMBER', 'COLLABORATOR'];
const BRANCH_PATTERN =
  /^(feat|fix|docs|refactor|test|chore|build|ci|perf|port)\/(\d+)-[a-z0-9][a-z0-9-]*$/;
const AGENT_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._-]{0,39}$/;

/** Parses the first line of a comment as a command. Returns null when it is not one. */
function parseCommand(body) {
  const line = (body || '').split('\n')[0].trim();
  const match = /^\/(claim|release|handoff)(?:\s+(.*))?$/.exec(line);
  if (!match) return null;
  const args = {};
  for (const token of (match[2] || '').split(/\s+/).filter(Boolean)) {
    const eq = token.indexOf('=');
    if (eq > 0) args[token.slice(0, eq)] = token.slice(eq + 1);
  }
  return { name: match[1], args, note: (body || '').split('\n').slice(1).join('\n').trim() };
}

/** Reads the value under a `### <heading>` of an issue form body. */
function formSection(body, heading) {
  const lines = (body || '').split('\n');
  const start = lines.findIndex((l) => l.trim().toLowerCase() === `### ${heading}`.toLowerCase());
  if (start < 0) return null;
  const out = [];
  for (const line of lines.slice(start + 1)) {
    if (line.startsWith('### ')) break;
    out.push(line);
  }
  return out.join('\n').trim();
}

/**
 * The globs of a Task's `### Paths` section: one per line, list marks and code fences dropped. A
 * list mark has a space after it, so the `*` that starts a glob stays.
 */
function taskPaths(body) {
  return (formSection(body, 'Paths') || '')
    .split('\n')
    .filter((line) => !line.trim().startsWith('```'))
    .map((line) => line.trim().replace(/^[-*]\s+/, '').replace(/`/g, '').trim())
    .filter(Boolean);
}

const GLOB_CHARS = /[*?[{]/;

/**
 * Splits a path glob into its fixed part and whether it can match more than one path. A glob
 * ending in `/` is a folder and stands for everything below it.
 */
function globShape(glob) {
  const text = glob.trim().replace(/^\.\//, '');
  const at = text.search(GLOB_CHARS);
  if (at >= 0) return { fixed: text.slice(0, at), open: true };
  return { fixed: text, open: text.endsWith('/') };
}

/**
 * Whether two path globs could match a common path. This compares the fixed parts: it can
 * report an overlap that no real path has, and never misses one.
 */
function globsOverlap(a, b) {
  const left = globShape(a);
  const right = globShape(b);
  if (left.open && right.open) {
    return left.fixed.startsWith(right.fixed) || right.fixed.startsWith(left.fixed);
  }
  if (left.open) return right.fixed.startsWith(left.fixed);
  if (right.open) return left.fixed.startsWith(right.fixed);
  return left.fixed === right.fixed;
}

// Where the manifests of a workspace are, as segments below its folder; `*` stands for the name of a crate. Every
// other `Cargo.toml` belongs to a workspace of its own, such as the fuzz targets. `is_member_manifest` in `xtask` is
// the same list.
const MANIFESTS = [
  ['Cargo.toml'], ['xtask', 'Cargo.toml'], ['workspace-hack', 'Cargo.toml'], ['crates', '*', 'Cargo.toml'],
];

/**
 * Whether one segment of a glob can match one segment of a manifest's path. A pattern with `[` or `{` matches nothing
 * here, so the lock file still counts: that can refuse a claim, and never lets two Tasks change one lock file.
 */
function segmentMatches(pattern, name) {
  if (/[[{]/.test(pattern)) return false;
  if (name === '*') return true;
  const source = pattern.replace(/[.+^$()|\\\]}]/g, '\\$&').replace(/\*/g, '.*').replace(/\?/g, '.');
  return new RegExp(`^${source}$`).test(name);
}

/** Whether the segments of a glob can match those of a manifest's path. `**` stands for any number of them. */
function segmentsMatch(glob, path) {
  if (glob[0] === '**') return segmentsMatch(glob.slice(1), path) || (path.length > 0 && segmentsMatch(glob, path.slice(1)));
  if (glob.length === 0 || path.length === 0) return glob.length === path.length;
  return segmentMatches(glob[0], path[0]) && segmentsMatch(glob.slice(1), path.slice(1));
}

/** Whether a glob can match a manifest of the workspace in `folder`, given as segments. */
function canHoldManifest(glob, folder) {
  const text = glob.trim().replace(/^\.\//, '');
  // A folder stands for everything below it, and a star at the end too.
  const below = text.endsWith('/') ? ['*', '**'] : text.endsWith('*') ? ['**'] : [];
  // Several `**` in a row say no more than one, and would take very long to try.
  const segments = text.replace(/\/$/, '').split('/').concat(below)
    .filter((segment, i, all) => segment !== '**' || all[i - 1] !== '**');
  return MANIFESTS.some((manifest) => segmentsMatch(segments, [...folder, ...manifest]));
}

/** Written by `cargo xtask features` from the pages beside it; `features --check` refuses a stale one. */
const PAGE_INDEX = 'docs/features/INDEX.md';

/** The lock file of a workspace. Every one but the first is built from crates of the root workspace. */
const LOCK_FILE = /^(?:(engine|python|apps\/raul-desktop|fuzz\/[^/]+|crates\/[^/]+\/fuzz)\/)?Cargo\.lock$/;

/**
 * The Paths of a Task that can keep it apart from another one. The lock file of a workspace follows from its
 * manifests and from those of the root workspace, so it does not count for a Task that can change one of them. It counts
 * for a Task that names it alone, such as an update of the lock file. The index of the feature pages follows from the
 * pages in the same way. `without_explained_locks` in `xtask` follows the same rule.
 */
function pathsToCompare(paths) {
  const isIndex = (path) => !globShape(path).open && globShape(path).fixed === PAGE_INDEX;
  // A folder or a glob can hold a page; a path that names one file does when that file is a page.
  const canHoldPage = (path) => (globShape(path).open || path.trim().endsWith('.md')) && globsOverlap(path, 'docs/features/');
  return paths.filter((path) => {
    const { fixed, open } = globShape(path);
    if (isIndex(path)) return !paths.some((other) => !isIndex(other) && canHoldPage(other));
    const lock = open ? null : LOCK_FILE.exec(fixed);
    if (!lock) return true;
    const folders = lock[1] ? [[], lock[1].split('/')] : [[]];
    return !paths.some((other) => folders.some((folder) => canHoldManifest(other, folder)));
  });
}

/** The first pair of globs, one from each list, that overlap; null when none does. */
function firstOverlap(mine, theirs) {
  for (const a of mine) {
    for (const b of theirs) {
      if (globsOverlap(a, b)) return { mine: a, theirs: b };
    }
  }
  return null;
}

/**
 * Makes a hand-off note safe to store and show: no comment markers, which could end the state
 * line early, and no mentions, so the bot never notifies anyone. Nothing reads a note as a
 * command.
 */
function cleanNote(note) {
  return note
    .slice(0, 4000)
    .replace(/<!--|-->/g, '')
    .replace(/@/g, '@\u200b');
}

function readState(commentBody) {
  const match = STATE_PATTERN.exec(commentBody || '');
  if (!match) return null;
  try {
    return JSON.parse(match[1]);
  } catch {
    return null;
  }
}

function isLive(state) {
  return Boolean(state && state.claimant && !state.released_at);
}

function renderStatus(state, message) {
  // The state line comes first, so text further down (a hand-off note) can never be read as
  // state.
  const lines = [STATUS_MARK, `<!-- claim-state: ${JSON.stringify(state || {})} -->`, '### Claim'];
  if (isLive(state)) {
    const who = state.agent ? `agent \`${state.agent}\` (run by ${state.claimant})` : state.claimant;
    lines.push(
      `Claimed by ${who}.`,
      `Branch: \`${state.branch}\``,
      `Expires: ${state.expires_at}`,
    );
  } else {
    lines.push('Not claimed.');
    if (state && state.released_at) lines.push(`Last released: ${state.released_at}`);
  }
  if (state && state.note) lines.push('', 'Hand-off note:', '', state.note);
  if (message) lines.push('', `Last request: ${message}`);
  return lines.join('\n');
}

module.exports = async ({ github, context, core }) => {
  const { owner, repo } = context.repo;
  const now = Date.now();

  async function statusComment(issueNumber) {
    const comments = await github.paginate(github.rest.issues.listComments, {
      owner, repo, issue_number: issueNumber, per_page: 100,
    });
    return comments.find((c) => c.user.type === 'Bot' && c.body.includes(STATUS_MARK)) || null;
  }

  // One comment per issue: edit it, never add a second one.
  async function writeStatus(issueNumber, existing, state, message) {
    const body = renderStatus(state, message);
    if (existing) {
      await github.rest.issues.updateComment({ owner, repo, comment_id: existing.id, body });
    } else {
      await github.rest.issues.createComment({ owner, repo, issue_number: issueNumber, body });
    }
  }

  async function setLabel(issueNumber, on) {
    try {
      if (on) {
        await github.rest.issues.addLabels({
          owner, repo, issue_number: issueNumber, labels: [CLAIMED_LABEL],
        });
      } else {
        await github.rest.issues.removeLabel({
          owner, repo, issue_number: issueNumber, name: CLAIMED_LABEL,
        });
      }
    } catch (error) {
      if (error.status !== 404) throw error;
    }
  }

  async function claimedIssues() {
    return github.paginate(github.rest.issues.listForRepo, {
      owner, repo, state: 'open', labels: CLAIMED_LABEL, per_page: 100,
    });
  }

  async function openBlockers(issueNumber) {
    // The dependencies endpoint is new; when it is missing the check is skipped, not failed.
    try {
      const blockers = await github.paginate(
        'GET /repos/{owner}/{repo}/issues/{issue_number}/dependencies/blocked_by',
        { owner, repo, issue_number: issueNumber, per_page: 100 },
      );
      return blockers.filter((b) => b.state === 'open').map((b) => `#${b.number}`);
    } catch (error) {
      core.warning(`blocked-by lookup failed (${error.status}); skipped`);
      return [];
    }
  }

  async function pullsOnBranch(branch) {
    const pulls = await github.paginate(github.rest.pulls.list, {
      owner, repo, state: 'open', per_page: 100,
    });
    return pulls.filter((p) => p.head.ref === branch);
  }

  async function canWrite(login) {
    try {
      const { data } = await github.rest.repos.getCollaboratorPermissionLevel({
        owner, repo, username: login,
      });
      return ['admin', 'maintain', 'write'].includes(data.permission);
    } catch {
      return false;
    }
  }

  async function react(commentId, content) {
    try {
      await github.rest.reactions.createForIssueComment({
        owner, repo, comment_id: commentId, content,
      });
    } catch (error) {
      core.warning(`reaction failed: ${error.status}`);
    }
  }

  async function handleCommand() {
    const issue = context.payload.issue;
    const comment = context.payload.comment;
    if (issue.pull_request || comment.user.type === 'Bot') return;
    // Before anything acts: only people with a role in the repository may give a command.
    if (!ASSOCIATIONS_ALLOWED.includes(comment.author_association)) return;
    const command = parseCommand(comment.body);
    if (!command) return;

    const login = comment.user.login;
    const existing = await statusComment(issue.number);
    const state = readState(existing && existing.body);

    const refuse = async (reason) => {
      await writeStatus(issue.number, existing, state, `refused: ${reason}`);
      await react(comment.id, '-1');
    };

    if (command.name === 'claim') {
      const { branch, agent } = command.args;
      const branchMatch = BRANCH_PATTERN.exec(branch || '');
      if (!branchMatch) return refuse('the branch must be `<type>/<issue>-<slug>`.');
      if (Number(branchMatch[2]) !== issue.number) {
        return refuse('the issue number in the branch is not this issue.');
      }
      if (agent !== undefined && !AGENT_PATTERN.test(agent)) {
        return refuse('the agent id may hold letters, digits, `.`, `_` and `-` only.');
      }
      if (issue.state !== 'open') return refuse('the issue is closed.');
      if (isLive(state)) return refuse('the issue already has a live claim.');

      const lane = formSection(issue.body, 'Lane');
      if (lane === 'needs-owner') return refuse('the Lane is `needs-owner`.');
      if (agent && lane !== 'agent') return refuse('agents may take only Tasks with Lane `agent`.');

      const blockers = await openBlockers(issue.number);
      if (blockers.length > 0) return refuse(`blocked by ${blockers.join(', ')}.`);

      // Every other live claim counts for the limit and for the overlap of Paths.
      const mine = pathsToCompare(taskPaths(issue.body));
      let held = 0;
      let overlap = null;
      for (const other of await claimedIssues()) {
        if (other.number === issue.number || other.pull_request) continue;
        const otherState = readState((await statusComment(other.number) || {}).body);
        if (!isLive(otherState)) continue;
        if (otherState.claimant === login && (otherState.agent || null) === (agent || null)) {
          held += 1;
        }
        const clash = overlap ? null : firstOverlap(mine, pathsToCompare(taskPaths(other.body)));
        if (clash) overlap = { ...clash, number: other.number };
      }
      const limit = agent ? AGENT_LIMIT : PERSON_LIMIT;
      if (held >= limit) return refuse(`the claimant already holds ${held} open claim(s).`);
      if (overlap) {
        return refuse(
          `its Paths overlap those of #${overlap.number} (\`${overlap.mine}\` and ` +
            `\`${overlap.theirs}\`), which has a live claim.`,
        );
      }

      const next = {
        claimant: login,
        agent: agent || null,
        branch,
        claimed_at: new Date(now).toISOString(),
        expires_at: new Date(now + (agent ? AGENT_EXPIRY : PERSON_EXPIRY)).toISOString(),
        released_at: null,
        note: null,
      };
      await setLabel(issue.number, true);
      await writeStatus(issue.number, existing, next, 'claim accepted. Work may start.');
      await react(comment.id, '+1');
      return;
    }

    // release and handoff
    if (!isLive(state)) return refuse('there is no live claim to release.');
    if (state.claimant !== login && !(await canWrite(login))) {
      return refuse('only the claimant or a maintainer may release this claim.');
    }
    if (command.name === 'handoff' && !command.note) {
      return refuse('a hand-off needs a state note on the lines after the command.');
    }
    const next = {
      ...state,
      released_at: new Date(now).toISOString(),
      note: command.note ? cleanNote(command.note) : null,
    };
    await setLabel(issue.number, false);
    await writeStatus(issue.number, existing, next, `claim released by ${login}.`);
    await react(comment.id, '+1');
  }

  async function sweep() {
    // Live claims: extend on pushes, release when expired.
    for (const issue of await claimedIssues()) {
      const existing = await statusComment(issue.number);
      const state = readState(existing && existing.body);
      if (!isLive(state)) {
        await setLabel(issue.number, false);
        continue;
      }
      const pulls = await pullsOnBranch(state.branch);
      let expires = Date.parse(state.expires_at);
      for (const pull of pulls) {
        const { data } = await github.rest.repos.getCommit({
          owner: pull.head.repo.owner.login, repo: pull.head.repo.name, ref: pull.head.sha,
        });
        expires = Math.max(expires, Date.parse(data.commit.committer.date) + PUSH_EXTENDS);
      }
      const age = now - Date.parse(state.claimed_at);
      let reason = null;
      if (state.agent && pulls.length === 0 && age > DRAFT_DEADLINE) {
        reason = 'no draft pull request within 2 hours';
      } else if (now > expires) {
        reason = 'the claim expired';
      }
      if (reason) {
        const next = { ...state, released_at: new Date(now).toISOString() };
        await setLabel(issue.number, false);
        await writeStatus(issue.number, existing, next, `claim released: ${reason}.`);
      } else if (expires !== Date.parse(state.expires_at)) {
        const next = { ...state, expires_at: new Date(expires).toISOString() };
        await writeStatus(issue.number, existing, next, 'expiry extended by a push.');
      }
    }

    // Draft pull requests left behind by an expired claim are closed after a further 48 hours.
    const drafts = (await github.paginate(github.rest.pulls.list, {
      owner, repo, state: 'open', per_page: 100,
    })).filter((p) => p.draft);
    for (const pull of drafts) {
      const match = BRANCH_PATTERN.exec(pull.head.ref);
      if (!match) continue;
      const issueNumber = Number(match[2]);
      let existing;
      try {
        existing = await statusComment(issueNumber);
      } catch (error) {
        if (error.status === 404 || error.status === 410) continue;
        throw error;
      }
      const state = readState(existing && existing.body);
      if (!state || !state.released_at || state.branch !== pull.head.ref) continue;
      if (state.note) continue; // handed off on purpose: the next claimant may continue it
      if (now - Date.parse(state.released_at) < CLOSE_DRAFT_AFTER) continue;
      await github.rest.pulls.update({ owner, repo, pull_number: pull.number, state: 'closed' });
      await github.rest.issues.createComment({
        owner, repo, issue_number: pull.number,
        body: `Closed: the claim on #${issueNumber} expired more than 48 hours ago. ` +
          'Claim the issue again and reopen this pull request to continue.',
      });
    }
  }

  if (context.eventName === 'issue_comment') {
    await handleCommand();
  } else {
    await sweep();
  }
};

// Exported for tests.
module.exports.parseCommand = parseCommand;
module.exports.ASSOCIATIONS_ALLOWED = ASSOCIATIONS_ALLOWED;
module.exports.formSection = formSection;
module.exports.readState = readState;
module.exports.renderStatus = renderStatus;
module.exports.cleanNote = cleanNote;
module.exports.taskPaths = taskPaths;
module.exports.pathsToCompare = pathsToCompare;
module.exports.globsOverlap = globsOverlap;
module.exports.firstOverlap = firstOverlap;
module.exports.BRANCH_PATTERN = BRANCH_PATTERN;
