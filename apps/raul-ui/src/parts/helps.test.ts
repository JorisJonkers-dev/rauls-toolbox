// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { helpFor } from './helps'

it('a finding has the page where the player can change what it is about, or none', () => {
  for (const [code, page] of [
    ['loadorder.missing-master', 'load'],
    ['mod.path-refused', 'mods'],
    ['profile.mod-folder-missing', 'mods'],
    ['plugin.conflict', 'mods'],
    ['capabilities.stale', 'system'],
    ['profile.fallout-ini-read-only', undefined],
    ['game.exe-missing', undefined],
    ['something new', undefined],
  ] as const) assert.equal(helpFor(code)?.page, page, code)
})
