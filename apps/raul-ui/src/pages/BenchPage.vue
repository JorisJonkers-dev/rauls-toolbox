<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Benchmarks, built only from the shared components. Overview: the speed of the last run (or the running benchmark),
     its tiles and the history chart. History: the runs of this profile. Settings: what the benchmark runs with, the
     game settings or its own. Routes: the routes the benchmark walks. -->
<script setup lang="ts">
import type { HistRow } from '../parts/RunHistory.vue'
import type { ChartMark, ChartRun, MenuItem, RouteMap, RowParts, StatTile } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { rowOf, setGame, toggleGame } from '../parts/game'
import GameRow from '../parts/GameRow.vue'
import { clockBar, jobOf } from '../parts/jobs'
import RunAct from '../parts/RunAct.vue'
import RunHistory from '../parts/RunHistory.vue'
import { runName, runProf, tabDots, tabOf, versionOptions } from '../parts/runs'
import {
  UiChart,
  UiEmpty,
  UiJobCard,
  UiLink,
  UiPage,
  UiPageBar,
  UiRouteMaps,
  UiSection,
  UiSeg,
  UiSetRow,
  UiSetSection,
  UiSettings,
  UiStatTiles,
} from '../ui'

const TABS = ['o', 'h', 's', 'r']
const CATS = [
  'Display',
  'Graphics',
  'Audio',
  'Controls',
  'Gameplay',
]
const NO_MOD = 'No mod is on, so there is nothing to test.'
const STEPS = [
  'Loading Goodsprings',
  'Walking to Primm',
  'Crossing the Strip',
  'Back to the start',
]
/* the history: the date, the profile and version with its tags, the average and the 1 % low */
const RUNS: RowParts = {
  lead: '90px',
  tags: '160px',
  meta: ['64px', '72px'],
}
const RUN_COLS = {
  lead: { label: 'Date', sort: 't' },
  name: { label: 'Profile · Version', sort: 'name' },
  meta0: { label: 'FPS', sort: 'avg' },
  meta1: { label: '1 % low' },
}
const SEG: [string, string][] = [
  ['same', 'Same as game'],
  ['custom', 'Custom'],
]

const v = computed(() => {
  tick()
  const { S } = G
  const p = runProf()
  if (!p) return null
  const j = jobOf(`bench:${p.id}`)
  const last = p.bench.at(-1)
  const prev = p.bench.at(-2)
  const noMod = !p.mods.some((m) => m.on)
  const bw = S.g.benchWin ?? 'min'
  const custom = G.bsCfg(p).custom
  const delta = last && prev
    ? Math.round((last.avg - prev.avg) / prev.avg * 100)
    : null
  const items: MenuItem[] = [
    { head: 'Game window' },
    ...([
      ['head', 'Headless'],
      ['min', 'Minimized'],
      ['full', 'Full screen'],
    ] as const).map(([k, t]): MenuItem => ({
      label: t,
      icon: k === bw
        ? 'check'
        : 'off',
      run: () => act('benchWin', k),
    })),
    { sep: true },
    { head: 'Settings' },
    ...SEG.map(([k, t]): MenuItem => ({
      label: t,
      icon: (k === 'custom') === custom
        ? 'check'
        : 'off',
      run: () => act('benchSet', k),
    })),
  ]
  /* the benchmark in progress */
  const step = j
    ? Math.min(3, Math.floor(j.p * 4))
    : 0
  const bar = j
    ? clockBar(j, `${STEPS[step] ?? ''} · step ${step + 1} of 4`)
    : null
  /* the chart: the last eight runs, with what changed between them */
  const runs = p.bench.slice(-8)
  const off = p.bench.length - runs.length
  const chart: ChartRun[] = runs.map((r, i) => {
    const ver = p.versions.find((x) => x.id === r.vid)
    return {
      avg: r.avg,
      low: r.low,
      cur: !!ver && ver.id === p.cur,
      menu: {
        act: 'ptMenu',
        arg: String(off + i),
        k: `pt:${off + i}`,
      },
      label: ver
        ? G.vName(ver)
        : G.fdate(r.t),
      tip: `Run ${G.fdate(r.t)} · ${p.name} · ${ver
        ? G.vName(ver)
        : G.fdate(r.t)} · ${r.avg} fps average, ${r.low} fps 1 % low${r.set
        ? ` · ${G.bsDesc(r.set)}`
        : ''}`,
    }
  })
  const marks: ChartMark[] = [
    ...runs.flatMap((r, i): ChartMark[] => {
      const next = runs[i + 1]
      return next
        ? p.events.filter((e) => e.t > r.t && e.t <= next.t).map((e) => ({
            after: i,
            kind: 'ev' as const,
            tip: `Version changed: ${e.label} · ${G.fdate(e.t)}`,
          }))
        : []
    }),
    ...G.bsChanges(runs).flatMap((c, i): ChartMark[] => c && i > 0
      ? [
          { after: i - 1, kind: 'ch', tip: `Settings changed: ${c}` },
        ]
      : []),
  ]
  const tiles: StatTile[] = last
    ? [
        [
          'Average',
          `${last.avg} fps`,
          delta !== null && delta < 0
            ? 'warn'
            : 'ok',
          'bolt',
        ],
        [
          '1 % low',
          `${last.low} fps`,
          'muted',
          'down',
        ],
        [
          'Frame',
          `${last.ft} ms`,
          'muted',
          'clock',
        ],
        prev && delta !== null
          ? [
              `Against ${G.fdate(prev.t)}`,
              `${delta >= 0
                ? '+'
                : ''}${delta} %`,
              delta >= 0
                ? 'ok'
                : 'warn',
              delta >= 0
                ? 'up'
                : 'down',
            ]
          : ['First run', '–', 'muted', 'flag'],
      ]
    : []
  /* the history */
  const hist = p.bench.slice().reverse().map((r, i): HistRow => ({
    key: `${r.t}-${i}`,
    name: runName(p, r),
    vid: r.vid,
    lead: {
      text: G.fdate(r.t),
    },
    tags: [
      ...r.vid === p.cur
        ? [
            { label: 'current', tone: 'acc' as const },
          ]
        : [],
      ...r === last
        ? [
            { label: 'Latest', tone: 'acc' as const },
          ]
        : [],
    ],
    meta: [`${r.avg}`, `${r.low}`],
    sort: { t: r.t, avg: r.avg },
  }))
  /* the settings: the game settings as they are saved, or the benchmark's own */
  const sections = CATS.map((cat) => ({
    cat,
    rows: G.GS_FIELDS.filter((f) => f.card === cat).map((f) => rowOf(f, !custom)),
  })).filter((s) => s.rows.length)
  const routes: RouteMap[] = G.BENCH_ROUTES.map(([name, points, why]) => ({ name, points, why }))
  return {
    id: p.id,
    tab: tabOf('bench', TABS),
    dots: tabDots('bench', TABS),
    running: !!j,
    items,
    noMod,
    bar,
    fps: j
      ? Math.round(55 + Math.sin(j.p * 20) * 9)
      : 0,
    has: !!last,
    tiles,
    chart,
    marks,
    hist,
    vopts: versionOptions(p),
    custom,
    sections,
    routes: last
      ? routes
      : [],
  }
})
</script>

<template>
  <UiPage v-if="v" id="bench">
    <template #bar>
      <UiPageBar
        icon="bolt" title="Benchmarks" :tab="v.tab" :dots="v.dots"
        :tabs="[['o', 'Overview'], ['h', 'History'], ['s', 'Settings'], ['r', 'Routes']]"
        @update:tab="act('ptab', `bench:${$event}`)"
      >
        <template #actions>
          <RunAct
            :job="`bench:${v.id}`" :running="v.running" :items="v.items" cancel-icon="stop" :dis="v.noMod"
            :title="v.noMod ? NO_MOD : 'Run the benchmark'" menu-title="Window and settings of the run"
            data-tour="bench-run" @run="act('benchGo', '')"
          />
        </template>
      </UiPageBar>
    </template>

    <template v-if="v.tab === 'o'">
      <UiJobCard
        v-if="v.bar" kind="bolt" title="Running the benchmark route" :bar="v.bar" :note="`${v.fps} fps`"
      />
      <template v-else-if="v.has">
        <UiStatTiles :tiles="v.tiles" />
        <UiSection title="Average fps" card>
          <UiChart
            :runs="v.chart" :marks="v.marks" label="Average fps per run"
          />
        </UiSection>
      </template>
      <UiEmpty v-else text="No run yet. Press Run." />
    </template>

    <RunHistory
      v-else-if="v.tab === 'h'" :parts="RUNS" :cols="RUN_COLS" :rows="v.hist" :versions="v.vopts" by="t" noun="run"
      empty="No runs of this version."
    />

    <UiSettings v-else-if="v.tab === 's'">
      <UiSetSection title="Benchmark settings">
        <UiSetRow label="Settings">
          <UiSeg :model-value="v.custom ? 'custom' : 'same'" :opts="SEG" label="Benchmark settings" @update:model-value="act('benchSet', $event)" />
          <UiLink label="Open Game settings →" @click="act('gsOpen', 'Display')" />
        </UiSetRow>
      </UiSetSection>
      <UiSetSection v-for="s in v.sections" :key="s.cat" :title="s.cat">
        <GameRow v-for="r in s.rows" :key="r.f.id" :row="r" :dis="!v.custom" @set="setGame" @toggle="toggleGame" />
      </UiSetSection>
    </UiSettings>

    <template v-else>
      <UiSection v-if="v.routes.length" title="Routes walked">
        <UiRouteMaps :routes="v.routes" label="Routes walked" />
      </UiSection>
      <UiEmpty v-else text="No runs yet." />
    </template>
  </UiPage>
</template>
