// SPDX-License-Identifier: GPL-3.0-only
import type { Component } from 'vue'
import type { SiteData } from '../data'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { collect, EXAMPLE } from '../../../scripts/site'
import { SITE } from '../data'
import CapabilityPage from './CapabilityPage.vue'
import DownloadPage from './DownloadPage.vue'
import ProgressPage from './ProgressPage.vue'
import RoadmapPage from './RoadmapPage.vue'

const example = collect(EXAMPLE, true)
const nothing: SiteData = {
  madeUp: false,
  progress: null,
  roadmap: null,
  releases: [],
  files: [],
}

function draw(page: Component, site: SiteData, props: Record<string, string> = {}): Promise<string> {
  return renderToString(createSSRApp(page, props).provide(SITE, site))
}

it('every page says something sensible when nothing was written yet', async () => {
  assert.match(await draw(ProgressPage, nothing), /The progress has not been counted yet\./)
  assert.match(await draw(RoadmapPage, nothing), /The roadmap has not been written yet\./)
  const download = await draw(DownloadPage, nothing)
  assert.match(download, /There is no release yet\./)
  assert.doesNotMatch(download, /href="https?:/)
})

it('the progress page has a card with its number for every part, and a track without a feature says so', async () => {
  const page = await draw(ProgressPage, example)
  for (const words of [
    'Manage mods',
    '<b>5 of 7</b>',
    'No feature is listed here yet.',
    'Counted on 31 January 2026.',
    '1 needs the game to prove, 2 work another way',
  ]) {
    assert.ok(page.includes(words), words)
  }
  assert.doesNotMatch(page, /No test results yet/)
  assert.ok(example.progress)
  const untested = {
    ...example,
    progress: { ...example.progress, results: false },
  }
  assert.match(await draw(ProgressPage, untested), /No test results yet, so nothing counts as proven\./)
})

it('the trend of a track is shown when tally drew one', async () => {
  assert.doesNotMatch(await draw(ProgressPage, example, { only: 'raul' }), /<img/)
  const files = ['progress/raul/trend-dark.svg', 'progress/raul/trend-light.svg']
  assert.match(await draw(ProgressPage, { ...example, files }, { only: 'raul' }), /<img src="progress\/raul\/trend-light\.svg"/)
})

it('a part lists its features, those that are not built first, and no id', async () => {
  const page = await draw(CapabilityPage, example, { track: 'raul', part: 'mods' })
  const titles = [
    'Install several mods at once',
    'Write a note at a mod',
    'Group mods under',
    'Answer the questions',
    'Install a mod from a zip file',
  ]
  const places = titles.map((title) => page.lastIndexOf(title))
  assert.ok(places.every((place) => place > 0))
  assert.deepEqual(places, [...places].sort((a, b) => a - b))
  assert.match(page, /Not built, later/)
  assert.match(page, /<code>raul instance undo<\/code>/)
  assert.doesNotMatch(page, /mods\.install/)
})

it('an address of a track or a part that is gone says so', async () => {
  assert.match(await draw(ProgressPage, example, { only: 'gone' }), /This page does not exist/)
  assert.match(await draw(CapabilityPage, example, { track: 'raul', part: 'gone' }), /This page does not exist/)
})

it('the roadmap has the next version in detail, later ones short, and no day', async () => {
  const page = await draw(RoadmapPage, example)
  const at = (words: string): number => {
    const place = page.indexOf(words)
    assert.ok(place > 0, words)
    return place
  }
  assert.ok(at('Raul 0.2') < at('What you get') && at('What you get') < at('After that'))
  assert.ok(at('After that') < at('Raul 0.3') && at('Raul 0.3') < at('Raul 1.0') && at('Raul 1.0') < at('Finished'))
  assert.ok(at('Finished') < at('Raul 0.1'))
  at('1 of 3 pieces done')
  at('Nothing is written down for it yet')
  at('No version is planned yet.')
  assert.match(page, /1 feature not planned yet/)
  assert.doesNotMatch(page, /\b20\d\d\b|January/)
})

it('what a stranger writes in a title or in notes is text', async () => {
  assert.match(await draw(RoadmapPage, example), /&lt;img src=x onerror=alert\(1\)&gt; is a title/)
  const page = await draw(DownloadPage, example)
  assert.match(page, /&lt;b&gt;This is text\.&lt;\/b&gt;/)
  assert.doesNotMatch(page, /<b>This is text/)
})

it('the newest release of a product is open, with its files', async () => {
  const page = await draw(DownloadPage, example)
  assert.equal(page.match(/<details[^>]* open/g)?.length, 1)
  assert.match(page, /raul-linux\.tar\.gz<\/a> <span class="s-quiet">12\.3 MB/)
  assert.match(page, /This release has no file to download\./)
})
