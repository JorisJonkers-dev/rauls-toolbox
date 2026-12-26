// SPDX-License-Identifier: GPL-3.0-only
/* A mod list as the page Collections shows it: where each archive comes from, what a run did, and how a run is asked for. */
import type { OutcomeOf, RequestOf } from '../../service'
import type { KvItem } from '../../ui'
import type { Question } from '../change'
import type { Of } from '../opened'
import { shallowRef } from 'vue'
import { plainText } from '../../service'
import { changes } from '../change'
import { plural, sizeOf } from '../words'

/** A list by its name, or a file with one. */
export type Which = { list: string } | { file: string }
export type ListMod = OutcomeOf<'modlist_show'>['mods'][number] & { state?: OutcomeOf<'modlist_plan'>['mods'][number]['state'] }
type Get = ListMod['get']

/* the list that the page shows, its tab, and the mod whose installer is asked about. It is kept while another page is open. */
export type Tab = 'mods' | 'choices' | 'needs'
export const shown = shallowRef<{ which: Which; tab: Tab; mod: string | null } | null>(null)
export function showList(which: Which, tab: Tab = 'mods', mod: string | null = null): void {
  shown.value = { which, tab, mod }
}

export function nameOf(which: Which): string {
  return 'list' in which
    ? which.list
    : which.file.split(/[\\/]/).at(-1) ?? which.file
}
/* the list that a run is about */
export function listOf(request: unknown): Which | null {
  if (typeof request !== 'object' || request === null) return null
  if ('list' in request && typeof request.list === 'string') return { list: request.list }
  return 'file' in request && typeof request.file === 'string'
    ? { file: request.file }
    : null
}
export const same = (a: Which | null, b: Which | null): boolean => JSON.stringify(a) === JSON.stringify(b)

/* where a mod comes from, short enough for a column */
export const FROM: Record<Get['how'], string> = {
  nexus: 'Nexus Mods',
  link: 'A download',
  manual: 'Manual',
  tool: 'Generated',
  generated: 'Generated',
  addon: 'Raul add-on',
}
const HOW: Record<Get['how'], string> = {
  nexus: 'From Nexus Mods',
  link: 'From the URL below',
  manual: 'Manual download',
  tool: 'Raul makes it from your own files',
  generated: 'Raul makes it',
  addon: 'It is an add-on of Raul',
}
/* where the archive of a mod comes from, and what a person does to get it */
export function whereOf(mod: ListMod): KvItem[] {
  const { get } = mod
  return [
    [
      'Source',
      get.maker
        ? `${HOW[get.how]}, with ${get.maker}`
        : HOW[get.how],
    ],
    ...([
      ['What to do', mod.how],
      ['Note', get.note],
      ['Page', get.page],
    ] as const).flatMap(([label, text]): KvItem[] => text
      ? [
          [
            label,
            plainText(text),
          ],
        ]
      : []),
    ...get.file_name
      ? [
          [
            'File',
            get.size
              ? `${get.file_name} · ${sizeOf(get.size)}`
              : get.file_name,
            true,
          ] satisfies KvItem,
        ]
      : [],
    ...mod.why_off
      ? [
          [
            'Disabled in the list',
            plainText(mod.why_off),
          ] satisfies KvItem,
        ]
      : [],
  ]
}

/** One line of what a run did: a mod, why, and what the player can do about it. */
export interface Said { id: string; name: string; why: string; page?: string | null; answer?: boolean }
export interface Part { title: string; kind: 'ok' | 'info' | 'warn' | 'err'; rows: Said[] }
type Fetched = Pick<OutcomeOf<'modlist_fetch'>, 'got' | 'failed' | 'by_hand' | 'paused'>
type ByHand = Fetched['by_hand'][number]
type Installed = OutcomeOf<'modlist_install'>
function line(text: string): Said {
  return {
    id: text,
    name: plainText(text),
    why: '',
  }
}
function byHand(one: ByHand): Said {
  return {
    id: one.id,
    name: one.name,
    why: sentence(one.how ?? one.why),
    page: one.page ?? null,
  }
}

/* the parts with something in them */
const full = (parts: Part[]): Part[] => parts.filter((part) => part.rows.length)

export function fetchedParts(done: Fetched): Part[] {
  return full([
    {
      title: 'Not downloaded',
      kind: 'err',
      rows: done.failed.map(said),
    },
    {
      title: 'Manual downloads',
      kind: 'warn',
      rows: done.by_hand.map(byHand),
    },
    {
      title: 'Postponed',
      kind: 'info',
      rows: done.paused
        ? [
            line(done.paused),
          ]
        : [],
    },
    {
      title: 'Downloaded',
      kind: 'ok',
      rows: done.got.map((one) => ({ id: one.id, name: one.name, why: one.file })),
    },
  ])
}
export function installedParts(done: Installed): Part[] {
  return full([
    {
      title: 'Not installed',
      kind: 'err',
      rows: done.failed.map(said),
    },
    {
      title: 'Installer options needed',
      kind: 'warn',
      rows: done.waiting.map((one) => ({
        ...said(one),
        answer: true,
      })),
    },
    {
      title: 'Archive missing',
      kind: 'warn',
      rows: done.missing.map(said),
    },
    {
      title: 'Skipped',
      kind: 'info',
      rows: done.left.map(said),
    },
    {
      title: 'Generated by tools',
      kind: 'info',
      rows: done.elsewhere.map(said),
    },
    {
      title: 'Notes',
      kind: done.unfinished ? 'warn' : 'info',
      rows: [
        ...done.remarks,
        ...done.by_hand,
      ].map(line),
    },
    {
      title: 'Installed',
      kind: 'ok',
      rows: done.went_in.map((one) => ({
        id: one.id,
        name: one.name,
        why: one.off ? 'Disabled, as in the list' : one.archive,
      })),
    },
  ])
}
/* both of them; a mod whose archive did not come is said once */
export function filledParts({ fetched, installed }: OutcomeOf<'modlist_fill'>): Part[] {
  const known = new Set([
    ...fetched.by_hand,
    ...fetched.failed,
  ].map((one) => one.id))
  return [
    ...fetchedParts({ ...fetched, got: [] }),
    ...installedParts({
      ...installed,
      missing: installed.missing.filter((one) => !known.has(one.id)),
    }),
  ]
}
export function watchedParts(done: OutcomeOf<'modlist_watch'>): Part[] {
  return full([
    {
      title: 'Not imported',
      kind: 'err',
      rows: done.refused.map(said),
    },
    {
      title: 'Still missing',
      kind: 'warn',
      rows: done.waiting.map(byHand),
    },
    {
      title: 'Imported',
      kind: 'ok',
      rows: done.got.map((one) => ({ id: one.id, name: one.name, why: one.file })),
    },
  ])
}
export const wentIn = (done: Installed): string => `${plural(done.went_in.length, 'mod')} installed into the profile ${done.profile}`
export const came = (got: unknown[]): string => `${plural(got.length, 'archive')} found`
/* the jobs begin a reason with a small letter */
function sentence(text: string): string {
  const words = plainText(text)
  return words.charAt(0).toUpperCase() + words.slice(1)
}
function said(one: { id: string; name: string; why: string }): Said {
  return {
    id: one.id,
    name: one.name,
    why: sentence(one.why),
  }
}

/** The runs of a list that take long. Each goes on while another page is open. */
export type ListRun = 'modlist_fill' | 'modlist_install' | 'modlist_fetch' | 'modlist_watch'
/** What each is called while it runs, and what is true when it was stopped. */
export const RUNS: Record<ListRun, { icon: string; doing: string; stopped: string }> = {
  modlist_fill: {
    icon: 'dl',
    doing: 'Installing',
    stopped: 'What was downloaded and installed stays. Resume does the rest.',
  },
  modlist_install: { icon: 'box', doing: 'Installing', stopped: 'What was installed stays. Resume does the rest.' },
  modlist_fetch: { icon: 'dl', doing: 'Downloading', stopped: 'What was downloaded stays. Resume does the rest.' },
  modlist_watch: { icon: 'eye', doing: 'Finding downloads of', stopped: 'What was found stays.' },
}
const OPEN: Question = {
  param: 'open',
  label: 'Open the pages of manual downloads',
  help: 'In your browser, ten at a time. Raul downloads from Nexus Mods only with the key of a Premium account.',
}
const QUESTIONS: Record<ListRun, Question[]> = {
  modlist_fill: [
    OPEN,
    {
      param: 'no_sort',
      label: 'Do not sort the load order',
    },
  ],
  modlist_install: [
    { param: 'no_sort', label: 'Do not sort the load order' },
  ],
  modlist_fetch: [OPEN],
  modlist_watch: [
    { param: 'scan_existing', label: 'Include files that are there already' },
  ],
}
type Any<N extends ListRun> = Omit<RequestOf<N>, 'list' | 'file' | 'instance' | 'profile'>
/* asks for one of the long runs, after its plan */
export function askRun<N extends ListRun>(job: N, of: Of | { instance: string }, which: Which, title: string, ok: string, more?: Any<N>): void {
  void changes.askAny({
    job,
    request: {
      ...more,
      ...of,
      ...which,
    },
    title,
    ok,
    long: true,
    questions: QUESTIONS[job],
  })
}
/* the same run again, with what it was asked */
export function askAgain(job: ListRun, request: unknown): void {
  const which = listOf(request)
  if (which && typeof request === 'object') {
    void changes.askAny({
      job,
      request: { ...request },
      title: `Resume ${nameOf(which)}?`,
      ok: 'Resume',
      long: true,
      questions: QUESTIONS[job],
    })
  }
}
