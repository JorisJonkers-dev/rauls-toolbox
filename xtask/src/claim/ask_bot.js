// SPDX-License-Identifier: GPL-3.0-only

// Asks the claim bot, as its workflow starts it, for claims on a made-up GitHub. Run by the tests of `claim overlap`.
// Standard input: [{ "issues": [...], "comments": { "<issue>": [...] }, "number": <issue to claim> }, ...], in the form
// of GitHub's own answers. Standard output: for each the reaction of the bot and the last line of its status comment.

'use strict';

const claims = require('../../../.github/scripts/claims.js');

async function ask({ issues, comments, number }) {
  const answer = {};
  const write = ({ body }) => { answer.line = body.split('\n').pop(); };
  const rest = {
    issues: {
      listForRepo: ({ state, labels }) =>
        issues.filter((issue) => issue.state === state && issue.labels.some((label) => label.name === labels)),
      listComments: ({ issue_number: issue }) => comments[issue] || [],
      createComment: write,
      updateComment: write,
      addLabels: () => {},
    },
    reactions: { createForIssueComment: ({ content }) => { answer.reaction = content; } },
  };
  const paginate = async (endpoint, args) => (typeof endpoint === 'string' ? [] : endpoint(args));
  const context = {
    repo: { owner: 'o', repo: 'r' },
    eventName: 'issue_comment',
    payload: {
      issue: issues.find((issue) => issue.number === number),
      comment: {
        id: 1,
        body: `/claim branch=feat/${number}-asked`,
        user: { login: 'asker', type: 'User' },
        author_association: 'OWNER',
      },
    },
  };
  await claims({ github: { rest, paginate }, context, core: { warning() {} } });
  return answer;
}

(async () => {
  let text = '';
  for await (const part of process.stdin.setEncoding('utf8')) text += part;
  const answers = [];
  for (const one of JSON.parse(text)) answers.push(await ask(one));
  process.stdout.write(JSON.stringify(answers));
})();
