// SPDX-License-Identifier: GPL-3.0-only
/* What the site shows. The build writes it into the page (scripts/site.ts), so a visitor's browser asks nobody for it. The
   documents are those of `tally site` (crates/tally/docs/SITE.md) and of `cargo xtask site-data` (docs/features/site.md).
   Titles and notes in them can come from strangers: every page shows them as text. */
import type { InjectionKey } from 'vue'
import { inject } from 'vue'

export type Stage = 'not_built' | 'built' | 'tested' | 'proven'

export interface Counts {
  total: number
  not_built: number
  built: number
  tested: number
  proven: number
  usable: number
  works_another_way: number
  needs_game: number
}

export interface Feature {
  id: string
  title: string
  stage: Stage
  later?: boolean
  works_another_way?: boolean
  needs_game?: boolean
  reach?: string
  /* the id of the source its code came from; absent for the project's own work */
  ported_from?: string
}

/* the features whose code came from one source, or the project's own work, which has no id and no licence */
export interface Source {
  id?: string
  name: string
  license?: string
  counts: Counts
}

export interface FeatureSet {
  id: string
  catalogue: string
  title: string
  counts: Counts
  features: Feature[]
}

export interface Capability {
  id: string
  title: string
  summary?: string
  counts: Counts
  feature_sets: FeatureSet[]
}

export interface Track {
  id: string
  title: string
  summary?: string
  counts: Counts
  capabilities: Capability[]
}

export type Apart = Omit<Track, 'capabilities'> & { capabilities: Omit<Capability, 'feature_sets'>[] }

export interface Progress {
  schema: string
  date?: string
  results: boolean
  tracks: Track[]
  /* what is no feature and counts for no track, such as the script functions; its parts have no page */
  apart?: Apart[]
  sources?: Source[]
}

export interface PlannedVersion {
  version: string
  summary?: string
  finished: boolean
  issues: { number: number; title: string; done: boolean }[]
  features: { title: string; stage: Stage }[]
}

export interface Product {
  id: string
  title: string
  versions: PlannedVersion[]
}

export interface Roadmap {
  schema: string
  repository: string
  products: Product[]
  tracks: { id: string; title: string; not_planned: number; without_version: number }[]
}

/* the text of the guide and of notes: a tree of texts that scripts/markdown.ts makes of Markdown when the site is built */
export type Inline
  = | string
    | { is: 'code'; text: string }
    | { is: 'strong' | 'em' | 'plain'; in: Inline[] }
    | { is: 'link'; href: string; in: Inline[] }

export type Block
  = | { is: 'heading'; level: number; id: string; in: Inline[] }
    | { is: 'paragraph'; in: Inline[] }
    | { is: 'code'; text: string }
  /* from: the first number, or null for a list with dots */
    | { is: 'list'; from: number | null; items: Block[][] }
    | { is: 'table'; head: Inline[][]; rows: Inline[][][] }
    | { is: 'quote'; in: Block[] }
    | { is: 'line' }

/* a page of the guide; its name is the last part of its address */
export interface GuidePage {
  name: string
  title: string
  summary: Inline[]
  text: Block[]
}

export interface GuideGroup {
  title: string
  pages: GuidePage[]
}

export interface Release {
  tag: string
  title: string
  product?: string
  version?: string
  prerelease: boolean
  date: string
  notes: Block[]
  files: { name: string; bytes: number; url: string; digest?: string }[]
}

export interface SiteData {
  /* the data is the made-up data of this package, and every page says so */
  madeUp: boolean
  /* null: nobody has written it yet */
  progress: Progress | null
  roadmap: Roadmap | null
  releases: Release[]
  guide: GuideGroup[]
  /* what tally wrote next to its data: its own pages and its pictures */
  files: string[]
}

export const SITE: InjectionKey<SiteData> = Symbol('site')

export function useSite(): SiteData {
  const site = inject(SITE)
  if (!site) throw new Error('the site has no data')
  return site
}

/* the id of the element of the page that holds the data */
export const DATA_ID = 'site-data'

export function readSite(page: Document): SiteData {
  const site: SiteData = JSON.parse(page.getElementById(DATA_ID)?.textContent ?? 'null')
  if (!site) throw new Error('the page was built without its data')
  return site
}
