import type { RunItem } from './ui/UiDownloadRun.vue'
// SPDX-License-Identifier: GPL-3.0-only
/* The state the components read: the shapes of the state and the models of the demo, typed here. The mock of mock.ts provides
   them, and the service interface that replaces it (Task #63) must return the same shapes. Only what is used is typed here. */
export interface MenuItem { title?: string | undefined; head?: string; label?: string; note?: string; icon?: string; act?: string; arg?: string; dis?: boolean | number; cur?: boolean; danger?: number; sep?: number }
/* the open menu: what it is for, the data-k of its trigger, which edge it lines up with, and its items */
interface MenuModel { id: string; anchor: string; alignLeft: boolean; scroll: boolean; label: string; items: MenuItem[] }
interface GameSettings {
  lodUnderstood?: boolean
  hc?: boolean
  motion?: boolean
  big?: boolean
  gamePath?: string
  gameOk?: boolean
  fo3Path?: string
  storePath?: string
  storeFree?: number
  ttwInstalled?: boolean
  autoCheck?: boolean
  engChan?: string
  scen: { game?: boolean; fo3?: boolean; disk?: boolean; ttwFile?: boolean; dev?: boolean; docSample?: boolean; runSample?: boolean }
  ttwFile?: string
  ttwVer?: string
  lastCheck?: number
  engine: string
  engPrev?: string | null
  tbVer: string
  tbPrev?: string | null
  mlNew?: boolean
  mlAt: number
  sessions: Session[]
  /* the game window of a benchmark: head, min or full */
  benchWin?: string
  docRun?: number | null
  ttwUpdate?: boolean
}
/* a finding of the Mod Organizer 2 import: how bad, what it is about, what it says, and its code */
export interface Mo2Find { sev: string; name: string; text: string; code: string }
/* the open dialog; folder: the folder picker for kind, sel the chosen row, scan when the drive scan ends */
interface Dialog {
  t: string
  kind?: string
  sel?: number | null
  scan?: number
  /* a name dialog: its title, the text typed, the error, the button, the sentence under the field; collOn: the list and how */
  title?: string
  v?: string
  err?: string
  ok?: string
  label?: string
  extra?: string
  id?: string
  mode?: string
  list?: string
  k?: string
  step?: string
}
/* a confirm dialog as data; more: a sentence ({ p, muted }) or a list ({ rows, scroll, label }) under the text */
type ConfirmMore = { p: string; muted?: boolean } | { rows: { name: string; sub?: string; tag?: [label: string, tone: string]; note?: string }[]; scroll?: boolean; label?: string }
interface ConfirmModel { title: string; text: string; more: ConfirmMore[]; ok: string; danger: boolean; act: string; arg: string; cancel: string; cancelAct: string; cancelArg: string }
/* one page of install options: the picture, and the options with their action argument */
export interface FomodModel {
  title: string
  line: string
  group: string
  kind: 'one' | 'many'
  act: string
  pic: { kind: string; q: 'performance' | 'balanced' | 'high'; trees: boolean; look: boolean; seed: string; label: string }
  last: boolean
  first: boolean
  ask: boolean
  opts: { id: string; label: string; text: string; on: boolean; arg: string; tag: string; lock: boolean; note: string }[]
}
interface UiState {
  page: string
  dlg?: Dialog | null
  wEngErr?: boolean
  quit?: boolean
  focus: string | null
  scrollTop?: boolean
  /* Installer choices: the installer shown, its step, what the person changed, whether they were checked */
  chSel: number
  chStep: number
  chEdit: Record<string, Record<string, boolean | undefined> | undefined>
  chChecked: boolean
  rlRun: string
  /* Installed: the search, the filter and the open rows */
  q: string
  filt: string
  open: Record<string, boolean | undefined>
  secs: Record<string, boolean | undefined>
  ptab?: Record<string, string | undefined>
  menu: { anchor: string; id: string } | null
  pal?: { q: string; i: number } | null
  /* the test situations panel (Ctrl+Shift+D) is open */
  scen?: boolean
  run?: { start: number; pid: string } | null
  play?: { state: string; i?: number; list?: HomeCheck[]; why?: string; stopAt?: number } | null
  gsDraft?: unknown
  vbarGone?: string | null
  pactItems?: MenuItem[]
  updErr?: boolean
  engErr?: boolean
  justUpdated?: boolean
  vopen?: string | null
  doc?: unknown
  gadv?: boolean
  lq?: string
  lfilt?: string
  sortPrev?: SortPreview | null
  drag?: Drag | null
  undo: Record<string, { label: string }[] | undefined>
  iniFile?: string
  iniQ?: string
  hl?: string | null
  ttwFlow?: { step: number } | null
  stabPick?: string | null
  stabSuite?: string
  logQ?: string
  logWarnOnly?: boolean
  /* the paging of each list: page from 0 and rows per page */
  pg?: Record<string, { p: number; n: number } | undefined>
  /* Side by side: one or two pictures, the world and the place shown, the zoom and pan, and why pictures could not be taken */
  picMode?: string
  picWorld?: string
  picPlace?: string
  pan: { x: number; y: number }
  zoom: number
  picsWhy?: string
  picsFail?: { place: string; why: string; log: string } | null
  picsLogOpen?: boolean
}
/* one check of the Home page and of the check before play: st is ok, warn, fail, info, off, run or wait; fix is a button
   (label, action, argument); go the page a failed check opens when it is not the usual one */
export interface HomeCheck { id: string; n: string; st: string; t: string; why?: string; fix?: [label: string, act: string, arg: string]; chip?: string; go?: string }
/* one session of the game: when it began, how long it lasted, and its profile */
interface Session { t: number; mins: number; pid: string }
/* one part of the System page: the Toolbox or the engine, with the releases it knows */
export interface Part { id: string; n: string; role: string; icon: string; cur: string; nw: string; v: [version: string, date: string, lines: [kind: 'feat' | 'fix', text: string][]][] }
/* a running legacy job: progress 0 to 1, its start, the estimate of its total length */
export interface Job { p: number; start: number; tot?: number | null }
/* a mod of a collection; src is nexus, url, manual, file, bundled, tool, generated or addon */
export interface CollMod {
  id: string
  name: string
  pos: number
  g?: string
  on: boolean
  why?: string
  src: string
  url?: string
  size?: number
  file?: string
  how?: string
  ver?: string
}
export interface ModList {
  id: string
  name: string
  desc?: string
  ttw?: boolean
  bundled?: boolean
  groups: { id: string; title: string }[]
  mods: CollMod[]
  nexus?: { rev: number; latest: number }
}
/* where each mod of a collection stands: present, ready, failed, asks, missing, built or off */
export interface CollCounts {
  present: number
  ready: number
  missing: number
  built: number
  off: number
  failed: number
  asks: number
  all: number
  st: Map<string, string>
}
/* the install run of a collection */
export interface InstallRun {
  list: string
  state: 'running' | 'stopped' | 'error' | 'done'
  i: number
  queue: string[]
  stage: string
  stopping?: boolean
  reason?: string
  err?: { kind: string; mod?: string; need?: string; free?: string } | null
  done: Record<string, string | undefined>
  fail?: Record<string, string | undefined>
  sort?: string
  t0?: number
  /* the job of the card: its start and progress, which the time estimate reads */
  pb?: Job
  /* a finished run: when, how many minutes, and whether it is the sample of the scenario */
  t?: number
  mins?: number
  sample?: number
}
/* the Nexus download run of a collection */
export interface DownloadRun {
  list: string
  queue: string[]
  i: number
  p: number
  stage: string
  state: 'running' | 'paused' | 'limit' | 'stopped' | 'error' | 'done'
  stopping?: boolean
  cancelled?: boolean
  reason?: string
  until?: number
  err?: { kind: string }
  t0?: number
  pb?: Job
}
/* the manual download model of one collection */
interface ManualWizard {
  ids: string[]
  st: Record<string, string | undefined>
  wrong: Record<string, string | undefined>
  i: number
  step: string
  folder: number
  inline?: boolean
}
/* an installer of the collection: its steps hold groups of options */
interface ChOption { id: string; n: string; on?: number; lock?: number; src?: string; why?: string; bad?: number }
interface ChGroup { t: string; kind: 'one' | 'many'; o: ChOption[] }
interface ChMod { id: string; n: string; ask?: number; steps: { t: string; g: ChGroup[] }[] }
interface NexusState { check?: string | null; user?: string; left?: { h: number; d: number }; run?: DownloadRun | null }
/* the Install from Nexus run: download, install, sort the load order, build the LOD */
interface CollAdd { list: string; pid: string; stage: string; p: number; state: 'running' | 'hand' | 'paused' | 'done'; all: boolean; update: boolean }
/* the Setup wizard's state; store: the storage folder and the free room on its drive (GB) */
interface WizState {
  done: boolean
  step: number
  game?: { path: string | null; ok: boolean } | null
  engine?: boolean
  fo3?: { path: string | null; ok: boolean } | null
  ttw?: 'added' | 'skipped' | null
  prof?: string | null
  mo2?: { profile: string; mods: number; enabled: number } | null
  store?: { path: string; free: number } | null
  far?: 'built' | 'later' | null
  q?: 'performance' | 'balanced' | 'high'
}
/* a plugin of a profile's load order */
export interface Plugin { f: string; on: boolean; lock?: boolean }
export interface Profile {
  id: string
  name: string
  pending?: string | null
  plugins: Plugin[]
  dismissed: string[]
  mods: Mod[]
  groups: Group[]
  ttwParts?: Record<string, boolean | undefined>
  versions: Version[]
  cur: string
  bench: { vid: string; avg: number }[]
  pics: { id: string; vid: string; q: 'performance' | 'balanced' | 'high'; trees: boolean; look: number }[]
  far: FarState
  ttwOn?: boolean
}
/* a mod of a profile: its group, when it was installed and the options it was installed with */
export interface Mod { id: string; on: boolean; g: string; at: number; ver?: string; opts?: string[] }
export interface Group { id: string; name: string; open?: boolean }
/* a mod of the catalogue: its plugins are [file, rank, masters, note] */
interface CatMod {
  name: string
  ver?: string
  kind?: string
  size?: number
  plugins?: [file: string, rank: number, masters: string[], note: string][]
  what?: string
  addon?: boolean
}
/* the LOD of a profile: its quality, the fine-tune values, what was built, the advanced settings and the restore point */
export interface FarFine { tex: number; dist: number; trees: string; plants: boolean }
interface FarBuilt { t: number; size: number; q: string; n: number }
interface FarState { genOff?: boolean; q: string; fine: FarFine | null; built: FarBuilt | null; adv?: Record<string, string | boolean | undefined>; rp?: unknown }
/* an advanced LOD setting: id, label, help, kind, default and a default text */
export type AdvSetting = [id: string, label: string, help: string, kind: 'sw' | 'num' | 'names', def?: boolean | null, defText?: string]
/* one kind of LOD in the build: how many of it are made, and what is missing */
interface LodType { k: string; n: string; sub: string; tot: number; unit: string; done: number; state: 'none' | 'run' | 'queued' | 'done' | 'part'; miss: [number, string, string, string[]] | null; p: number }
/* a saved version of a profile: its snapshot of the mods */
export interface Version { id: string; t: number; name?: string; snap: { mods: { id: string; on: boolean }[] } }
/* the sorting preview of Load order: the files in the order Sort would put them, and what moves (positive: up) */
interface SortPreview { pid: string; sorted: string[]; moves: [file: string, by: number][] }
/* the drag of a row in progress */
export interface Drag {
  kind: string
  id: string
  x: number
  y: number
  moved: boolean
  to?: number | null
  /* a mod: the group it would land in and its place there */
  toG?: string
  toI?: number
}
/* Game settings: one option with its control and the INI keys it writes */
export interface GsField {
  id: string
  card: string
  label: string
  type: 'select' | 'seg' | 'sw' | 'range' | 'sel'
  def: string | number | boolean
  opts?: string[]
  help?: string
  locked?: boolean
  pending?: boolean
  test?: boolean
  min?: number
  max?: number
  step?: number
  unit?: string
  names?: string[]
  keys: [file: string, section: string, key: string][]
}
/* a line of an INI file: set by an option (ui), edited as text (ini), a line with no option (raw), or a mod's (mod) */
export interface GsLine { sec: string; key: string; val: string; own: 'ui' | 'ini' | 'raw' | 'mod'; f?: GsField | undefined; id?: string }
/* a location of a stability test: its load time (s), its hitches, and whether the log warns about it */
interface StabPlace { n: string; reg: string; s: number; h: number; issue: boolean }
/* a line of the stability log: k is info, warn or err */
interface StabLine { k: 'info' | 'warn' | 'err'; tm: string; t: string; d: string }
export interface Legacy {
  S: { g: GameSettings; wiz: WizState }
  U: UiState
  J: Record<string, unknown>
  /* the TTW installer file: found, where, and whether Downloads is being watched for it */
  UT: { found: boolean; path: string; watch: boolean }
  NX: { phase?: string | null; replacing?: boolean; draft?: string }
  driveSize: (path: string) => number
  FOLDERS: Record<string, [name: string, path: string, ok: boolean, free?: number][]>
  commit: () => void
  toast: (text: string) => void
  A: Record<string, ((arg: string) => void) | undefined>
  IN: Record<string, ((value: string, el: HTMLElement) => void) | undefined>
  NAV: [string, [string, string, string][]][]
  NOTES: () => { nav: string; sev: 'warn' | 'err'; text: string; tab?: string }[]
  runningJobs: () => { nav: string }[]
  HIST: { back: unknown[]; fwd: unknown[] }
  histTrack: () => void
  P: () => Profile | undefined
  hm: (mins: number) => string
  sinceMins: (t: number) => number
  wizSteps: () => [string, number][]
  render: () => void
  placeBars: () => void
  pageTitle: () => string
  palModel: () => { q: string; i: number; items: { icon: string; label: string; kind: string }[] }
  menuModel: () => MenuModel
  confirmModel: (d: Dialog) => ConfirmModel
  changesModel: (d: Dialog) => {
    step: string
    name: string
    err: string
    profile: string
    version: string
    groups: { kind: string; open: boolean; lines: { name: string; from?: string; to: string; undo?: string }[] }[]
  }
  noticeModel: (d: Dialog) => { title: string; text: string; copy: string; acts: { label: string; k: 'primary' | 'sec' | 'ghost' | 'danger'; icon: string; act: string; arg: string; key: string }[] }
  mdwDlgModel: (d: Dialog) => {
    title: string
    step: string
    run: { folder: string; title: string; all: boolean; skipped: number; done: number; total: number; right: string; items: RunItem[] } | null
    batch: { n: number; todo: number } | null
    summary: { icon: string; q: string; sub: string } | null
    back: boolean
    next: { label: string; k: 'primary' | 'sec'; icon: string; act: string; dis: boolean }
  } | null
  mlCatalogModel: () => {
    intro: string
    bundled: { id: string; icon: string; title: string; desc: string; meta: string; done: boolean }[]
    other: { id: string; icon: string; title: string; desc: string; meta: string; label: string; verb: string; btnIcon: string; act: string }[]
  }
  nxKeyModel: () => {
    work: string
    done: boolean
    draft: string
    close: string
    result: { kind: 'ok' | 'err' | 'warn' | 'info'; icon: string; text: string; details: string } | null
  }
  nxcModel: (d: Dialog) => {
    step: string
    link: string
    err: string
    name?: string
    pname?: string
    mode?: string
    nameVal?: string
    nerr?: string
    kv?: [string, string][]
    need?: { text: string; details: string } | null
    ok?: boolean
  }
  mlExportModel: (d: Dialog) => {
    step: string
    title?: string
    n?: number
    name?: string
    target?: string
    path?: string
    file?: string
    details?: string
    byhand?: string
  }
  mlImportModel: (d: Dialog) => {
    step: string
    sel?: number | null
    over?: boolean
    files?: { id: string; title: string; sub: string }[]
    file?: string
    title?: string
    why?: string
    rules?: { who: string; msg: string }[]
    desc?: string
    kv?: [string, string][]
    need?: { text: string; details: string } | null
    dup?: { text: string; details: string; opts: [string, string][]; cur: string } | null
  }
  mo2Model: (d: Dialog) => {
    step: string
    dirs?: { id: string; key: string; title: string; sub: string }[]
    sel?: string
    profiles?: string[]
    prof?: string
    copy?: boolean
    err?: string
    stage?: string
    line?: string
    job?: Job
    finds?: Mo2Find[]
    title?: string
    text?: string
    details?: string
    left?: Mo2Find[]
  }
  bundleModel: (d: Dialog) => { step: string; hide?: boolean; file?: string; details?: string }
  nxDlKeyModel: () => { draft: string }
  mlInstallModel: (d: Dialog) => { title: string; cur: string; kv: [string, string][]; opts: [string, string, string][] | null }
  scenModel: () => { id: string; title: string; desc: string; on: boolean }[]
  mlRemoveModel: (d: Dialog) => { title: string; list: string }
  installModel: (d: Dialog) => {
    step: string
    sel?: number | null
    items?: { id: string; title: string; sub: string; meta: string; dis: boolean }[]
    fomod?: FomodModel
    title?: string
    group?: string
    groups?: { id: string; name: string }[]
    kv?: [string, string | string[], number?][]
    warn?: { text: string; details: string } | null
    job?: boolean
    file?: string
  }
  mlAskModel: (d: Dialog) => {
    step: string
    fomod?: FomodModel
    title?: string
    line?: string
    msg?: string
    use?: string
    stale?: string
    lines?: { name: string; sub: string; lock: string; tag: [label: string, tone: string] | null }[]
  }
  zoomModel: () => { kind: string; q: 'performance' | 'balanced' | 'high'; trees: boolean; look: boolean; seed: string; label: string } | null
  techModel: () => [label: string, value: string, mono: number][]
  CHANGED: [title: string, text: string, go: () => void][]
  SHORTCUTS: [keys: string, what: string][]
  /* the toasts as data: the jobs running on other pages (key, label, icon, the button's text, its page, the text) and the notes */
  toastModel: () => {
    jobs: { key: string; label: string; icon: string; go: string; page: string; text: string }[]
    toasts: { id: string; text: string; undo: boolean; bad: boolean }[]
  }
  gameOk: () => boolean
  SEED: { id: string; name: string; blurb: string; on: string[]; ttw: boolean; stable: boolean }[]
  mlBeautiful: () => { mods: { on: boolean }[] }
  storeLow: () => boolean
  nxState: () => NexusState
  /* the Mods step: the list the profile installs, the profile it goes into, and where each mod stands */
  wizListOf: (w: WizState) => ModList | null
  wizTargetOf: (w: WizState) => unknown
  mlCounts: (L: ModList, p: unknown) => CollCounts
  mlNeedsTtw: (L: ModList, p: unknown) => boolean
  mlRun: () => InstallRun | null
  mdwIds: (L: ModList, kind: string) => unknown[]
  nxPremium: () => boolean
  wizModsLeft: () => number
  wizModsOpen: () => boolean
  /* LOD quality: label, GB, minutes, what it means */
  QUAL: Record<string, [label: string, gb: number, min: number, text: string]>
  wizAutoList: (L: ModList) => RunItem[]
  wizGetModel: (L: ModList) => { folder: string; title: string; all: boolean; skipped: number; done: number; total: number; right: string; items: RunItem[] } | null
  UM: {
    mw: Record<string, ManualWizard | undefined>
    open: string | null
    q: string
    filt: string
    tab: string
    showOff: boolean
    g: Record<string, boolean | undefined>
    gf: Record<string, boolean | undefined>
    wait: Record<string, string | undefined>
    row: Record<string, boolean | undefined>
  }
  /* Collections */
  mlAll: () => ModList[]
  mlGet: (id: string) => ModList | undefined
  mlGk: (L: ModList, gid: string) => string
  mlSz: (mb: number) => string
  mlTotal: (L: ModList) => number
  mlWhere: (m: CollMod) => [string, string] | undefined
  mlProfMod: (p: unknown, m: CollMod) => { on: boolean } | undefined
  mlCollOn: (L: ModList, p: unknown) => boolean | 'mixed' | null
  mlStatus: (L: ModList, p: unknown) => [string, string]
  mlDlIds: (L: ModList, scope: string) => string[]
  mlRec: (m: CollMod) => { stale?: string }
  MLS: () => { custom?: Record<string, unknown>; mine: ModList[]; add?: CollAdd | null; dl: Record<string, string | undefined> }
  CH_MODS: ChMod[]
  hash: (s: string) => number
  sampleRun: (L: ModList, c: CollCounts) => InstallRun
  chState: (m: ChMod) => [kind: string, icon: string, cls: string, text: string]
  nxHas: () => boolean
  nxEnv: () => boolean
  nxKept: () => [string, string]
  fbGet: (id: string, d?: { s?: string; d?: string }) => { s?: string; d?: string; q?: string; f?: string; x?: Record<string, string> }
  fbSet: (id: string, patch: Record<string, unknown>) => void
  /* Doctor: the checks as items by id, in groups; plural(2, 'problem') is '2 problems' */
  docItems: (p: unknown) => Record<string, { n: string; st: string; t?: string; fix?: [label: string, act: string, arg: string] }>
  DOC: [title: string, ids: string[]][]
  plural: (n: number, word: string) => string
  /* Stability: the places of the last run, the log lines of a run, the tested state, the two tests, a date and a version name */
  stabPlaces: (p: unknown) => StabPlace[]
  testLog: (p: unknown) => StabLine[]
  STAB_SUITES: Record<string, { name: string; places: number; mins: number; note: string }>
  PLACES: [id: string, name: string, region: string, kind: string][]
  /* Benchmarks: the routes walked, the settings of the benchmark, what a run ran with, and what changed between runs */
  BENCH_ROUTES: [name: string, points: [number, number][] | null, why?: string][]
  bsCfg: (p: unknown) => { custom: boolean }
  bsDesc: (set: unknown) => string
  bsChanges: (runs: unknown[]) => (string | null)[]
  /* Home: the checks shown, one check made short, the page each check opens, a day's name, a profile by id */
  homeChecks: (p: unknown) => HomeCheck[]
  homeRows: (p: unknown) => HomeCheck[]
  shortRow: (c: HomeCheck, p: unknown) => HomeCheck
  ROWNAV: Record<string, string | undefined>
  dayLabel: (t: number) => string
  prof: (id: string) => { name: string }
  ttwFileOk: () => boolean
  /* System */
  isDev: () => boolean
  updAvail: () => boolean
  engUpd: () => boolean
  engNw: () => string
  parts: () => Part[]
  TB: () => Part
  vcmp: (a: string, b: string) => number
  ago: (t: number) => string
  tbNow: () => string
  tbShown: (v: string) => string
  engShown: (v: string) => string
  DEV_WHY: string
  jobEta: (j: Job) => { el: number; left: number | null }
  /* Load order */
  BASE: string[]
  CAT: Record<string, CatMod | undefined>
  pinfo: (f: string) => { f: string; mod: string | null; rank: number; masters: string[]; note: string }
  visPlugins: (p: Profile) => Plugin[]
  allActiveFiles: (p: Profile) => string[]
  missingMasters: (p: Profile) => [file: string, master: string][]
  outOfOrder: (p: Profile) => number
  sortMoves: (p: Profile) => { moves: [string, number][]; sorted: string[] }
  ttwActive: (p: Profile) => boolean
  ttwFiles: (p: Profile) => string[]
  stableNow: (p: { id: string }) => boolean
  lastStable: (p: Profile) => unknown
  sig: (p: Profile) => string
  gx: (x: number) => number
  gy: (y: number) => number
  /* Game settings */
  GS_FIELDS: GsField[]
  GS_FILES: string[]
  GS_GROUPS: Record<string, [string, string[]][] | undefined>
  GS_GAMES: [id: string, name: string, deg: number][]
  GS_MODINIS: [id: string, file: string, lines: [section: string, key: string, value: string][]][]
  gsVal: (p: unknown, f: { id: string; def: string | number | boolean; type?: string }) => string | number | boolean
  /* the saved game settings by option id */
  gsSaved: () => Record<string, string | number | boolean | undefined>
  gsRaw: (p: unknown, f: GsField) => string[] | undefined
  gsPreset: (p: unknown) => string
  gsSizes: () => string[]
  gsSens: () => { game: string; sens: string; dpi: string; applied: string | null }
  gsMatch: () => { cm: number; val: number; clamped: boolean } | null
  gsFile: (p: unknown, file: string) => GsLine[]
  gsModFiles: (p: unknown) => Legacy['GS_MODINIS']
  /* Installed: the mods in group order, the search and filter, and what a mod needs */
  modsInOrder: (p: Profile) => Mod[]
  modMatches: (m: Mod, q: string, filt: string, p: Profile) => boolean
  modAttention: (m: Mod, p: Profile) => string
  BUILTIN: [name: string, kind: string, ver: string][]
  CONFLICTS: [a: string, b: string, files: number][]
  genState: (p: Profile) => 'ok' | 'must' | 'may' | null
  ftime: (t: number) => string
  /* Versions */
  GB: (x: number) => string
  vName: (v: { id: string; t: number; name?: string }) => string
  vLabel: (t: number) => string
  vStatus: (p: Profile, v: Version) => 'pass' | 'fail' | 'untested'
  vSize: (p: Profile, v: Version) => number
  vShare: (p: Profile, v: Version) => string
  /* LOD */
  farState: (p: Profile) => string
  lodTypes: (p: Profile, j: Job | null) => LodType[]
  lodSrc: (p: Profile) => string
  lodLeftOut: (p: Profile) => [file: string, master: string][]
  lodRestorable: (p: Profile) => string[]
  lodWarnText: (p: Profile, s: AdvSetting) => string
  ADV_FREE: AdvSetting[]
  ADV_LOCKED: AdvSetting[]
  advVal: (p: Profile, s: AdvSetting) => string | boolean
  advChanged: (p: Profile, s: AdvSetting) => boolean
  /* Side by side: a place is [id, name, world]; A and B are a profile with one of its versions */
  testParts: (p: Profile) => {
    A: { pr: Profile; v: Version }
    B: { pr: Profile; v: Version }
    curPlace: [id: string, name: string, world: string]
    allPlaces: [id: string, name: string, world: string][]
    jpix: Job | null
  }
  fdate: (t: number) => string
  plain: (s: string) => string
}
