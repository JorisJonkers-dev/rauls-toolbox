// SPDX-License-Identifier: GPL-3.0-only
/* The state of the pages that are a design only (Benchmarks, Stability and Side by side), typed here, and the pages of the sidebar
   with the one that is open. mock.ts makes it. A page whose jobs exist reads the generated types of src/service instead. */

/* a running test: progress 0 to 1, and its start */
export interface Job { p: number; start: number }
/* a saved version of a profile */
export interface Version { id: string; t: number; name?: string }
export interface Profile {
  id: string
  name: string
  cur: string
  mods: { on: boolean }[]
  versions: Version[]
  bench: never[]
  stab: never[]
  events: { t: number; label: string }[]
  pics: { id: string; vid: string; q: 'performance' | 'balanced' | 'high'; trees: boolean; look: number }[]
}
/* one game option with its control */
export interface GsField {
  id: string
  card: string
  label: string
  type: 'select' | 'seg' | 'sw' | 'range' | 'sel'
  def: string | number | boolean
  opts?: string[]
}
/* a place of a stability test: its load time (s), its hitches, and whether the log warns about it */
interface StabPlace { n: string; reg: string; s: number; h: number; issue: boolean }
interface StabLine { k: 'info' | 'warn' | 'err'; tm: string; t: string; d: string }
type Place = [id: string, name: string, world: string]
interface UiState {
  page: string
  /* after the next render: the element with this data-k gets the focus, and the page starts at its top */
  focus: string | null
  scrollTop?: boolean
  ptab?: Record<string, string | undefined>
  stabPick?: string | null
  stabSuite?: string
  logQ?: string
  logWarnOnly?: boolean
  /* Side by side: one or two pictures, the world shown, the zoom and pan, and why pictures could not be taken */
  picMode?: string
  picWorld?: string
  pan: { x: number; y: number }
  zoom: number
  picsWhy?: string
  picsFail?: { place: string; why: string; log: string } | null
  picsLogOpen?: boolean
}
export interface Legacy {
  /* the sidebar: a heading with its pages, each an id, a name and an icon */
  NAV: [string, [string, string, string][]][]
  U: UiState
  /* the pages before and after the one that is open */
  HIST: { back: string[]; fwd: string[] }
  A: Record<string, ((arg: string) => void) | undefined>
  /* the design pages: the profile, the running tests, and how a time and a version read */
  S: { g: { benchWin?: string } }
  P: () => Profile | undefined
  J: Record<string, unknown>
  NOTES: () => { sev: 'warn' | 'err'; text: string; tab?: string }[]
  render: () => void
  jobEta: (j: Job) => { el: number; left: number | null }
  plural: (n: number, word: string) => string
  plain: (s: string) => string
  fdate: (t: number) => string
  vName: (v: Version) => string
  /* Benchmarks: the routes walked, the game options, what a run ran with, and what changed between runs */
  BENCH_ROUTES: [name: string, points: [number, number][] | null, why?: string][]
  bsCfg: (p: unknown) => { custom: boolean }
  bsDesc: (set: unknown) => string
  bsChanges: (runs: unknown[]) => (string | null)[]
  GS_FIELDS: GsField[]
  gsVal: (p: unknown, f: { id: string; def: string | number | boolean; type?: string }) => string | number | boolean
  gsSaved: () => Record<string, string | number | boolean | undefined>
  gsSizes: () => string[]
  /* Stability: the places of the last run, its log, the tests, and whether the profile passed */
  PLACES: [id: string, name: string, region: string, kind: string][]
  STAB_SUITES: Record<string, { name: string; places: number; mins: number; note: string }>
  stabPlaces: (p: unknown) => StabPlace[]
  testLog: (p: unknown) => StabLine[]
  stableNow: (p: { id: string }) => boolean
  /* Side by side: A and B are a profile with one of its versions */
  testParts: (p: Profile) => {
    A: { pr: Profile; v: Version }
    B: { pr: Profile; v: Version }
    curPlace: Place
    allPlaces: Place[]
    jpix: Job | null
  }
  ttwActive: (p: Profile) => boolean
}
