// SPDX-License-Identifier: GPL-3.0-only
/* What holds for the look of every page: its order in the sidebar, its place in a small and in a large window, and text that can be
   read on whatever is behind it. */
import type { Served } from './serve.ts'
import assert from 'node:assert/strict'
import { after, afterEach, before, beforeEach, it } from 'node:test'
import { Browser } from './browser.ts'
import { serve } from './serve.ts'

let demo: Served
let browser: Browser
before(async () => {
  demo = await serve('dist')
  browser = await Browser.open()
})
after(async () => {
  await browser?.close()
  await demo?.close()
})
beforeEach(async () => {
  await browser.go(demo.url)
  await browser.shows('Demo data: nothing here is checked or changed on your computer')
})
afterEach(() => {
  assert.deepEqual(browser.errors.splice(0), [])
  assert.deepEqual(browser.askedElsewhere(demo.url), [])
})

const PAGES = [
  'home',
  'mods',
  'colls',
  'load',
  'vers',
  'backups',
  'game',
  'pics',
  'far',
  'bench',
  'stab',
  'doctor',
  'tools',
  'commands',
  'system',
  'settings',
]
/* the pages that are a design only: their tabs do nothing */
const DESIGNS = ['pics', 'bench', 'stab']
async function calm(): Promise<void> {
  await browser.until('nothing moves or changes colour', () => !document.getAnimations().some((one) => one.playState === 'running'))
}
/* opens every page, and every tab of it, and calls look on each when nothing moves in any more */
async function everywhere(look: (where: string) => Promise<void>): Promise<void> {
  for (const id of PAGES) {
    await browser.click(`[data-act="nav"][data-arg="${id}"]`)
    await browser.until(`the page ${id} is open`, (page) => document.querySelector(`[data-arg="${page}"]`)?.getAttribute('aria-current') === 'page', id)
    await calm()
    const tabs = DESIGNS.includes(id)
      ? []
      : await browser.run(() => [
          ...document.querySelectorAll('.main .ui-tab'),
        ].map((tab) => (tab.textContent ?? '').trim()))
    if (!tabs.length) await look(id)
    for (const [i, tab] of tabs.entries()) {
      await browser.run((at) => document.querySelectorAll<HTMLElement>('.main .ui-tab')[at]?.click(), i)
      await browser.until(`the tab ${tab} is open`, (at) => document.querySelectorAll('.main .ui-tab')[at]?.getAttribute('aria-selected') === 'true', i)
      await calm()
      await look(`${id}, ${tab}`)
    }
  }
}

it('the sidebar has every page in one order, each with an icon', async () => {
  const seen = await browser.run(() => [
    ...document.querySelectorAll<HTMLElement>('nav [data-act="nav"]'),
  ].map((item) => ({
    id: item.dataset.arg,
    drawn: !!item.querySelector('svg')?.childElementCount,
  })))
  assert.deepEqual(seen.map((one) => one.id), PAGES)
  assert.deepEqual(seen.filter((one) => !one.drawn).map((one) => one.id), [])
})

/* the least that the window can be made (apps/raul-desktop/src/size.rs), and a large screen */
for (const [width, height] of [
  [800, 560],
  [1024, 700],
  [2560, 1440],
] as const) {
  it(`every page fits a window of ${width} by ${height}`, async () => {
    await browser.size(width, height)
    const wrong: string[] = []
    await everywhere(async (where) => {
      const found = await browser.run(() => {
        const page = document.querySelector('.mscroll')
        const out: string[] = []
        if (document.documentElement.scrollWidth > innerWidth) out.push('the window scrolls sideways')
        if (document.documentElement.scrollHeight > innerHeight) out.push('the whole window scrolls')
        if (page && page.scrollWidth > page.clientWidth) out.push('the page is wider than its place')
        for (const el of document.querySelectorAll<HTMLElement>('button, input, a[href]')) {
          const box = el.getBoundingClientRect()
          const strip = el.closest('[role="tablist"]')
          if (box.width && !strip && (box.left < 0 || box.right > innerWidth + 1)) out.push(`${el.getAttribute('aria-label') ?? el.textContent} is cut off`)
        }
        const title = document.querySelector('h1')
        if (title && title.scrollWidth > title.clientWidth) out.push('the title is cut off')
        for (const el of document.querySelectorAll<HTMLElement>('.main .ui-nm')) {
          if (el.clientWidth < 100 && el.scrollWidth > el.clientWidth) out.push(`nothing is left of the name ${el.textContent}`)
        }
        return out
      })
      wrong.push(...found.map((what) => `${where}: ${what}`))
      if (width < 1000) await browser.keep(`small-${where.replaceAll(/\W+/g, '-')}`)
    })
    assert.deepEqual(wrong, [])
  })
}

/* The words on the page whose colour is too close to what is behind them: 4.5 to 1, and 3 to 1 for large text (WCAG 2.2, 1.4.3).
   What cannot be used now is left out, as there. */
function faint(): string[] {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 1
  const paint = canvas.getContext('2d', { willReadFrequently: true })
  if (!paint) return ['nothing can be painted']
  const lay = (color: string, alpha = 1): number => {
    paint.globalAlpha = alpha
    paint.fillStyle = color
    paint.fillRect(0, 0, 1, 1)
    const [r = 0, g = 0, b = 0] = [
      ...paint.getImageData(0, 0, 1, 1).data,
    ].map((v) => v / 255 <= 0.04045
      ? v / 255 / 12.92
      : ((v / 255 + 0.055) / 1.055) ** 2.4)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
  }
  const out = new Set<string>()
  const words = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
  while (words.nextNode()) {
    const text = (words.currentNode.textContent ?? '').trim()
    const el = words.currentNode.parentElement
    if (!text || !el?.checkVisibility({ visibilityProperty: true }) || el.closest(':disabled, [aria-disabled="true"], style, script')) continue
    const up: Element[] = []
    for (let at: Element | null = el; at; at = at.parentElement) up.unshift(at)
    let behind = lay('#000')
    let alpha = 1
    for (const one of up) {
      const look = getComputedStyle(one)
      alpha *= Number(look.opacity)
      behind = lay(look.backgroundColor)
    }
    const { color, fontSize, fontWeight } = getComputedStyle(el)
    const front = lay(color, alpha)
    const size = Number.parseFloat(fontSize)
    const least = size >= 24 || (size >= 18.66 && Number(fontWeight) >= 700)
      ? 3
      : 4.5
    const ratio = (Math.max(front, behind) + 0.05) / (Math.min(front, behind) + 0.05)
    if (ratio < least) out.add(`${text.slice(0, 40)}: ${ratio.toFixed(2)}`)
  }
  return [...out]
}

it('the text of every page can be read on what is behind it, also with high contrast', async () => {
  const wrong: string[] = []
  const look = async (where: string): Promise<void> => {
    wrong.push(...(await browser.run(faint)).map((what) => `${where}: ${what}`))
  }
  await everywhere(look)
  await browser.click('[role="switch"][aria-label="High contrast"]')
  await browser.until('the contrast is high', () => document.documentElement.dataset.hc === '1')
  await everywhere(async (where) => look(`high contrast, ${where}`))
  assert.deepEqual(wrong, [])
  /* a word that cannot be read is found */
  await browser.run(() => document.querySelector('h1')?.setAttribute('style', 'color: #444'))
  await calm()
  assert.match((await browser.run(faint)).join(), /^Settings: /)
})
