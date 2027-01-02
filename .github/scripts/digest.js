// SPDX-License-Identifier: GPL-3.0-only

// The daily digest. Called by .github/workflows/digest.yml through actions/github-script.
//
// It adds one comment per day to one Discussion. The script finds the Discussion itself: the
// one titled "Daily digest" in the category "Announcements", and opens it when there is none.
// Only a Discussion whose author is the workflow's own account or a member with write access
// may be taken, so that a stranger cannot hold the title first. People are named without `@`
// in the comment, so nobody is notified.

'use strict';

const DAY = 24 * 60 * 60 * 1000;
const TITLE = 'Daily digest';
const CATEGORY = 'Announcements';
// The account of the workflow's own token, which opens the Discussion when there is none. This is
// how the GraphQL API names it, with the type `Bot`; the REST API says `github-actions[bot]`.
const BOT = 'github-actions';
// The author associations that may hold the digest Discussion: the same set claims.js trusts
// for /claim. The category "Announcements" already lets only maintainers open a Discussion
// there; this check is the second layer, for a Discussion moved into the category or a
// category whose format was changed. `authorAssociation` rides on the same GraphQL node, so
// the check costs no extra call.
const TRUSTED = ['OWNER', 'MEMBER', 'COLLABORATOR'];

// The body of the Discussion when the script opens it: what the comments hold, and which
// workflow writes them.
const INTRO = 'The daily digest of this repository. The workflow `digest` '
  + '(.github/workflows/digest.yml) writes one comment per day here: merged pull requests by '
  + 'area, live claims, what waits for the owner, and the state of `main`. '
  + 'See `docs/tickets.md` ("Where to talk").';

const CATEGORIES = `query($owner: String!, $repo: String!) {
  repository(owner: $owner, name: $repo) {
    id
    discussionCategories(first: 100) { nodes { id name } }
  }
}`;

const DISCUSSIONS = `query($owner: String!, $repo: String!, $categoryId: ID!, $after: String) {
  repository(owner: $owner, name: $repo) {
    discussions(first: 100, after: $after, categoryId: $categoryId,
                orderBy: { field: CREATED_AT, direction: DESC }) {
      nodes { id number title author { __typename login } authorAssociation }
      pageInfo { hasNextPage endCursor }
    }
  }
}`;

const CREATE = `mutation($repositoryId: ID!, $categoryId: ID!, $title: String!, $body: String!) {
  createDiscussion(input: { repositoryId: $repositoryId, categoryId: $categoryId,
                            title: $title, body: $body }) {
    discussion { id number }
  }
}`;

const COMMENT = `mutation($id: ID!, $body: String!) {
  addDiscussionComment(input: { discussionId: $id, body: $body }) { comment { id } }
}`;

function bullet(items, empty) {
  return items.length > 0 ? items.map((i) => `- ${i}`).join('\n') : `- ${empty}`;
}

/** Text from GitHub with every `@` broken, so the comment names nobody and notifies nobody. */
function noMention(text) {
  return String(text).replace(/@/g, '@\u200b');
}

/** Whether the digest may take this Discussion: the author is the workflow's own account or has write access. */
function mayTake(discussion) {
  const { author, authorAssociation } = discussion;
  return (author?.__typename === 'Bot' && author.login === BOT) || TRUSTED.includes(authorAssociation);
}

/** Every Discussion of the category, all pages read, newest first. */
async function allDiscussions(github, owner, repo, categoryId) {
  const found = [];
  let after = null;
  for (;;) {
    const { repository } = await github.graphql(DISCUSSIONS, { owner, repo, categoryId, after });
    const page = repository.discussions;
    found.push(...page.nodes);
    if (!page.pageInfo.hasNextPage) return found;
    after = page.pageInfo.endCursor;
  }
}

/**
 * The Discussion the digest posts to, or null when the run has failed and said why. Finds the
 * one titled "Daily digest" in the category "Announcements" and opens it when there is none.
 * It never opens a second one: two runs at once are already kept apart by the `concurrency`
 * group of the workflow, which lets only one run at a time.
 */
async function findDiscussion(github, context, core) {
  const { owner, repo } = context.repo;
  const { repository } = await github.graphql(CATEGORIES, { owner, repo });
  const category = repository.discussionCategories.nodes.find((c) => c.name === CATEGORY);
  if (!category) {
    core.setFailed(
      `The category "${CATEGORY}" is missing: create it in the repository's Discussions `
      + 'settings with the format "Announcement", and run the workflow again.',
    );
    return null;
  }
  const titled = (await allDiscussions(github, owner, repo, category.id))
    .filter((d) => d.title === TITLE);
  for (const skipped of titled.filter((d) => !mayTake(d))) {
    core.info(`Discussion #${skipped.number} is titled "${TITLE}", but its author may not hold `
      + 'the digest; it is left alone.');
  }
  const takeable = titled.filter(mayTake);
  if (takeable.length > 0) {
    // The oldest (lowest number) wins, so a later Discussion with the same title changes nothing.
    const chosen = takeable.reduce((a, b) => (a.number <= b.number ? a : b));
    if (takeable.length > 1) {
      core.info(`Several Discussions titled "${TITLE}" may be taken; the oldest, `
        + `#${chosen.number}, is used.`);
    }
    return chosen;
  }
  if (titled.length > 0) {
    core.setFailed(
      `A Discussion titled "${TITLE}" exists (#${titled.map((d) => d.number).join(', ')}), but `
      + 'its author may not hold the digest: a maintainer should rename or delete it, or open '
      + 'the Discussion themselves.',
    );
    return null;
  }
  const { createDiscussion } = await github.graphql(CREATE, {
    repositoryId: repository.id, categoryId: category.id, title: TITLE, body: INTRO,
  });
  core.info(`Opened Discussion #${createDiscussion.discussion.number}, titled "${TITLE}".`);
  return createDiscussion.discussion;
}

module.exports = async ({ github, context, core }) => {
  const { owner, repo } = context.repo;
  const discussion = await findDiscussion(github, context, core);
  if (!discussion) return;
  const since = new Date(Date.now() - DAY);
  const day = new Date().toISOString().slice(0, 10);

  // Merged pull requests, grouped by area label.
  const closed = await github.paginate(github.rest.pulls.list, {
    owner, repo, state: 'closed', sort: 'updated', direction: 'desc', per_page: 100,
  }, (response, done) => {
    if (response.data.some((p) => new Date(p.updated_at) < since)) done();
    return response.data;
  });
  const byArea = new Map();
  for (const pull of closed) {
    if (!pull.merged_at || new Date(pull.merged_at) < since) continue;
    const area = (pull.labels.find((l) => l.name.startsWith('area:')) || { name: 'no area' }).name;
    if (!byArea.has(area)) byArea.set(area, []);
    byArea.get(area).push(`#${pull.number} ${noMention(pull.title)}`);
  }
  const merged = [...byArea.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([area, pulls]) => `**${noMention(area)}**\n${bullet(pulls, '')}`)
    .join('\n\n') || '- Nothing merged.';

  const issues = async (labels) => github.paginate(github.rest.issues.listForRepo, {
    owner, repo, state: 'open', labels, per_page: 100,
  });
  const line = (i) => `#${i.number} ${noMention(i.title)}`;
  const claimed = (await issues('claimed')).filter((i) => !i.pull_request).map(line);
  const needsOwner = (await issues('needs-owner')).filter((i) => !i.pull_request).map(line);

  // The state of main: the newest finished run of each workflow on the default branch.
  const { data: repoData } = await github.rest.repos.get({ owner, repo });
  const { data: runs } = await github.rest.actions.listWorkflowRunsForRepo({
    owner, repo, branch: repoData.default_branch, status: 'completed', per_page: 50,
  });
  const newest = new Map();
  for (const run of runs.workflow_runs) {
    // A pull request from the `main` of a fork has the same branch name.
    if (run.head_repository?.full_name !== `${owner}/${repo}`) continue;
    if (!newest.has(run.name)) newest.set(run.name, run);
  }
  const red = [...newest.values()]
    .filter((run) => run.conclusion === 'failure')
    .map((run) => `${noMention(run.name)}: ${run.html_url}`);

  const body = [
    `## ${day}`,
    '### Merged, by area',
    merged,
    '### Live claims',
    bullet(claimed, 'None.'),
    '### Waiting for the owner',
    bullet(needsOwner, 'Nothing.'),
    '### Main',
    bullet(red, 'Green.'),
  ].join('\n\n');

  await github.graphql(COMMENT, { id: discussion.id, body });
};

// Exported for tests.
Object.assign(module.exports, {
  BOT, CATEGORY, TITLE, TRUSTED, INTRO, mayTake, noMention, allDiscussions, findDiscussion,
});
