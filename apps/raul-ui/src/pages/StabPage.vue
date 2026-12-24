<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Stability, built only from the shared components. Overview: the state of the last run (or the running test), four
     tiles, the load time per location (a bar opens that location's log under the chart) and the locations with
     problems. Locations: every location in a sortable table. Log: the whole log. History: the runs of this profile. -->
<script setup lang="ts">
import type { HistRow } from '../parts/RunHistory.vue'
import type { BarItem, ListState, LogLine, MenuItem, RowParts, StatTile, TimeBar } from '../ui'
import { computed, ref } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { clockBar, jobOf } from '../parts/jobs'
import RunAct from '../parts/RunAct.vue'
import RunHistory from '../parts/RunHistory.vue'
import { runName, runProf, tabDots, tabOf, versionOptions } from '../parts/runs'
import { suiteOf } from '../parts/stab'
import {
  newList,
  sortRows,
  UiBarChart,
  UiColumns,
  UiJobCard,
  UiLog,
  UiPage,
  UiPageBar,
  UiRow,
  UiRows,
  UiSection,
  UiStateHero,
  UiStatTiles,
  UiStatus,
} from '../ui'

/* the locations table: a mark, the name with its region, the load time and the hitches, on one grid with its header */
const PLACES: RowParts = {
  lead: '24px',
  meta: ['100px', '90px'],
}
/* the history: a result mark, the profile and version, the current tag, the date, the test, the time and the result */
const RUNS: RowParts = {
  lead: '24px',
  tags: '90px',
  meta: ['100px', '110px', '80px', '110px'],
}
const RUN_COLS = {
  name: { label: 'Profile · Version', sort: 'name' },
  meta0: { label: 'Date', sort: 't' },
  meta1: { label: 'Test' },
  meta2: { label: 'Time' },
  meta3: { label: 'Result' },
}

const TABS = ['o', 'p', 'l', 'h']
const places = ref<ListState>(newList())

/* a time of day as seconds, and back */
function clockSecs(tm: string): number {
  const [h = 0, m = 0, x = 0] = tm.split(':').map(Number)
  return h * 3600 + m * 60 + x
}
function clockText(t: number): string {
  const two = (n: number): string => String(n).padStart(2, '0')
  return `${two(Math.floor(t / 3600) % 24)}:${two(Math.floor(t / 60) % 60)}:${two(t % 60)}`
}
function line(l: { k: 'info' | 'warn' | 'err'; tm: string; t: string; d: string }): LogLine {
  return {
    tm: l.tm,
    level: l.k,
    text: l.t,
    detail: l.d,
  }
}
function hitchText(n: number): string {
  return `${n} hitch${n === 1
    ? ''
    : 'es'}`
}

const v = computed(() => {
  tick()
  const { U } = G
  const p = runProf()
  if (!p) return null
  const pl = G.stabPlaces(p)
  const log = G.testLog(p)
  const last = p.stab.at(-1)
  const stn = G.stableNow(p)
  const suites = G.STAB_SUITES
  const bad = (x: { issue: boolean; h: number }): boolean => x.issue || x.h > 1
  const probs = pl.filter(bad)
  const hitches = pl.reduce((a, x) => a + x.h, 0)
  const avg = (pl.reduce((a, x) => a + x.s, 0) / (pl.length || 1)).toFixed(1)
  const crashes = last
    ? last.crashes ?? (last.ok
      ? 0
      : 1)
    : 0
  const suiteName = (k: string | undefined): string => suites[k ?? 'ext']?.name ?? 'Test'
  /* the run in progress */
  const j = jobOf(`stab:${p.id}`)
  const n = j
    ? suites[suiteOf(j)]?.places ?? 1
    : 0
  const at = j
    ? Math.min(n, Math.floor(j.p * n) + 1)
    : 0
  const h = j
    ? Math.floor(j.p * 3)
    : 0
  /* while a test runs the chart fills as it goes: the locations before this index are measured, this one is being
     loaded, the rest is still to come (-1: no run) */
  const live = j
    ? Math.min(pl.length, Math.floor(Math.min(1, j.p / 0.9) * pl.length))
    : -1
  const bar: TimeBar | null = j
    ? {
        ...clockBar(
          j,
          j.p < 0.9
            ? `Loading location ${at} of ${n} · ${G.PLACES[at % G.PLACES.length]?.[1] ?? 'Goodsprings'}`
            : 'Saving and reloading',
        ),
        segs: [
          [
            'ok',
            Math.max(0, Math.round(j.p * 100) - Math.round(h / n * 100)),
          ],
          [
            'hitch',
            Math.round(h / n * 100),
          ],
        ],
        counts: [
          [
            'ok',
            Math.max(0, Math.floor(j.p * n) - h),
            'loaded',
            'ok',
          ],
          ['warn', h, 'hitches', 'warn'],
          ['x', 0, 'failed', 'err'],
        ],
        skipLabel: '',
      }
    : null
  /* a location without lines of its own in the log still gets the time it was loaded at: the run's start plus the
     locations before it, so every log line carries a time */
  const start = clockSecs(log[0]?.tm ?? '14:02:00')
  const timeAt = (name: string, plus: number): string => {
    const i = pl.findIndex((x) => x.n === name)
    const before = pl.slice(0, i).reduce((a, x) => a + x.s + 34, 0)
    return clockText(start + Math.round(before) + plus)
  }
  /* the log of the location picked in the chart, or what the run measured there */
  const pk = pl.find((x) => x.n === U.stabPick)
  const own = pk
    ? log.filter((l) => `${l.t} ${l.d}`.includes(pk.n))
    : []
  const pickLines: LogLine[] = pk
    ? (own.length
        ? own.map(line)
        : [
            {
              tm: timeAt(pk.n, 0),
              level: 'info',
              text: `Loaded ${pk.n} in ${pk.s} s`,
            },
            {
              tm: timeAt(pk.n, 4),
              level: pk.h > 1
                ? 'warn'
                : 'info',
              text: `${hitchText(pk.h)} over 100 ms at ${pk.n}`,
            },
          ])
    : []
  const q = (U.logQ ?? '').toLowerCase()
  const only = !!U.logWarnOnly
  const shown = log.filter((l) => (!only || l.k !== 'info') && (!q || `${l.t}${l.d}`.toLowerCase().includes(q)))
  /* the locations table */
  const rows = sortRows(pl, places.value, {
    name: (x) => x.n,
    time: (x) => x.s,
    hitch: (x) => x.h,
  })
  /* the history */
  const hist = p.stab.slice().reverse().map((r): HistRow => ({
    key: `${r.t}`,
    name: runName(p, r),
    vid: r.vid,
    lead: {
      mark: r.ok ? 'ok' : 'err',
    },
    tags: r.vid === p.cur
      ? [
          { label: 'current', tone: 'acc' },
        ]
      : [],
    meta: [
      G.fdate(r.t),
      suiteName(r.suite),
      r.mins
        ? `${r.mins} min`
        : '',
      r.ok
        ? `${r.hitches ?? 0} hitches`
        : 'Crashed',
    ],
    sort: { t: r.t },
  }))
  const tiles: StatTile[] = [
    [
      'Locations loaded',
      `${pl.length} / ${pl.length}`,
      'ok',
      'ok',
    ],
    [
      'Hitches',
      hitches,
      hitches ? 'warn' : 'ok',
      'warn',
    ],
    [
      'Crashes',
      crashes,
      crashes ? 'err' : 'ok',
      'err',
    ],
    [
      'Average load',
      `${avg} s`,
      'muted',
      'clock',
    ],
  ]
  const suiteItems: MenuItem[] = Object.entries(suites).map(([k, s]) => ({
    label: `${s.name} · about ${s.mins} min`,
    icon: k === 'ext'
      ? 'shield'
      : 'bolt',
    note: k === 'ext'
      ? 'Every location, then travel and reload'
      : 'A quick pass over key locations',
    run: () => act('stabRun', k),
  }))
  return {
    tab: tabOf('stab', TABS),
    id: p.id,
    running: !!j,
    bar,
    suite: U.stabSuite || 'rapid',
    runName: j
      ? suiteName(suiteOf(j))
      : '',
    suiteName: suites[U.stabSuite || 'rapid']?.name ?? 'Rapid',
    suiteItems,
    dots: tabDots('stab', TABS),
    state: stn
      ? (probs.length
          ? 'Stable with warnings'
          : 'Stable')
      : last && !last.ok
        ? 'Crashed'
        : 'Not tested',
    tone: stn && !probs.length
      ? 'ok' as const
      : 'warn' as const,
    sub: last
      ? `${G.fdate(last.t)} · ${suiteName(last.suite)} · ${last.mins} min${last.ok
        ? ` · ${last.hitches} hitches`
        : ''}${stn && probs.length
        ? ` · ${G.plural(probs.length, 'location')} with problems`
        : ''}`
      : '',
    tiles,
    bars: pl.map((x, i): BarItem => ({
      id: x.n,
      state: live < 0 || i < live
        ? undefined
        : i === live
          ? 'now'
          : 'todo',
      value: x.s,
      label: `${x.n}, ${x.s} seconds, ${x.h} hitches`,
      tip: `${x.n} · ${x.s} s · ${hitchText(x.h)}${x.issue
        ? ' · slow or warned'
        : ''} · click for its log`,
      /* a bar is only marked once this run measured it: what the last run found there says nothing about this one */
      tone: bad(x) && (live < 0 || i < live)
        ? 'warn'
        : undefined,
      selected: U.stabPick === x.n,
    })),
    pick: pk
      ? { n: pk.n, title: `${pk.n} · ${pk.s} s · ${hitchText(pk.h)}`, lines: pickLines }
      : null,
    count: pl.length,
    rows,
    log: shown.map(line),
    logQ: U.logQ ?? '',
    only,
    runsCount: p.stab.length,
    hist,
    vopts: versionOptions(p),
  }
})
</script>

<template>
  <UiPage v-if="v" id="stab">
    <template #bar>
      <UiPageBar
        icon="shield" title="Stability" :tab="v.tab"
        :tabs="[['o', 'Overview'], ['p', 'Locations', v.count], ['l', 'Log', undefined, v.dots.l], ['h', 'History', v.runsCount]]"
        @update:tab="act('ptab', `stab:${$event}`)"
      >
        <template #actions>
          <RunAct
            :job="`stab:${v.id}`" :running="v.running" :items="v.suiteItems" :title="`Run the ${v.suiteName} test`"
            menu-title="Choose Rapid or Extended" data-tour="stab-run" @run="act('stabRun', v.suite)"
          />
        </template>
      </UiPageBar>
    </template>

    <template v-if="v.tab === 'o'">
      <UiJobCard v-if="v.bar" kind="shield" :title="`${v.runName} stability test`" :bar="v.bar" />
      <UiStateHero v-else :icon="v.tone" :tone="v.tone" :title="v.state" :sub="v.sub" />
      <UiStatTiles :tiles="v.tiles" />
      <UiSection card>
        <UiBarChart :items="v.bars" label="Load time per location" caption @pick="act('stabPick', $event)" />
        <UiLog
          v-if="v.pick" short closable :title="v.pick.title" :lines="v.pick.lines"
          :label="`Log of ${v.pick.n}`" @close="act('stabPick', v.pick.n)"
        />
      </UiSection>
    </template>

    <template v-else-if="v.tab === 'p'">
      <UiColumns
        v-model="places" :parts="PLACES"
        :cols="{ name: { label: 'Location', sort: 'name' }, meta0: { label: 'Load', sort: 'time' }, meta1: { label: 'Hitches', sort: 'hitch' } }"
      />
      <UiRows>
        <UiRow v-for="x in v.rows" :key="x.n" :parts="PLACES" :name="x.n" :note="x.reg" :meta="[`${x.s} s`, `${x.h}`]">
          <template #lead><UiStatus :kind="x.issue ? 'warn' : 'ok'" /></template>
        </UiRow>
      </UiRows>
    </template>

    <template v-else-if="v.tab === 'l'">
      <UiLog
        search tall :lines="v.log" label="Full log" :q="v.logQ" :only="v.only"
        @update:q="inp('logQ', $event ?? '')" @update:only="act('logWarnOnly')"
      />
    </template>

    <RunHistory
      v-else :parts="RUNS" :cols="RUN_COLS" :rows="v.hist" :versions="v.vopts" by="t" noun="run"
      empty="No runs of this version."
    />
  </UiPage>
</template>
