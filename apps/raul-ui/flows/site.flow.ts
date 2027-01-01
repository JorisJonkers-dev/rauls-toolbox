// SPDX-License-Identifier: GPL-3.0-only
/* The flows of the site (docs/features/site.md), on its build with made-up data. */
import type { Served } from './serve.ts'
import assert from 'node:assert/strict'
import { after, afterEach, before, it } from 'node:test'
import { Browser } from './browser.ts'
import { serve } from './serve.ts'

const PAGES = [
  '',
  'progress',
  'progress/raul',
  'progress/raul/mods',
  'progress/engine',
  'sources',
  'roadmap',
  'guide',
  'guide/profiles',
  'demo',
  'demo/raul',
  'download',
]

let site: Served
let browser: Browser
before(async () => {
  site = await serve('dist/site-example')
  browser = await Browser.open()
})
after(async () => {
  await browser?.close()
  await site?.close()
})

/* no page has a fault, and none makes the browser ask another host for anything */
afterEach(() => {
  assert.deepEqual(browser.errors.splice(0), [])
  assert.deepEqual(browser.askedElsewhere(site.url), [])
})

it('every section opens from the header, under a title of its own', async () => {
  await browser.go(site.url)
  await browser.shows('Mods and a new engine', 'h1')
  const titles = new Set([await browser.run(() => document.title)])
  for (const section of [
    'Progress',
    'Roadmap',
    'Guide',
    'Live demo',
    'Download',
  ]) {
    await browser.click('.s-head nav a', section)
    await browser.shows(section, 'h1')
    await browser.shows(section, '.s-head [aria-current]')
    titles.add(await browser.run(() => document.title))
  }
  assert.equal(titles.size, 6)
  await browser.click('.s-brand')
  await browser.shows('Mods and a new engine', 'h1')
})

it('the sources are reached from the progress, and their features open with the keyboard', async () => {
  await browser.go(`${site.url}#/progress`)
  await browser.click('main a', 'Where the code comes from')
  await browser.shows('Where the code comes from', 'h1')
  await browser.shows('Progress', '.s-head [aria-current]')
  /* from the text of the page the Tab key finds the first list, and Enter opens it */
  await browser.until('the page has the focus', () => document.activeElement?.id === 'main')
  const focused = (): string => document.activeElement?.tagName ?? ''
  for (let presses = 0; presses < 4 && await browser.run(focused) !== 'SUMMARY'; presses++) await browser.type('\uE004')
  await browser.type('\uE007')
  await browser.shows('Install a mod from a zip file', 'details[open]')
  assert.equal(await browser.run(() => document.querySelectorAll('details[open]').length), 1)
})

it('the bar of a group leads to its features, also when the address is opened directly', async () => {
  const high = (): number => document.getElementById('demo.mods.list')?.getBoundingClientRect().top ?? 0
  await browser.go(`${site.url}#/progress/raul/mods`)
  const before = await browser.run(high)
  await browser.click('.s-sets a', 'The list')
  await browser.until('the group is further up', () => scrollY > 0)
  const after = await browser.run(high)
  assert.ok(after < before, `${after} of ${before}`)
  await browser.shows('Manage mods', 'h1')
  await browser.go(`${site.url}#/progress/raul/mods/demo.mods.list`)
  await browser.until('the group is further up', () => scrollY > 0)
})

it('no page is wider than its window, wide or narrow, light or dark', async () => {
  for (const [scheme, width] of [
    ['dark', 1280],
    ['dark', 390],
    ['light', 1280],
    ['light', 390],
  ] as const) {
    const window = await Browser.open({ scheme, width })
    try {
      for (const page of PAGES) {
        await window.go(`${site.url}#/${page}`)
        await window.until(`the page ${page} is there`, (hash) => location.hash === hash && !!document.querySelector('h1')
          && [
            ...document.querySelectorAll('iframe'),
          ].every((frame) =>
            !frame.offsetParent || !!frame.contentDocument?.querySelector('[data-act="nav"]')), `#/${page}`)
        assert.ok(await window.run(() => document.documentElement.scrollWidth <= innerWidth), `${page} at ${width}`)
        await window.keep([
          'site',
          ...page.split('/'),
          scheme,
          width,
        ].filter(Boolean).join('-'))
      }
      assert.deepEqual(window.errors, [])
      assert.deepEqual(window.askedElsewhere(site.url), [])
    } finally {
      await window.close()
    }
  }
})

it('a link in the guide opens the page at its heading, and the search finds a word in the text', async () => {
  await browser.go(`${site.url}#/guide/profiles`)
  await browser.click('main a', 'the limits')
  await browser.until('the heading is in sight', () => {
    const at = document.getElementById('t-limits-and-known-faults')?.getBoundingClientRect()
    return !!at && at.top >= 0 && at.bottom <= innerHeight
  })
  await browser.click('main a', 'Guide')
  await browser.shows('The trash')
  await browser.click('main input')
  await browser.type('second')
  await browser.until('one page is left', () => document.querySelectorAll('.s-pages a').length === 1)
  await browser.shows('Profiles', '.s-pages')
})

it('the demo runs inside the site', async () => {
  await browser.go(`${site.url}#/demo/raul`)
  await browser.until('the window of Raul is drawn', () =>
    !!document.querySelector('iframe')?.contentDocument?.querySelector('[data-act="nav"]'))
})

it('the line between the two states of an option moves with the keys and with the mouse', async () => {
  const at = (): string => document.querySelector<HTMLInputElement>('.s-compare input')?.value ?? ''
  await browser.go(`${site.url}#/demo/engine`)
  await browser.until('the two states lie on each other', () => !!document.querySelector('.s-compare.s-joined input'))
  assert.equal(await browser.run(at), '50')
  await browser.run(() => document.querySelector<HTMLInputElement>('.s-compare input')?.focus())
  /* the key to the right of WebDriver */
  await browser.type('\uE014\uE014')
  assert.equal(await browser.run(at), '52')
  await browser.type('\uE012')
  assert.equal(await browser.run(at), '51')
  await browser.run(() => {
    const input = document.querySelector<HTMLInputElement>('.s-compare input')
    if (input) input.value = '10'
  })
  await browser.click('.s-compare input')
  await browser.until('the line is in the middle again', () =>
    Math.abs(Number(document.querySelector<HTMLInputElement>('.s-compare input')?.value) - 50) <= 1)
})
