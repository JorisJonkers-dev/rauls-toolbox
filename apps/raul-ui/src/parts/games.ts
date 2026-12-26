// SPDX-License-Identifier: GPL-3.0-only
/* The two games in words. */
import type { OutcomeOf } from '../service'

export type Game = OutcomeOf<'game_find'>['installs'][number]['game']
export const GAMES: Record<Game, { name: string; program: string }> = {
  'new-vegas': { name: 'Fallout: New Vegas', program: 'FalloutNV.exe' },
  'fallout3': { name: 'Fallout 3', program: 'Fallout3.exe' },
}
