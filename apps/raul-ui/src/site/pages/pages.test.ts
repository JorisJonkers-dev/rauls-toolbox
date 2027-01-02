// SPDX-License-Identifier: GPL-3.0-only
import type { Component } from 'vue'
import type { SiteData } from '../data'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { collect, EXAMPLE, plainPictures } from '../../../scripts/site'
import { SITE } from '../data'
import { all, COMPARES } from '../pictures'
import { fromSource, STAGES } from '../words'
import CapabilityPage from './CapabilityPage.vue'
import DemoPage from './DemoPage.vue'
import DownloadPage from './DownloadPage.vue'
import EngineDemoPage from './EngineDemoPage.vue'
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

it('the progress page has a card with its numbers for every track and part, and a track without a feature says so', async () => {
  const page = await draw(ProgressPage, example)
  for (const words of [
    'Manage mods',
    '<b>71<small>%</small></b> <span>5 of 7',
    '<b>63<small>%</small></b> <span>7 of 11',
    'aria-label="Raul: 7 of 11. 3 proven on Linux, Windows and macOS, 2 tested, 2 built, 4 still to build, ',
    '<b>4</b> <span>Still to build</span>',
    'The list of features is being made',
    'Counted on 31 January 2026.',
    '1 needs the game to prove, 2 work another way',
  ]) {
    assert.ok(page.includes(words), words)
  }
  assert.doesNotMatch(page, /No test results yet|0 of 0/)
  assert.match(page, /What the stages mean/)
  const empty = example.progress?.tracks.find((track) => !track.counts.total)
  assert.ok(empty)
  assert.doesNotMatch(await draw(ProgressPage, example, { only: empty.id }), /What the stages mean|s-bar/)
  /* a part without a feature says so too, on its card and on its page */
  const [raul, ...others] = example.progress?.tracks ?? []
  const [first, ...parts] = raul?.capabilities ?? []
  assert.ok(example.progress && raul && first)
  const none = { ...first, counts: empty.counts, feature_sets: [] }
  const bare = {
    ...example,
    progress: {
      ...example.progress,
      tracks: [
        {
          ...raul,
          capabilities: [none, ...parts],
        },
        ...others,
      ],
    },
  }
  assert.doesNotMatch(await draw(ProgressPage, bare), /0 of 0/)
  const alone = await draw(CapabilityPage, bare, { track: raul.id, part: first.id })
  assert.match(alone, /The list of features is being made/)
  assert.doesNotMatch(alone, /0 of 0|<h2>Features|s-bar/)
  /* on the first page the cards stand under a heading */
  assert.match(await draw(HomePage, example), /<h2>How far it is<\/h2>[\s\S]*<h3 class="s-name">/)
  assert.ok(example.progress)
  const untested = {
    ...example,
    progress: { ...example.progress, results: false },
  }
  assert.match(await draw(ProgressPage, untested), /No test results yet, so nothing counts as proven\./)
})

it('what is counted apart stands under the tracks in the same cards, and its parts lead nowhere', async () => {
  const page = await draw(ProgressPage, example)
  const [tracks = '', apart = ''] = page.split('Script functions<')
  assert.doesNotMatch(tracks, /made-up extender/)
  for (const words of [
    '<b>30<small>%</small></b> <span>27 of 90',
    'The made-up extender',
    '<b>9<small>%</small></b> <span>5 of 54',
  ]) {
    assert.ok(apart.includes(words), words)
  }
  assert.doesNotMatch(apart, /<a /)
  assert.doesNotMatch(page, /script_functions/)
  /* the page of one track is about that track only */
  assert.doesNotMatch(await draw(ProgressPage, example, { only: 'raul' }), /Script functions/)
})

it('the trend of a track is shown when tally drew one', async () => {
  assert.doesNotMatch(await draw(ProgressPage, example, { only: 'raul' }), /<img/)
  const files = ['progress/raul/trend-dark.svg', 'progress/raul/trend-light.svg']
  assert.match(await draw(ProgressPage, { ...example, files }, { only: 'raul' }), /<img src="progress\/raul\/trend-light\.svg"/)
  assert.doesNotMatch(await draw(ProgressPage, { ...example, files }), /<img|Over time/)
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
    '3 of 4',
    '4 features behind this bar',
    'Install a mod from a zip file',
    'href="#/progress/raul/mods"',
  ]) {
    assert.ok(mods.includes(words), words)
  }
  assert.match(launcher, /old-launcher[\s\S]*Licence: MIT[\s\S]*1 of 3[\s\S]*1 needs the game to prove, 2 work another way/)
  assert.match(own, /Own work[\s\S]*5 of 7/)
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

it('a part lists the features of each group under its bar, those that are still to build first, and no id', async () => {
  const page = await draw(CapabilityPage, example, { track: 'raul', part: 'mods' })
  const titles = [
    'Install several mods at once',
    'Answer the questions',
    'Install a mod from a zip file',
    'Write a note at a mod',
    'Group mods under',
  ]
  const places = titles.map((title) => page.lastIndexOf(title))
  assert.ok(places.every((place) => place > 0))
  assert.deepEqual(places, [...places].sort((a, b) => a - b))
  assert.match(page, /Still to build, later/)
  assert.match(page, /<code>raul instance undo<\/code>/)
  /* the ids are addresses, and no words */
  assert.doesNotMatch(page, />[^<]*mods\.install/)
  const [, installing = '', list = ''] = page.split('<h3')
  for (const [group, title, share] of [
    [installing, 'Installing', '3 of 4'],
    [list, 'The list', '2 of 3'],
  ] as const) {
    assert.ok(group.includes(title) && group.includes(share), title)
    assert.equal(group.split('role="img"').length, 2)
  }
  assert.match(page, /href="#\/progress\/raul\/mods\/demo\.mods\.list"[\s\S]*id="demo\.mods\.list"/)
  /* every address is there once, also that of a feature */
  const ids = [
    ...page.matchAll(/ id="([^"]+)"/g),
  ].map((found) => found[1])
  assert.equal(new Set(ids).size, ids.length)
  assert.ok(ids.some((id) => id?.startsWith('demo.mods.install.')))
  /* one group needs no bar next to the one of the page, and has its address */
  const alone = await draw(CapabilityPage, example, { track: 'raul', part: 'play' })
  assert.doesNotMatch(alone, /<h3|Groups/)
  assert.match(alone, /id="demo\.play\.launch"/)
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

it('the newest release for each system is shown, with its files, and says the packages are not signed', async () => {
  const page = await draw(DownloadPage, example)
  /* each system has its own section with the newest release that has files for it */
  assert.match(page, /<h2>Raul<\/h2>/)
  assert.match(page, /<h3>Linux<\/h3>/)
  assert.match(page, /<h3>Windows<\/h3>/)
  assert.match(page, /<h3>macOS<\/h3>/)
  /* a product without a file has no section */
  assert.doesNotMatch(page, /<h2>Engine<\/h2>/)
  /* the files carry the names packaging-names.js makes */
  assert.match(page, /raul-0\.2\.0-rc\.1-linux-x86_64\.tar\.gz<\/a> <span class="s-quiet">12\.3 MB/)
  assert.match(page, /raul-0\.2\.0-rc\.1-windows-x86_64\.zip<\/a>/)
  assert.match(page, /raul-0\.2\.0-rc\.1-windows-x86_64\.exe<\/a>/)
  assert.match(page, /raul-0\.2\.0-rc\.1-macos-universal\.tar\.gz<\/a>/)
  /* the checksum list of a system is shown beside its files, with how to check a download */
  assert.match(page, /SHA256SUMS-linux<\/a>/)
  assert.match(page, /sha256sum --check --ignore-missing SHA256SUMS-linux/)
  /* the page says the packages are not signed yet */
  assert.match(page, /not signed yet/)
  /* the older release is folded away */
  assert.match(page, /Older releases/)
  assert.match(page, /Raul 0\.1\.0/)
})

it('both products are shown, Raul first, also when the engine has the newer release', async () => {
  const release = (product: string, tag: string, date: string, names: string[]): SiteData['releases'][number] => ({
    tag,
    title: tag,
    product,
    prerelease: false,
    date,
    notes: [],
    files: names.map((name) => ({ name, bytes: 1, url: `https://example.test/${name}` })),
  })
  const page = await draw(DownloadPage, {
    ...nothing,
    releases: [
      release('engine', 'nvengine-v0.3.0', '2026-03-01', ['nvengine-0.3.0-linux-x86_64.tar.gz', 'SHA256SUMS-linux']),
      release('raul', 'raul-v0.2.0', '2026-02-01', ['raul-0.2.0-linux-x86_64.tar.gz', 'SHA256SUMS-linux']),
      release('raul', 'raul-v0.1.0', '2026-01-01', ['raul-0.1.0-linux-x86_64.tar.gz']),
    ],
  })
  const at = (words: string): number => {
    const place = page.indexOf(words)
    assert.ok(place > 0, words)
    return place
  }
  assert.ok(at('<h2>Raul</h2>') < at('raul-0.2.0-linux-x86_64.tar.gz</a>'))
  assert.ok(at('raul-0.2.0-linux-x86_64.tar.gz</a>') < at('<h2>Engine</h2>'))
  assert.ok(at('<h2>Engine</h2>') < at('nvengine-0.3.0-linux-x86_64.tar.gz</a>'))
  assert.equal(page.match(/Check a download against/g)?.length, 2)
  /* only what is older than the newest of its own product is folded away */
  assert.ok(at('Older releases') < at('raul-0.1.0-linux-x86_64.tar.gz</a>'))
})

it('the first page leads on, with and without data', async () => {
  const empty = await draw(HomePage, nothing)
  assert.match(empty, /There is no release yet/)
  assert.doesNotMatch(empty, /How far it is|What comes next/)
  const page = await draw(HomePage, example)
  assert.doesNotMatch(page, /There is no release yet/)
  assert.match(page, /href="#\/progress\/raul"/)
  assert.match(page, /href="#\/progress\/engine">Engine<[\s\S]*The list of features is being made/)
  assert.match(page, /<b>Raul 0\.2<\/b>/)
  assert.doesNotMatch(page, /Raul 0\.3/)
})

it('the first page leads to both parts of the demo first', async () => {
  const page = await draw(HomePage, nothing)
  for (const words of ['href="#/demo/engine"', 'href="#/demo/raul"', 'Good to know']) assert.ok(page.includes(words), words)
  assert.ok(page.indexOf('href="#/demo/engine"') < page.indexOf('href="#/demo/raul"'))
  assert.ok(page.indexOf('href="#/demo/raul"') < page.indexOf('Good to know'))
})

it('the part of the engine shows its pictures with their size, loaded when they come near, and the two states one above the other', async () => {
  const page = await draw(EngineDemoPage, nothing)
  /* without a browser nothing is joined: both states are there, and there is no line to move */
  assert.doesNotMatch(page, /type="range"|s-joined/)
  assert.equal(page.match(/class="s-compare"/g)?.length, COMPARES.length)
  const images = [
    ...page.matchAll(/<img [^>]*>/g),
  ].map((found) => found[0])
  assert.ok(images.length > 20)
  for (const image of images) assert.match(image, /width="\d+" height="\d+" alt="[^"]{10,}" loading="(lazy|eager)"/)
  assert.equal(images.filter((image) => image.includes('loading="eager"')).length, 1)
  assert.match(page, /node scripts\/pictures\.ts junction/)
})

it('a visitor without scripts gets the pictures of the engine', () => {
  const plain = plainPictures()
  for (const compare of COMPARES) {
    assert.ok(plain.indexOf(compare.off.name) < plain.indexOf(compare.on.name), compare.id)
  }
  const named = all().map((one) => one.name).filter((name) => !name.startsWith('flight') && name !== 'raul-mods')
  for (const name of named) assert.ok(plain.includes(`./pictures/${name}-`), name)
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
