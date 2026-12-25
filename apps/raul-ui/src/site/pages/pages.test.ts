// SPDX-License-Identifier: GPL-3.0-only
import type { Component } from 'vue'
import type { SiteData } from '../data'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { collect, EXAMPLE } from '../../../scripts/site'
import { SITE } from '../data'
import { fromSource, STAGES } from '../words'
import CapabilityPage from './CapabilityPage.vue'
import DemoPage from './DemoPage.vue'
import DownloadPage from './DownloadPage.vue'
import GuideIndexPage from './GuideIndexPage.vue'
import GuidePage from './GuidePage.vue'
import HomePage from './HomePage.vue'
import ProgressPage from './ProgressPage.vue'
import RoadmapPage from './RoadmapPage.vue'
import SourcesPage from './SourcesPage.vue'

const example = collect(EXAMPLE, EXAMPLE, true)
const nothing: SiteData = {
  madeUp: false,
  progress: null,
  roadmap: null,
  releases: [],
  guide: [],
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

it('the sources have a bar each with the features behind it, and the progress leads there', async () => {
  assert.match(await draw(ProgressPage, example), /<a href="#\/sources">Where the code comes from<\/a>/)
  assert.doesNotMatch(await draw(ProgressPage, example, { only: 'raul' }), /#\/sources/)
  assert.match(await draw(SourcesPage, nothing), /The sources have not been counted yet\./)
  const page = await draw(SourcesPage, example)
  const [, mods = '', launcher = '', own = ''] = page.split('<h2')
  for (const words of [
    'old-mod-manager',
    'Licence: GPL-3.0-only',
    '<b>3 of 4</b>',
    '4 features behind this bar',
    'Install a mod from a zip file',
    'href="#/progress/raul/mods"',
  ]) {
    assert.ok(mods.includes(words), words)
  }
  assert.match(launcher, /old-launcher[\s\S]*Licence: MIT[\s\S]*<b>1 of 3<\/b>[\s\S]*1 needs the game to prove, 2 work another way/)
  assert.match(own, /Own work[\s\S]*<b>5 of 7<\/b>/)
  assert.doesNotMatch(own, /Licence|Install a mod from a zip file/)
})

it('every source counts the features that are behind its bar, and every feature is behind one', () => {
  const progress = example.progress
  assert.ok(progress?.sources)
  let behind = 0
  for (const source of progress.sources) {
    const rows = fromSource(progress.tracks, source.id)
    assert.equal(rows.length, source.counts.total, source.name)
    for (const stage of STAGES) assert.equal(rows.filter((row) => row.feature.stage === stage).length, source.counts[stage], source.name)
    behind += rows.length
  }
  assert.equal(behind, progress.tracks.reduce((sum, track) => sum + track.counts.total, 0))
})

it('without a feature from a source the progress does not lead to the sources', async () => {
  assert.ok(example.progress)
  const own = example.progress.sources?.filter((source) => source.id === undefined) ?? []
  assert.doesNotMatch(await draw(ProgressPage, {
    ...example,
    progress: { ...example.progress, sources: own },
  }), /#\/sources/)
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

it('the first page leads on, with and without data', async () => {
  const empty = await draw(HomePage, nothing)
  assert.match(empty, /There is no release yet/)
  assert.doesNotMatch(empty, /How far it is|What comes next/)
  const page = await draw(HomePage, example)
  assert.doesNotMatch(page, /There is no release yet/)
  assert.match(page, /href="#\/progress\/raul"/)
  assert.match(page, /<b>Raul 0\.2<\/b>/)
  assert.doesNotMatch(page, /Raul 0\.3/)
})

it('the guide lists its pages in their groups', async () => {
  assert.match(await draw(GuideIndexPage, nothing), /There is no page yet\./)
  const page = await draw(GuideIndexPage, example)
  assert.ok(page.indexOf('Start here') < page.indexOf('href="#/guide/profiles"'))
  assert.ok(page.indexOf('For mod authors and contributors') < page.indexOf('href="#/guide/trash"'))
  assert.doesNotMatch(page, /How to write a page/)
})

it('a page of the guide is drawn as text, with links that lead somewhere', async () => {
  assert.match(await draw(GuidePage, example, { name: 'gone' }), /This page does not exist/)
  const page = await draw(GuidePage, example, { name: 'profiles' })
  for (const words of [
    '<h1>Profiles</h1>',
    '<h2 id="t-how-to-use-it">How to use it</h2>',
    'an empty Profile, &lt;name&gt; in quotes',
    '<ol><li><p>Make a Profile.</p></li>',
    '<th scope="col">Command</th>',
    '<blockquote><p>A quote holds text of its own.</p></blockquote>',
    'href="#/guide/trash"',
    'href="https://github.com/JorisJonkers-dev/rauls-toolbox/blob/main/docs/adr/README.md"',
    '&lt;b onclick=&quot;alert(1)&quot;&gt;not bold&lt;/b&gt;, and no link.',
  ]) {
    assert.ok(page.includes(words), words)
  }
  assert.doesNotMatch(page, /<b onclick|javascript:/)
})

it('the demo stands in a frame of the site itself', async () => {
  assert.match(await draw(DemoPage, nothing), /<iframe src="\.\/demo\/"/)
})
