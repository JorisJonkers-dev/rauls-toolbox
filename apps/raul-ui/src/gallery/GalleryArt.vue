<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: progress in every kind, stat tiles and the legend; the drawings: location pictures, the LOD picture,
     the history chart, the sparkline and the welcome mark. -->
<script setup lang="ts">
import type { BarItem, LogLine } from '../ui'
import type { ChartMark, ChartRun } from '../ui/UiChart.vue'
import type { RouteMap } from '../ui/UiRouteMaps.vue'
import { computed, onBeforeUnmount, ref } from 'vue'
import { UiBar, UiBarChart, UiButton, UiCatCard, UiCatGrid, UiChart, UiJobCard, UiJobList, UiLodHero, UiLog, UiLogBox, UiNotice, UiPair, UiPicture, UiRouteMaps, UiSection, UiStateHero, UiStatTiles, UiTag, UiText, UiTimeBar, UiWelcomeMark } from '../ui'
import PageStage from './PageStage.vue'

const runs: ChartRun[] = [68, 71, 70, 64, 66, 74, 73, 75].map((avg, i) => ({
  avg,
  low: avg - 20 - (i % 3) * 3,
  tip: `Run ${i + 1}: ${avg} fps`,
  label: `Version ${17 + i}`,
  cur: i === 7,
}))
const marks: ChartMark[] = [
  { after: 2, kind: 'ev', tip: 'Version changed: added Ojo Bueno' },
  { after: 4, kind: 'ch', tip: 'Settings changed: shadows high' },
]
const loads = [
  2.3,
  2.7,
  2.1,
  3.2,
  1.8,
  2.5,
  3.0,
  2.2,
  2.9,
  1.6,
]
const pickedBar = ref<string | null>('Freeside')
const bars = computed((): BarItem[] => loads.map((s, i) => ({
  id: `Place ${i + 1}`,
  value: s,
  label: `Place ${i + 1}, ${s} seconds`,
  tip: `Place ${i + 1} · ${s} s`,
  tone: i === 1 || i === 6
    ? 'warn'
    : undefined,
  selected: pickedBar.value === `Place ${i + 1}`,
})))
const logLines: LogLine[] = [
  { tm: '14:02:10', level: 'info', text: 'Loaded Goodsprings in 1.8 s (1 of 80)' },
  {
    tm: '14:03:12',
    level: 'warn',
    text: 'Primm: Missing texture in WFO.esp',
    detail: 'A shrub near Primm uses a texture the mod does not ship.',
  },
  {
    tm: '14:06:20',
    level: 'err',
    text: 'Crash in Freeside',
    detail: 'Last place: Freeside. Crash log: crash/run.log.',
  },
]
const logQ = ref('')
const logOnly = ref(false)
const logShown = computed(() => logLines.filter((l) => (!logOnly.value || l.level !== 'info') && l.text.toLowerCase().includes(logQ.value.toLowerCase())))
const files = Array.from({ length: 40 }, (_, i) => ({ name: `File ${i + 1} · ${[
  'Frontier Signs',
  'NMC Texture Pack',
  'Cactus Rocks',
  'Ojo Bueno',
][i % 4]}`, meta: `${(i * 37) % 900 + 20} MB` }))
const live = ref(0)
let timer = 0
function demo(): void {
  live.value = 0
  clearInterval(timer)
  timer = window.setInterval(() => {
    live.value = Math.min(60, live.value + 1)
    if (live.value >= 60) clearInterval(timer)
  }, 250)
}
onBeforeUnmount(() => clearInterval(timer))
const places = [
  'town',
  'city',
  'ruins',
  'dam',
  'water',
  'rocks',
  'lodge',
  'mountain',
  'solar',
  'vault',
  'dome',
  'monument',
]
/* the routes of a benchmark: a map per place, and one with no route */
const routes: RouteMap[] = [
  {
    name: 'Goodsprings',
    points: [
      [-67857, 2332],
      [-68120, 2560],
      [-68470, 2900],
      [-68833, 3145],
      [-69380, 3260],
      [-70390, 3462],
    ],
  },
  {
    name: 'Freeside',
    points: [
      [2845, 425],
      [2410, 450],
      [1980, 470],
      [1592, 485],
      [1020, 780],
      [-461, 1553],
    ],
  },
  { name: 'Big MT', points: null, why: 'No path, skipped' },
]
</script>

<template>
  <section class="jg-item">
    <h2>Time bars and job bars</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiTimeBar :segs="[['ok', 16]]" :total="40" left="File 17 of 40 · Frontier Signs" right="3.8 of 9.6 GB · 12 MB/s · 2m 20s left" />
        <UiTimeBar label="Installing mods" :segs="[['ok', 17]]" :total="60" left="Mod 18 of 60 · Ojo Bueno" right="1m 20s left" />
        <UiTimeBar label="Building LOD" ind left="Objects" right="estimating" />
        <UiTimeBar :segs="[['ok', 30]]" :total="100" left="Downloading NMC Texture Pack" centre="30 of 100" right="3.8 of 9.6 GB · 2 min left" />
        <UiTimeBar label="Installing mods" :segs="[['ok', live]]" :total="60" :left="`Mod ${live + 1} of 60`" :right="live ? `${Math.ceil((60 - live) / 4)}s left` : 'estimating'" />
        <UiButton verb="run" sm label="Start demo" @click="demo" />
        <UiTimeBar :segs="[['ok', 54], ['hitch', 6]]" :total="100" :counts="[['ok', 54, 'installed'], ['warn', 6, 'skipped', 'warn']]" />
        <UiTimeBar :segs="[['ok', 100]]" :total="100" left="Done" right="12 min" />
        <UiTimeBar :segs="[['ok', 80], ['fail', 3]]" :total="100" incomplete left="Stopped" right="83 of 100" />
        <UiBar :p="0.6" /><UiBar :segs="[['ok', 12, 'Installed'], ['ready', 5, 'Ready'], ['hitch', 2, 'Manual'], ['fail', 1, 'Failed']]" :total="30" />
        <UiStatTiles :tiles="[['Average', '74 fps', 'ok'], ['1 % low', '47 fps'], ['To download', 287, 'warn'], ['Failed', 2, 'err']]" />
        <UiStatTiles :tiles="[['Locations loaded', '29 / 29', 'ok', 'ok'], ['Hitches', 2, 'warn', 'warn'], ['Crashes', 0, 'ok', 'err'], ['Average load', '2.2 s', 'muted', 'clock']]" />
        <UiNotice inline kind="info" text="LOD is out of date" details="3 mods changed since the last build."><template #action><UiButton verb="rebuild" sm /></template></UiNotice>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>State hero, bar chart and log</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiStateHero icon="ok" tone="ok" title="Stable" sub="9 Dec · Extended · 7 min · 2 hitches" />
        <UiStateHero icon="warn" tone="warn" title="Stable with warnings" sub="9 Dec · Extended · 7 min · 3 locations with problems" />
        <UiStateHero icon="warn" tone="off" title="Not tested" />
        <UiSection title="Load time per location" card>
          <UiBarChart :items="bars" label="Load time per location" @pick="pickedBar = pickedBar === $event ? null : $event" />
          <UiLog v-if="pickedBar" short closable :title="`${pickedBar} · 2.7 s · 1 hitch`" :lines="logLines.slice(0, 2)" label="Log of the place" @close="pickedBar = null" />
        </UiSection>
        <UiSection title="Log, searchable">
          <UiLog v-model:q="logQ" v-model:only="logOnly" search :lines="logShown" label="Full log" />
        </UiSection>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Job cards: a scrolling file list that follows the current file</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiJobCard kind="dl" title="Downloading Beautiful" :bar="{ segs: [['ok', 16]], total: 40, left: 'File 17 of 40', right: '2m 20s left' }">
          <template #action><UiButton verb="stop" kind="ghost" sm /></template>
          <UiJobList :items="files" :cur="16" label="Files" />
        </UiJobCard>
        <UiJobCard kind="refresh" title="Updating the engine to 0.25.0" note="The game keeps running on 0.24.0 until the next start." :bar="{ segs: [['ok', 40]], total: 100, left: 'Step 2 of 4 · Checking the download', right: '3s left' }" />
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Catalog grid</h2>
    <PageStage>
      <div class="pg">
        <UiCatGrid>
          <UiCatCard icon="mods" title="Beautiful" desc="Tale of Two Wastelands with textures, light and weather turned up." meta="328 mods · 96 GB">
            <UiButton kind="ghost" sm label="Added" dis />
          </UiCatCard>
          <UiCatCard icon="bolt" title="Lean" desc="Fixes and performance only." meta="42 mods · 4 GB"><UiButton verb="add" sm /></UiCatCard>
          <UiCatCard icon="lod" title="Viva" desc="New Vegas only, the full look." meta="210 mods · 60 GB"><UiButton verb="add" sm /></UiCatCard>
        </UiCatGrid>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Drawings</h2>
    <PageStage>
      <div class="pg jg-pics">
        <UiPicture v-for="k in places" :key="k" :kind="k" :look="k.length % 2 === 0" :trees="k.length > 4" q="balanced" :label="k" :caption="k" />
        <UiPicture kind="ruinsdc" dc look trees q="high" label="Capital Wasteland" caption="Capital Wasteland, high" />
        <UiPicture kind="town" q="performance" label="Performance" caption="Performance LOD" />
      </div>
      <div class="pg jg-col">
        <UiPair>
          <UiPicture kind="town" look trees q="high" label="Goodsprings" caption="Beautiful · Wasteland Flora Overhaul enabled · 6 Dec">
            <template #head><UiTag label="A" tone="acc" /><UiButton sm trail="chevd" label="Wasteland Flora Overhaul enabled · current" /></template>
          </UiPicture>
          <UiPicture kind="town" q="balanced" label="Goodsprings: not taken yet" blank caption="Beautiful · First version · 1 Dec">
            <template #head><UiTag label="B" tone="acc" /><UiButton sm trail="chevd" label="First version" /></template>
            No picture of Goodsprings in Beautiful · First version has been taken yet
            <UiButton sm icon="camera" label="Take pictures of this version" dis />
          </UiPicture>
        </UiPair>
        <UiPair one><UiPicture kind="dam" q="high" look label="Hoover Dam, zoomed" :zoom="2" :pan="{ x: -0.5, y: -0.3 }" caption="Zoomed 2x" /></UiPair>
        <UiLogBox text="error: scene: location novac was not reached within 120 s&#10;scene: goodsprings ready; picture kept" label="Log of the failed pictures" />
        <UiLodHero st="ok" q="high" head="LOD matches your mods" sub="Built 2 days ago, high quality." />
        <UiLodHero st="stale" q="balanced"><b>LOD is out of date</b><UiText tag="p">3 mods changed.</UiText><UiButton verb="rebuild" /></UiLodHero>
        <UiLodHero st="building" q="performance" head="Building distant land" />
        <UiLodHero st="never" q="balanced"><b>No LOD yet</b><UiText tag="p">Far views show the plain game.</UiText><UiButton verb="run" label="Build LOD" kind="primary" /></UiLodHero>
        <UiChart :runs="runs" :marks="marks" label="Benchmark history" />
        <UiChart :runs="[]" label="Benchmark history: empty" />
        <UiChart :runs="runs.slice(0, 1)" label="Benchmark history: one run" />
        <UiRouteMaps
          label="Routes walked"
          :routes="routes"
        />
        <UiWelcomeMark />
      </div>
    </PageStage>
  </section>
</template>
