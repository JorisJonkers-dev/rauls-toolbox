// SPDX-License-Identifier: GPL-3.0-only
/* The game options as rows, for the pages that show them (Game settings, and the settings of a benchmark). */
import type { GsField } from '../legacy'
import type { GameOpt } from './GameRow.vue'
import { act, G, inp } from '../made-up'

/* an option with its value and choices; saved shows the saved game settings instead of the ones being edited */
export function rowOf(f: GsField, saved = false): GameOpt {
  const s = G.gsSaved()
  const raw = s[f.id]
  const value = saved
    ? raw === undefined
      ? f.def
      : f.type === 'range'
        ? Number(raw)
        : raw
    : G.gsVal(G.P(), f)
  return {
    f,
    value,
    opts: f.id === 'res'
      ? G.gsSizes()
      : f.opts ?? [],
  }
}
/* a value picked or dragged: the legacy handler stores it in the draft */
export function setGame(id: string, value: string | number): void {
  inp('gfx', String(value), { id })
}
/* a switch flipped */
export function toggleGame(id: string): void {
  act(id === 'vsync'
    ? 'gfxVsync'
    : 'gfxTog', id === 'vsync'
    ? ''
    : id)
}
