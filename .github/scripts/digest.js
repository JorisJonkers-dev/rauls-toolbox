// SPDX-License-Identifier: GPL-3.0-only

// The daily digest. Called by .github/workflows/digest.yml through actions/github-script.
//
// It adds one comment per day to one Discussion. The Discussion's number comes from the
// repository variable DIGEST_DISCUSSION_NUMBER. People are named without `@`, so nobody is
// notified.

'use strict';

const DAY = 24 * 60 * 60 * 1000;

function bullet(items, empty) {
  return items.length > 0 ? items.map((i) => `- ${i}`).join('\n') : `- ${empty}`;
}

module.exports = async ({ github, context, core }) => {
  const { owner, repo } = context.repo;
  const number = Number(process.env.DIGEST_DISCUSSION_NUMBER);
  if (!Number.isInteger(number) || number <= 0) {
    core.setFailed('Set the repository variable DIGEST_DISCUSSION_NUMBER.');
    return;
  }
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
    byArea.get(area).push(`#${pull.number} ${pull.title}`);
  }
  const merged = [...byArea.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([area, pulls]) => `**${area}**\n${bullet(pulls, '')}`)
    .join('\n\n') || '- Nothing merged.';

  const issues = async (labels) => github.paginate(github.rest.issues.listForRepo, {
    owner, repo, state: 'open', labels, per_page: 100,
  });
  const line = (i) => `#${i.number} ${i.title}`;
  const claimed = (await issues('claimed')).filter((i) => !i.pull_request).map(line);
  const needsOwner = (await issues('needs-owner')).filter((i) => !i.pull_request).map(line);

  // The state of main: the newest finished run of each workflow on the default branch.
  const { data: repoData } = await github.rest.repos.get({ owner, repo });
  const { data: runs } = await github.rest.actions.listWorkflowRunsForRepo({
    owner, repo, branch: repoData.default_branch, status: 'completed', per_page: 50,
  });
  const newest = new Map();
  for (const run of runs.workflow_runs) {
    if (!newest.has(run.name)) newest.set(run.name, run);
  }
  const red = [...newest.values()]
    .filter((run) => run.conclusion === 'failure')
    .map((run) => `${run.name}: ${run.html_url}`);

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

  const { repository } = await github.graphql(
    `query($owner: String!, $repo: String!, $number: Int!) {
       repository(owner: $owner, name: $repo) { discussion(number: $number) { id } }
     }`,
    { owner, repo, number },
  );
  await github.graphql(
    `mutation($id: ID!, $body: String!) {
       addDiscussionComment(input: { discussionId: $id, body: $body }) { comment { id } }
     }`,
    { id: repository.discussion.id, body },
  );
};
