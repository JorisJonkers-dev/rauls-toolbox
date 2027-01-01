// SPDX-License-Identifier: GPL-3.0-only
//
// A run of pr.yml that was started by hand has no `pull_request` event. This reads the pull request as the API gives it
// on stdin and writes to GITHUB_ENV what the steps otherwise take from the event. The pull request has to be the one
// whose head this run checks: else a run on one commit could pass with the title and text of another pull request.

const fs = require('node:fs');
const { randomUUID } = require('node:crypto');

// The variables of a pull request, or an error when this run does not check its head.
function variables(pull, { sha, repository }) {
  if (pull.state !== 'open') throw new Error(`pull request #${pull.number} is not open`);
  if (pull.head.repo?.full_name !== repository) throw new Error(`pull request #${pull.number} is from another repository`);
  if (pull.head.sha !== sha) throw new Error(`this run checks ${sha}, not the head of pull request #${pull.number}`);
  return {
    EVENT_BASE: pull.base.sha,
    EVENT_HEAD: pull.head.sha,
    PR_TITLE: pull.title,
    PR_BODY: pull.body ?? '',
    PR_AUTHOR: pull.user.login,
    PR_HEAD_REF: pull.head.ref,
    PR_BASE_REF: pull.base.ref,
    PR_HEAD_REPO: pull.head.repo.full_name,
  };
}

// The text is untrusted and may hold several lines: a delimiter that nobody can guess ends each value.
function envFile(values) {
  return Object.entries(values)
    .map(([name, value]) => {
      const end = `end-${randomUUID()}`;
      return `${name}<<${end}\n${value}\n${end}\n`;
    })
    .join('');
}

module.exports = { variables, envFile };

if (require.main === module) {
  const pull = JSON.parse(fs.readFileSync(0, 'utf8'));
  const values = variables(pull, { sha: process.env.GITHUB_SHA, repository: process.env.GITHUB_REPOSITORY });
  fs.appendFileSync(process.env.GITHUB_ENV, envFile(values));
}
