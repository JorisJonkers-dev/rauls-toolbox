// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-mock
/* The mock state of the front end: plain data made up for the demo, one profile of invented mods, one collection and a
   finished setup. It is new code, not a port: it answers the reads the components make, and nothing in it comes from the
   game or a mod. A screen stops reading it when its jobs exist (see made-up.ts), so every value here is a plain value a
   job could return. The actions in A are the few the demo clicks through; the others do nothing yet. */
import type { CollMod, Group, Legacy, ModList, Profile, Version } from './legacy'

const NOW = 1_800_000_000_000
const HOUR = 3_600_000

/* the profile: the Profile shape of legacy.ts, plus the lists the test pages read (stab, events) */
type MockProfile = Profile & { stab: never[]; events: { t: number; label: string }[] }
const V1: Version = {
  id: 'v1',
  t: NOW - 72 * HOUR,
  name: 'First setup',
  snap: {
    mods: [
      { id: 'weather', on: true },
    ],
  },
}
const V2: Version = {
  id: 'v2',
  t: NOW - 6 * HOUR,
  snap: {
    mods: [
      { id: 'weather', on: true },
      { id: 'textures', on: true },
    ],
  },
}

function profile(): MockProfile {
  return {
    id: 'demo',
    name: 'Demo profile',
    pending: null,
    plugins: [
      { f: 'demo-base.plug', on: true, lock: true },
      { f: 'demo-weather.plug', on: true },
      { f: 'demo-textures.plug', on: true },
      { f: 'demo-patch.plug', on: false },
    ],
    dismissed: [],
    mods: [
      {
        id: 'weather',
        on: true,
        g: 'visuals',
        at: NOW - 48 * HOUR,
        ver: '1.2',
        opts: ['Soft clouds'],
      },
      {
        id: 'textures',
        on: true,
        g: 'visuals',
        at: NOW - 30 * HOUR,
        ver: '2.0',
      },
      {
        id: 'hud',
        on: true,
        g: 'interface',
        at: NOW - 12 * HOUR,
        ver: '0.9',
      },
      {
        id: 'quests',
        on: false,
        g: 'gameplay',
        at: NOW - 6 * HOUR,
        ver: '3.4',
      },
    ],
    groups: [
      { id: 'visuals', name: 'Looks', open: true },
      { id: 'interface', name: 'Interface', open: true },
      { id: 'gameplay', name: 'Gameplay', open: false },
    ] satisfies Group[],
    versions: [V1, V2],
    cur: 'v2',
    bench: [],
    stab: [],
    events: [
      { t: NOW - 3 * HOUR, label: 'Played for 42 minutes' },
    ],
    pics: [],
    far: {
      q: 'balanced',
      fine: {
        tex: 2,
        dist: 3,
        trees: 'Medium',
        plants: true,
      },
      built: {
        t: NOW - 24 * HOUR,
        size: 1.4,
        q: 'balanced',
        n: 120,
      },
    },
    ttwOn: false,
  }
}

function collection(): ModList {
  const mods: CollMod[] = [
    {
      id: 'c1',
      name: 'Demo Weather Pack',
      pos: 0,
      g: 'visuals',
      on: true,
      src: 'nexus',
      size: 120,
    },
    {
      id: 'c2',
      name: 'Demo Texture Set',
      pos: 1,
      g: 'visuals',
      on: true,
      src: 'manual',
      size: 540,
    },
    {
      id: 'c3',
      name: 'Demo Interface Tweaks',
      pos: 2,
      g: 'interface',
      on: false,
      src: 'bundled',
      size: 4,
    },
  ]
  return {
    id: 'demo-list',
    name: 'Demo collection',
    desc: 'Made-up mods for the demo',
    groups: [
      { id: 'visuals', title: 'Looks' },
      { id: 'interface', title: 'Interface' },
    ],
    mods,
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
      ['colls', 'Collections', 'list'],
      ['load', 'Load order', 'sort'],
      ['vers', 'Versions', 'history'],
    ],
  ],
  [
    'Tune',
    [
      ['game', 'Game settings', 'sliders'],
      ['pics', 'Side by side', 'image'],
      ['far', 'Distant land', 'terrain'],
    ],
  ],
  [
    'Check',
    [
      ['bench', 'Benchmarks', 'gauge'],
      ['stab', 'Stability', 'pulse'],
      ['doctor', 'Doctor', 'stethoscope'],
    ],
  ],
  [
    'Raul',
    [
      ['commands', 'Commands', 'term'],
      ['system', 'System', 'info'],
      ['settings', 'Settings', 'gear'],
    ],
  ],
]

function nop(): void {}

const doneSetup = {
  done: true,
  step: 0,
  game: { path: 'Demo folder', ok: true },
  engine: true,
  fo3: null,
  ttw: 'skipped' as const,
  prof: 'demo',
  mo2: null,
  store: { path: 'Demo store', free: 120 },
  far: 'built' as const,
  q: 'balanced' as const,
}

/* the mock state, built fresh for each page load */
export function createMock(): Legacy {
  const p = profile()
  const list = collection()
  const mock: Legacy = {
    S: {
      g: {
        lodUnderstood: true,
        hc: false,
        motion: true,
        big: false,
        gamePath: 'Demo folder',
        gameOk: true,
        storePath: 'Demo store',
        storeFree: 120,
        ttwInstalled: false,
        autoCheck: true,
        engChan: 'stable',
        scen: {
          game: true,
          fo3: false,
          disk: true,
          ttwFile: false,
          dev: false,
          docSample: false,
          runSample: false,
        },
        engine: '0.23.0',
        engPrev: null,
        tbVer: '0.23.0',
        tbPrev: null,
        mlAt: NOW - HOUR,
        sessions: [
          { t: NOW - 3 * HOUR, mins: 42, pid: 'demo' },
        ],
      },
      wiz: doneSetup,
    },
    U: {
      page: 'home',
      focus: null,
      chSel: 0,
      chStep: 0,
      chEdit: {},
      chChecked: false,
      rlRun: '',
      q: '',
      filt: 'all',
      open: {},
      secs: {},
      menu: null,
      undo: {},
      pan: { x: 0, y: 0 },
      zoom: 1,
    },
    J: {},
    UT: { found: false, path: '', watch: false },
    NX: {},
    driveSize: () => 120,
    FOLDERS: {},
    commit: nop,
    toast: nop,
    A: {
      nav: (arg) => {
        mock.U.page = arg
      },
      dlgClose: () => {
        mock.U.dlg = null
      },
    },
    IN: {},
    NAV,
    NOTES: () => [],
    runningJobs: () => [],
    HIST: { back: [], fwd: [] },
    histTrack: nop,
    P: () => p,
    hm: (mins) => `${Math.floor(mins / 60)}:${String(mins % 60).padStart(2, '0')}`,
    sinceMins: () => 0,
    wizSteps: () => [
      ['Game', 1],
      ['Storage', 2],
      ['Engine', 3],
      ['Extras', 4],
      ['Profile', 5],
      ['Mods', 6],
      ['LOD', 7],
      ['Done', 8],
    ],
    render: nop,
    placeBars: nop,
    pageTitle: () => 'Home',
    palModel: () => ({ q: '', i: 0, items: [] }),
    menuModel: () => ({
      id: '',
      anchor: '',
      alignLeft: false,
      scroll: false,
      label: '',
      items: [],
    }),
    confirmModel: () => ({
      title: 'Demo',
      text: 'A demo dialog.',
      more: [],
      ok: 'OK',
      danger: false,
      act: 'dlgClose',
      arg: '',
      cancel: 'Cancel',
      cancelAct: 'dlgClose',
      cancelArg: '',
    }),
    changesModel: () => ({
      step: 'list',
      name: p.name,
      err: '',
      profile: p.name,
      version: p.cur,
      groups: [],
    }),
    noticeModel: () => ({
      title: 'Notice',
      text: '',
      copy: '',
      acts: [],
    }),
    mdwDlgModel: () => null,
    mlCatalogModel: () => ({ intro: '', bundled: [], other: [] }),
    nxKeyModel: () => ({
      work: '',
      done: false,
      draft: '',
      close: 'Close',
      result: null,
    }),
    nxcModel: () => ({ step: 'link', link: '', err: '' }),
    mlExportModel: () => ({ step: 'pick' }),
    mlImportModel: () => ({ step: 'pick' }),
    mo2Model: () => ({ step: 'pick' }),
    bundleModel: () => ({ step: 'pick' }),
    nxDlKeyModel: () => ({ draft: '' }),
    mlInstallModel: () => ({
      title: list.name,
      cur: list.id,
      kv: [],
      opts: null,
    }),
    scenModel: () => [
      {
        id: 'demo',
        title: 'Demo situation',
        desc: 'A made-up test situation',
        on: false,
      },
    ],
    mlRemoveModel: () => ({ title: list.name, list: list.id }),
    installModel: () => ({ step: 'pick' }),
    mlAskModel: () => ({ step: 'pick' }),
    zoomModel: () => null,
    techModel: () => [
      ['Engine', '0.23.0', 0],
      ['Toolbox', '0.23.0', 0],
    ],
    CHANGED: [],
    SHORTCUTS: [
      ['Ctrl+K', 'Palette'],
    ],
    toastModel: () => ({ jobs: [], toasts: [] }),
    gameOk: () => true,
    SEED: [],
    mlBeautiful: () => ({ mods: [] }),
    storeLow: () => false,
    nxState: () => ({ check: null }),
    wizListOf: () => null,
    wizTargetOf: () => null,
    mlCounts: (L) => ({
      present: 0,
      ready: 0,
      missing: 0,
      built: 0,
      off: 0,
      failed: 0,
      asks: 0,
      all: L.mods.length,
      st: new Map(),
    }),
    mlNeedsTtw: () => false,
    mlRun: () => null,
    mdwIds: () => [],
    nxPremium: () => false,
    wizModsLeft: () => 0,
    wizModsOpen: () => false,
    QUAL: {
      performance: [
        'Performance',
        1.4,
        20,
        'Fewer and smaller distant objects',
      ],
      balanced: ['Balanced', 2.8, 45, 'The default'],
      high: [
        'High',
        5.6,
        90,
        'More detail at a distance',
      ],
    },
    wizAutoList: () => [],
    wizGetModel: () => null,
    UM: {
      mw: {},
      open: null,
      q: '',
      filt: 'all',
      tab: 'list',
      showOff: false,
      g: {},
      gf: {},
      wait: {},
      row: {},
    },
    mlAll: () => [list],
    mlGet: (id) => (id === list.id
      ? list
      : undefined),
    mlGk: (L, gid) => L.groups.find((g) => g.id === gid)?.title ?? gid,
    mlSz: (mb) => (mb >= 1024
      ? `${(mb / 1024).toFixed(1)} GB`
      : `${mb} MB`),
    mlTotal: (L) => L.mods.reduce((n, m) => n + (m.size ?? 0), 0),
    mlWhere: () => undefined,
    mlProfMod: () => undefined,
    mlCollOn: () => false,
    mlStatus: () => ['ready', 'Ready'],
    mlDlIds: () => [],
    mlRec: () => ({}),
    MLS: () => ({
      mine: [list],
      dl: {},
    }),
    CH_MODS: [],
    hash: (s) => s.length,
    sampleRun: () => ({
      list: list.id,
      state: 'done',
      i: 0,
      queue: [],
      stage: '',
      done: {},
    }),
    chState: () => ['ok', 'check', 'ok', 'Ready'],
    nxHas: () => false,
    nxEnv: () => false,
    nxKept: () => ['', ''],
    fbGet: () => ({}),
    fbSet: nop,
    plural: (n, word) => `${n} ${word}${n === 1
      ? ''
      : 's'}`,
    stabPlaces: () => [],
    testLog: () => [],
    STAB_SUITES: {},
    PLACES: [
      [
        'demo-place',
        'Demo place',
        'Demo region',
        'town',
      ],
    ],
    BENCH_ROUTES: [
      [
        'Demo route',
        [
          [0, 0],
          [1, 1],
        ],
      ],
    ],
    bsCfg: () => ({ custom: false }),
    bsDesc: () => 'Demo settings',
    bsChanges: () => [],
    homeChecks: () => [],
    homeRows: () => [],
    shortRow: (c) => c,
    ROWNAV: {},
    dayLabel: () => 'Today',
    prof: (id) => ({
      name: id === p.id
        ? p.name
        : id,
    }),
    ttwFileOk: () => false,
    isDev: () => false,
    updAvail: () => false,
    engUpd: () => false,
    engNw: () => '0.23.0',
    parts: () => [],
    TB: () => ({
      id: 'tb',
      n: 'Toolbox',
      role: 'app',
      icon: 'app',
      cur: '0.23.0',
      nw: '0.23.0',
      v: [],
    }),
    vcmp: (a, b) => (a === b
      ? 0
      : a < b
        ? -1
        : 1),
    ago: () => '2 hours ago',
    tbNow: () => '0.23.0',
    tbShown: (v) => v,
    engShown: (v) => v,
    DEV_WHY: '',
    jobEta: () => ({ el: 0, left: null }),
    BASE: [],
    CAT: {},
    pinfo: (f) => ({
      f,
      mod: null,
      rank: 0,
      masters: [],
      note: '',
    }),
    visPlugins: (pr) => pr.plugins,
    allActiveFiles: (pr) => pr.plugins.filter((x) => x.on).map((x) => x.f),
    missingMasters: () => [],
    outOfOrder: () => 0,
    sortMoves: (pr) => ({
      moves: [],
      sorted: pr.plugins.map((x) => x.f),
    }),
    ttwActive: () => false,
    ttwFiles: () => [],
    stableNow: () => true,
    lastStable: () => null,
    sig: (pr) => pr.id,
    gx: (x) => x,
    gy: (y) => y,
    GS_FIELDS: [],
    GS_FILES: [],
    GS_GROUPS: {},
    GS_GAMES: [
      ['demo', 'Demo game', 0],
    ],
    GS_MODINIS: [],
    gsVal: (_pr, f) => f.def,
    gsSaved: () => ({}),
    gsRaw: () => undefined,
    gsPreset: () => 'Balanced',
    gsSizes: () => ['1920 × 1080'],
    gsSens: () => ({
      game: 'Demo',
      sens: '1.0',
      dpi: '800',
      applied: null,
    }),
    gsMatch: () => null,
    gsFile: () => [],
    gsModFiles: () => [],
    modsInOrder: (pr) => pr.mods,
    modMatches: (m, q) => q === '' || m.id.includes(q),
    modAttention: () => '',
    BUILTIN: [],
    CONFLICTS: [],
    genState: () => null,
    ftime: () => '12:00',
    GB: (x) => `${x.toFixed(1)} GB`,
    vName: (v) => v.name ?? v.id,
    vLabel: () => 'Version',
    vStatus: () => 'untested',
    vSize: () => 0,
    vShare: () => '',
    farState: () => 'built',
    lodTypes: () => [],
    lodSrc: () => 'Demo',
    lodLeftOut: () => [],
    lodRestorable: () => [],
    lodWarnText: () => '',
    ADV_FREE: [],
    ADV_LOCKED: [],
    advVal: () => '',
    advChanged: () => false,
    testParts: (pr) => ({
      A: { pr, v: V1 },
      B: { pr, v: V2 },
      curPlace: ['demo-place', 'Demo place', 'Demo region'],
      allPlaces: [
        ['demo-place', 'Demo place', 'Demo region'],
      ],
      jpix: null,
    }),
    fdate: () => 'Today',
    plain: (s) => s,
  }
  return mock
}
