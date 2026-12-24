<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Game settings, built only from the shared components: one scroll of sections (Display, Graphics, Audio, Controls,
     Gameplay), each option one row with its control. Edits wait in a draft until Apply (the unsaved-changes bar of the
     shell). Show advanced settings adds the INI files. Every control hands its value to the legacy actions. -->
<script setup lang="ts">
import type { GsLine } from '../legacy'
import type { GameOpt } from '../parts/GameRow.vue'
import type { IniLine, IniSection } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { rowOf, setGame, toggleGame } from '../parts/game'
import GameRow from '../parts/GameRow.vue'
import {
  UiButton,
  UiField,
  UiIni,
  UiLink,
  UiPage,
  UiPageBar,
  UiSelect,
  UiSetGap,
  UiSetRow,
  UiSetSection,
  UiSettings,
} from '../ui'

const CATS = [
  'Display',
  'Graphics',
  'Audio',
  'Controls',
  'Gameplay',
]

/* what is shown in a section: a row of an option, or the gap between two groups */
type Item = { gap: true } | { gap?: false; row: GameOpt }

/* the rows of one section; a section with groups puts a little space between them, never a second heading */
function itemsOf(cat: string): Item[] {
  const fs = G.GS_FIELDS.filter((f) => f.card === cat)
  const groups = G.GS_GROUPS[cat]
  if (cat === 'Controls' || !groups || groups.length < 2) {
    return fs.map((f) => ({
      row: rowOf(f),
    }))
  }
  return groups.flatMap(([, ids], i): Item[] => [
    ...(i
      ? [
          { gap: true as const },
        ]
      : []),
    ...ids.flatMap((id) => {
      const f = fs.find((x) => x.id === id)
      return f
        ? [
            {
              row: rowOf(f),
            },
          ]
        : []
    }),
  ])
}

/* the mouse feel of another shooter, and what it comes to here */
function matchOf(): {
  game: string
  games: string[]
  sens: string
  dpi: string
  result: string
  applied: string | null
  canUse: boolean
} {
  const s = G.gsSens()
  const m = G.gsMatch()
  const sf = G.GS_FIELDS.find((f) => f.id === 'sens')
  const hand = !!sf && !!G.gsRaw(G.P(), sf)
  return {
    game: G.GS_GAMES.find((g) => g[0] === s.game)?.[1] ?? '',
    games: G.GS_GAMES.map((g) => g[1]),
    sens: s.sens,
    dpi: s.dpi,
    result: m
      ? `${m.cm.toFixed(1)} cm per turn → ${m.val.toFixed(1)}${m.clamped
        ? ' (nearest the slider allows)'
        : ''}`
      : 'Enter both numbers',
    applied: s.applied,
    canUse: !!m && !hand && !s.applied,
  }
}

/* the INI files, the lines of the open one grouped by [Section] */
function iniOf(): {
  files: string[]
  mods: string[]
  file: string
  q: string
  sections: IniSection[]
  ro: string
  empty: string
} {
  const { U } = G
  const p = G.P()
  const mods = G.gsModFiles(p)
  const modNames = mods.map((m) => m[1])
  const file = [
    ...G.GS_FILES,
    ...modNames,
  ].includes(U.iniFile ?? '')
    ? U.iniFile ?? ''
    : G.GS_FILES[0] ?? ''
  const mod = G.GS_MODINIS.find((m) => m[1] === file)
  const q = (U.iniQ ?? '').trim().toLowerCase()
  const all: GsLine[] = mod
    ? mod[2].map(([sec, key, val]) => ({
        sec,
        key,
        val,
        own: 'mod',
        f: G.GS_FIELDS.find((x) => x.keys.some((y) => y[1] === sec && y[2] === key)),
      }))
    : G.gsFile(p, file)
  const lines = all.filter((l) => !q || `${l.sec} ${l.key} ${l.val}`.toLowerCase().includes(q))
  const line = (l: GsLine): IniLine => {
    const link = l.f
      ? { link: l.f.id, linkTitle: `Set in Options → ${l.f.card}` }
      : {}
    if (l.own === 'ui') {
      return {
        id: `${l.sec}|${l.key}`,
        key: l.key,
        value: l.val,
        ...link,
      }
    }
    if (l.own === 'mod') {
      return {
        id: `${l.sec}|${l.key}`,
        key: l.key,
        value: l.val,
        ...(l.f
          ? { tag: `Overridden by ${l.f.label}`, ...link }
          : {}),
      }
    }
    const id = l.own === 'ini' && l.f
      ? `${l.f.id}|${l.key}`
      : l.id ?? ''
    return {
      id,
      key: l.key,
      value: l.val,
      edit: true,
      hl: l.own === 'ini' && !!l.f && U.hl === l.f.id,
      k: `gsraw:${id}`,
      ...(l.own === 'ini'
        ? { tag: 'Edited here' }
        : {}),
    }
  }
  const sections = [
    ...new Set(lines.map((l) => l.sec)),
  ].map((name): IniSection => ({
    name,
    lines: lines.filter((l) => l.sec === name).map(line),
  }))
  return {
    files: G.GS_FILES,
    mods: modNames,
    file,
    q: U.iniQ ?? '',
    sections,
    ro: mod
      ? 'Read only: the mod owns this file'
      : '',
    empty: q
      ? `No line in ${file} matches “${(U.iniQ ?? '').trim()}”.`
      : 'This file has no lines.',
  }
}

const v = computed(() => {
  tick()
  const p = G.P()
  return {
    adv: !!G.U.gadv,
    preset: G.gsPreset(p),
    sections: CATS.map((c) => ({
      cat: c,
      items: itemsOf(c),
    })),
    match: matchOf(),
    ini: G.U.gadv
      ? iniOf()
      : null,
  }
})

function matchGame(name: string): void {
  const g = G.GS_GAMES.find((x) => x[1] === name)
  if (g) act('gsSensGame', g[0])
}
</script>

<template>
  <UiPage id="game-ui">
    <template #bar>
      <UiPageBar icon="sliders" title="Game settings">
        <template #actions>
          <UiButton
            kind="ghost" sm :icon="v.adv ? 'check' : 'sliders'" label="Show advanced settings" :pressed="v.adv"
            act="gsAdv" k="gsadv" data-tour="game-advanced"
          />
        </template>
      </UiPageBar>
    </template>

    <UiSettings>
      <UiSetSection v-for="s in v.sections" :id="`gs-${s.cat}`" :key="s.cat" :title="s.cat">
        <UiSetRow v-if="s.cat === 'Graphics'" label="Preset" title="Sets every graphics option at once">
          <UiSelect
            :model-value="v.preset" :opts="v.preset === 'Custom' ? ['Low', 'Medium', 'High', 'Ultra', 'Custom'] : ['Low', 'Medium', 'High', 'Ultra']"
            label="Graphics preset" @update:model-value="$event !== 'Custom' && act('gsPreset', $event)"
          />
        </UiSetRow>
        <template v-for="(it, i) in s.items" :key="it.gap ? `gap${i}` : it.row.f.id">
          <UiSetGap v-if="it.gap" />
          <GameRow v-else :row="it.row" @set="setGame" @toggle="toggleGame" />
        </template>
        <UiSetRow v-if="s.cat === 'Audio'" label="Radio stations to include">
          <UiLink label="Mod radio list →" @click="act('nav', 'mods')" />
        </UiSetRow>
        <template v-if="s.cat === 'Controls'">
          <UiSetGap />
          <UiSetRow label="Match sensitivity from" title="Same mouse feel as your shooter">
            <UiSelect
              :model-value="v.match.game" :opts="v.match.games" label="Game" @update:model-value="matchGame"
            />
            <UiField
              id="gs-match-sens" :model-value="v.match.sens" type="number" label="Its sensitivity" unit="sens." narrow
              :min="0.01" :step="0.01" @update:model-value="inp('gsSensIn', $event ?? '', { id: 'sens' })"
            />
            <UiField
              id="gs-match-dpi" :model-value="v.match.dpi" type="number" label="Mouse dpi" unit="dpi" narrow
              :min="0.01" :step="0.01" @update:model-value="inp('gsSensIn', $event ?? '', { id: 'dpi' })"
            />
          </UiSetRow>
          <UiSetRow label="Result" :state="v.match.result">
            <UiButton
              kind="ghost" sm :label="v.match.applied ? `Using ${v.match.applied}` : 'Use this'" :dis="!v.match.canUse"
              act="gsSensUse"
            />
          </UiSetRow>
        </template>
      </UiSetSection>

      <UiSetSection v-if="v.ini" id="gs-Advanced" title="Advanced">
        <UiIni
          :files="v.ini.files" :mods="v.ini.mods" :file="v.ini.file" :q="v.ini.q" :sections="v.ini.sections"
          none="No enabled mod adds an INI file." :ph="`Search ${v.ini.file}`" :ro="v.ini.ro" :empty="v.ini.empty"
          @update:file="act('iniFile', $event)" @update:q="inp('iniQ', $event)"
          @edit="(id, value) => inp('gsRaw', value, { id })" @go="act('gsGo', $event)"
        />
      </UiSetSection>
    </UiSettings>
  </UiPage>
</template>
