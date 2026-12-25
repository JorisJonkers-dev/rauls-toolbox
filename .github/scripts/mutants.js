// SPDX-License-Identifier: GPL-3.0-only

// Writes the mutants that no test noticed to one tracking issue. Called by .github/workflows/nightly.yml through
// actions/github-script, in a job that runs no code of this repository but this file.
//
// The issue holds one section per night, the newest first. A night tries only what changed that day, so the sections of
// the nights before stay, as far as the size of an issue allows. The issue is found by a mark that only counts in an
// issue which the workflow itself opened: anyone can write the mark into an issue of their own.

'use strict';

const fs = require('node:fs');
const path = require('node:path');

const MARK = '<!-- surviving-mutants -->';
const NIGHT = '<!-- night -->';
const TITLE = 'Surviving mutants of the nightly runs';
const BOT = 'github-actions[bot]';
// GitHub takes 65,536 characters. The rest is room for what it counts differently.
const LONGEST_BODY = 60000;
const LISTED = 100;
const NIGHTS = 7;

const INTRO = `${MARK}
A mutant is a small fault that cargo-mutants puts into the code on purpose. Each one below went unnoticed by every test, so a test is missing, or the code makes no difference. \`docs/testing.md\` ("Mutation testing") says what to do with one.

The nightly run writes this issue and writes over it: put notes in a comment. It tries the Rust code that changed in the last day.
`;

function lines(file) {
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter((line) => line !== '') : [];
}

/** What cargo-mutants left in one folder, or null when it never got to a list of mutants. */
function readResult(folder) {
  const all = path.join(folder, 'mutants.json');
  if (!fs.existsSync(all)) return null;
  const missed = lines(path.join(folder, 'missed.txt'));
  const slow = lines(path.join(folder, 'timeout.txt'));
  const others = ['caught.txt', 'unviable.txt'].flatMap((name) => lines(path.join(folder, name)));
  return {
    all: JSON.parse(fs.readFileSync(all, 'utf8')).length,
    tried: missed.length + slow.length + others.length,
    missed,
    slow,
  };
}

/** One mutant as a list item, with a link to its line in the commit that was tested. `line` is `file:line:column: what`. */
function item(line, { prefix, url, sha }) {
  const [, file, at, what] = /^(.+?):(\d+):\d+: (.*)$/.exec(line) || [];
  // A backtick would end the code span, and with it what keeps the text from being read as Markdown.
  const code = (text) => `\`${text.replaceAll('`', "'")}\``;
  if (!file) return `- ${code(line)}`;
  return `- [${code(`${prefix}${file}:${at}`)}](${url}/blob/${sha}/${encodeURI(prefix + file)}#L${at}) ${code(what)}`;
}

function list(heading, mutants, place) {
  if (mutants.length === 0) return '';
  const more = mutants.length - LISTED;
  return `\n${heading}\n\n${mutants.slice(0, LISTED).map((line) => item(line, place)).join('\n')}\n${
    more > 0 ? `- and ${more} more, in the log of the run\n` : ''}`;
}

/** The section of one night. `results` holds, for each workspace, its name, the prefix of its paths and what was found. */
function section({ day, sha, url, runUrl, results }) {
  let text = `${NIGHT}\n## ${day}\n\nCommit ${sha}, [the run](${runUrl}).\n`;
  for (const { name, prefix, result } of results) {
    text += `\n### The ${name} workspace\n\n`;
    if (!result) {
      text += 'No mutant was tried: no code changed that a test can notice, or the run failed before its first mutant.\n';
      continue;
    }
    const { all, tried, missed, slow } = result;
    text += `${missed.length} of ${tried} mutants went unnoticed.`;
    if (tried < all) text += ` The time was up before the other ${all - tried} were tried.`;
    text += '\n';
    const place = { prefix, url, sha };
    text += list('No test failed:', missed, place);
    text += list('The tests did not end, which is mostly a loop without an end and counts as noticed:', slow, place);
  }
  return text;
}

/** The body with the new section in front of those it had, and without the oldest that no longer fit. */
function withNight(body, night) {
  const day = (text) => /^## (.*)$/m.exec(text)?.[1];
  const before = (body || '').split(NIGHT).slice(1).map((text) => NIGHT + text.trimEnd() + '\n')
    // The run was started again on the same day: the later one counts.
    .filter((text) => day(text) !== day(night));
  let result = `${INTRO}\n${night}`;
  for (const old of before.slice(0, NIGHTS - 1)) {
    if (result.length + old.length + 1 > LONGEST_BODY) break;
    result += `\n${old}`;
  }
  return result.length > LONGEST_BODY
    ? `${result.slice(0, result.lastIndexOf('\n', LONGEST_BODY))}\n\nThe list is cut here.\n` : result;
}

module.exports = async ({ github, context, core, folder }) => {
  const { owner, repo } = context.repo;
  const results = [
    { name: 'root', prefix: '', result: readResult(path.join(folder, 'root')) },
    { name: 'engine', prefix: 'engine/', result: readResult(path.join(folder, 'engine')) },
  ];
  if (results.every(({ result }) => !result || result.tried === 0)) {
    core.info('No mutant was tried, so the issue stays as it is.');
    return;
  }
  const url = `${context.serverUrl}/${owner}/${repo}`;
  const night = section({
    day: new Date().toISOString().slice(0, 10),
    sha: context.sha,
    url,
    runUrl: `${url}/actions/runs/${context.runId}`,
    results,
  });
  const open = await github.paginate(github.rest.issues.listForRepo, {
    owner, repo, state: 'open', creator: BOT, per_page: 100,
  });
  const issue = open.find((one) => !one.pull_request && one.user?.login === BOT && one.body?.includes(MARK));
  const body = withNight(issue?.body, night);
  if (issue) {
    await github.rest.issues.update({ owner, repo, issue_number: issue.number, body });
    core.info(`Issue #${issue.number} is up to date.`);
  } else if (results.some(({ result }) => result?.missed.length > 0)) {
    const { data } = await github.rest.issues.create({ owner, repo, title: TITLE, body });
    core.info(`Opened issue #${data.number}.`);
  } else {
    core.info('Every mutant was noticed, and no issue is open.');
  }
};
Object.assign(module.exports, { LONGEST_BODY, MARK, item, readResult, section, withNight });
