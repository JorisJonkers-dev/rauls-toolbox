// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-mock
/* Which page is open, and the invented state of the three pages that are a design only. No job answers Benchmarks, Stability or Side by
   side yet, so they show a profile without a single run, and their buttons do nothing. Nothing in it comes from the game or a mod. */
import type { Legacy, Profile, Version } from './legacy'

const NOW = 1_800_000_000_000
const HOUR = 3_600_000

const V1: Version = { id: 'v1', t: NOW - 72 * HOUR, name: 'First setup' }
const V2: Version = { id: 'v2', t: NOW - 6 * HOUR }

function profile(): Profile {
  return {
    id: 'demo',
    name: 'Demo profile',
    cur: 'v2',
    mods: [
      { on: true },
    ],
    versions: [V1, V2],
    bench: [],
    stab: [],
    events: [],
    pics: [],
  }
}

/* the sidebar: the pages that the Vue side draws */
const NAV: Legacy['NAV'] = [
  [
    'Play',
    [
      ['home', 'Home', 'home'],
    ],
  ],
  [
    'Mods',
    [
      ['mods', 'Installed', 'mods'],
      ['colls', 'Collections', 'box'],
      ['load', 'Load order', 'load'],
      ['vers', 'Versions', 'clock'],
      ['backups', 'Backups and saves', 'drive'],
    ],
  ],
  [
    'Tune',
    [
      ['game', 'Game settings', 'sliders'],
      ['pics', 'Side by side', 'camera'],
      ['far', 'Distant land', 'lod'],
    ],
  ],
  [
    'Check',
    [
      ['bench', 'Benchmarks', 'bolt'],
      ['stab', 'Stability', 'shield'],
      ['doctor', 'Doctor', 'doctor'],
    ],
  ],
  [
    'Raul',
    [
      ['tools', 'Add-ons and tools', 'dl'],
      ['commands', 'Commands', 'term'],
      ['system', 'System', 'info'],
      ['settings', 'Settings', 'settings'],
    ],
  ],
]

function nop(): void {}

/* the state, built fresh for each page load */
export function createMock(): Legacy {
  const p = profile()
  const mock: Legacy = {
    NAV,
    U: {
      page: 'home',
      pan: { x: 0, y: 0 },
      zoom: 1,
    },
    HIST: { back: [], fwd: [] },
    A: {
      nav: (page) => {
        if (page === mock.U.page) return
        mock.HIST.back.push(mock.U.page)
        mock.HIST.fwd = []
        show(page)
      },
      histBack: () => step(mock.HIST.back, mock.HIST.fwd),
      histFwd: () => step(mock.HIST.fwd, mock.HIST.back),
    },
    S: { g: {} },
    P: () => p,
    J: {},
    NOTES: () => [],
    render: nop,
    jobEta: () => ({ el: 0, left: null }),
    plural: (n, word) => `${n} ${word}${n === 1
      ? ''
      : 's'}`,
    plain: (s) => s,
    fdate: () => 'Today',
    vName: (v) => v.name ?? v.id,
    BENCH_ROUTES: [],
    bsCfg: () => ({ custom: false }),
    bsDesc: () => '',
    bsChanges: () => [],
    GS_FIELDS: [],
    gsVal: (_p, f) => f.def,
    gsSaved: () => ({}),
    gsSizes: () => [],
    PLACES: [],
    STAB_SUITES: {},
    stabPlaces: () => [],
    testLog: () => [],
    stableNow: () => false,
    testParts: (pr) => ({
      A: { pr, v: V1 },
      B: { pr, v: V2 },
      curPlace: ['demo-place', 'Demo place', 'Demo region'],
      allPlaces: [
        ['demo-place', 'Demo place', 'Demo region'],
      ],
      jpix: null,
    }),
    ttwActive: () => false,
  }
  function show(page: string): void {
    mock.U.page = page
    mock.U.scrollTop = true
  }
  /* one page back or forward: the open one goes to the other side */
  function step(from: string[], to: string[]): void {
    const page = from.pop()
    if (page === undefined) return
    to.push(mock.U.page)
    show(page)
  }
  return mock
}
