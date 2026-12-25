// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { it } from 'node:test'
import { collect, EXAMPLE, inPage, POLICY, site } from './site'
import { problems } from './site-rules'

/* a folder with these files, for as long as the check runs */
function within<T>(files: Record<string, string>, check: (folder: string) => T): T {
  const folder = mkdtempSync(join(tmpdir(), 'raul-site-'))
  try {
    for (const [name, text] of Object.entries(files)) {
      mkdirSync(dirname(join(folder, name)), { recursive: true })
      writeFileSync(join(folder, name), text)
    }
    return check(folder)
  } finally {
    rmSync(folder, { recursive: true })
  }
}

const HEAD = `<meta http-equiv="Content-Security-Policy" content="${POLICY}">`
function page(body: string, more: Record<string, string> = {}): string[] {
  return within({ 'index.html': HEAD + body, ...more }, problems)
}

it('files that are missing or empty are data that nobody wrote yet', () => {
  const none = {
    madeUp: false,
    progress: null,
    roadmap: null,
    releases: [],
    guide: [],
    files: [],
  }
  assert.deepEqual(within({}, (folder) => collect(folder, folder, false)), none)
  const empty = { 'roadmap.json': '', 'releases.json': '[]\n', 'progress/progress.json': '\n' }
  assert.deepEqual(within(empty, (folder) => collect(folder, folder, false)), none)
})

it('the pages and pictures of tally are listed, its data is not', () => {
  const files = { 'progress/index.html': '', 'progress/raul/trend-dark.svg': '', 'progress/history.json': '{}' }
  assert.deepEqual(within(files, (folder) => collect(folder, folder, false).files), ['progress/index.html', 'progress/raul/trend-dark.svg'])
})

it('data in another form stops the build', () => {
  const wrong = [
    { 'roadmap.json': '{' },
    { 'roadmap.json': '{"schema": "site-roadmap.v2"}' },
    { 'progress/progress.json': '{}' },
    { 'releases.json': '{}' },
  ]
  for (const files of wrong) assert.throws(() => within(files, (folder) => collect(folder, folder, false)), JSON.stringify(files))
  assert.throws(() => collect(join(EXAMPLE, 'gone'), EXAMPLE, false), /there is no folder/)
})

it('the real site is never built with made-up data', () => {
  delete process.env.SITE_DATA
  assert.throws(() => site('site'), /SITE_DATA/)
  assert.deepEqual(site('demo'), [])
})

it('no title ends the element that holds the data', () => {
  const text = inPage({ title: '</script><script>alert(1)</script>' })
  assert.doesNotMatch(text, /</)
  assert.deepEqual(JSON.parse(text), { title: '</script><script>alert(1)</script>' })
})

it('a site that asks only itself passes, whatever its data says', () => {
  const data = `<script type="application/json" id="site-data">${inPage({ title: 'fetch("https://example.org") <img src=//example.org/x>' })}</script>`
  const own = '<link rel="stylesheet" href="./a.css"><script type="module" src="./a.js"></script><img src="data:image/gif;base64,x">'
  const files = { 'a.css': 'a { background: url("data:x") }', 'a.js': 'import("./b.js")', 'progress/index.html': '<a href="../">up</a>' }
  assert.deepEqual(page(`${data}${own}<a href="https://example.org">out</a><a href="./progress/#x">in</a>`, files), [])
})

it('whatever would ask another host is found', () => {
  const wrong = [
    '<script src="https://example.org/a.js"></script>',
    '<img src=//example.org/a.png>',
    '<img alt="a" srcset="https://example.org/a.png 2x">',
    '<link rel="preconnect" href="https://example.org">',
    '<iframe src=\'http://example.org\'></iframe>',
    '<form action="https://example.org"></form>',
    '<base href="https://example.org">',
    '<meta http-equiv="refresh" content="0; url=https://example.org">',
    '<style>@import "a.css";</style>',
    '<style>a { background: url(https://example.org/a.png) }</style>',
    '<script>fetch("/x")</script>',
    '<script>navigator.sendBeacon("/x")</script>',
    '<script>import("https://example.org/a.js")</script>',
    '<a href="javascript:alert(1)">x</a>',
  ]
  for (const body of wrong) assert.notDeepEqual(page(body), [], body)
  assert.equal(page('', { 'assets/a.js': 'new WebSocket("wss://example.org")' }).length, 1)
  assert.equal(page('', { 'a.css': '@font-face { src: url(//example.org/f.woff2) }' }).length, 1)
  assert.equal(page('', { 'a.svg': '<svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.org/a.png"/></svg>' }).length, 1)
})

it('a page that names a file that is not there is found', () => {
  assert.deepEqual(page('<img src="gone.svg">'), ['index.html: it names gone.svg, which is not there'])
  assert.deepEqual(page('<a href="./progress/">x</a>'), ['index.html: it names ./progress/, which is not there'])
})

it('a site without its page, or without the rule for the browser, is refused', () => {
  assert.deepEqual(within({}, problems), ['there is no index.html'])
  assert.equal(within({ 'index.html': '<p>x</p>' }, problems).length, 1)
})
