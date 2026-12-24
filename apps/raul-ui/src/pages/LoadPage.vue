<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Load order, built only from the shared components: the plugins in the order the game loads them, each row with its
     number, its mod and what is wrong with it. Rows are dragged by their handle (or moved with Alt+Up and Alt+Down on
     the name); Sort shows a preview of the moves first, and Apply makes them. The search and the filter sit in the page bar. -->
<script setup lang="ts">
import type { ActBtn } from '../parts/PageActs.vue'
import type { RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import PageActs from '../parts/PageActs.vue'
import RecSnack from '../parts/RecSnack.vue'
import {
  UiButton,
  UiChip,
  UiDragGhost,
  UiDropLine,
  UiEmpty,
  UiGroup,
  UiHit,
  UiPage,
  UiPageBar,
  UiRow,
  UiSearch,
  UiSeg,
  UiStatus,
  UiTag,
  UiText,
} from '../ui'

const LIST: RowParts = {
  grip: true,
  num: true,
  tags: '330px',
  acts: '96px',
}
const MOVES: RowParts = { tags: 'max-content' }

interface PlugRow {
  f: string
  i: number
  num: number
  on: boolean
  lock: boolean
  mod: string
  note: string
  missing: string[]
  /* how far Sort moves it (positive: up) */
  move: number | null
  ooo: boolean
  canShow: boolean
  drop: boolean
  cls: string
}

const v = computed(() => {
  tick()
  const { U } = G
  const p = G.P()
  if (!p) return null
  const prev = U.sortPrev && U.sortPrev.pid === p.id
    ? U.sortPrev
    : null
  const vis = G.visPlugins(p)
  const active = G.allActiveFiles(p)
  const mm = G.missingMasters(p)
  const ooo = G.outOfOrder(p)
  const ttw = G.ttwActive(p)
  const fixed = G.BASE.length + (ttw
    ? G.ttwFiles(p).length
    : 0)
  const q = U.lq ?? ''
  const filt = U.lfilt ?? 'all'
  const order = prev
    ? prev.sorted.flatMap((f) => p.plugins.filter((x) => x.f === f))
    : vis
  const moved = new Map(prev?.moves ?? [])
  const oooSet = new Set(G.sortMoves(p).moves.map((m) => m[0]))
  const D = U.drag && U.drag.moved && U.drag.kind === 'plugin'
    ? U.drag
    : null
  /* every row takes its number, shown or not */
  const numbered = order.map((x, i) => ({ x, i, num: fixed + i + 1 }))
  const shown = numbered.filter(({ x }) => {
    const mod = G.pinfo(x.f).mod
    const name = mod
      ? G.CAT[mod]?.name ?? ''
      : ''
    const hit = (t: string): boolean => t.toLowerCase().includes(q.toLowerCase())
    if (q && !(hit(x.f) || hit(name))) return false
    if (filt === 'ooo' && !oooSet.has(x.f)) return false
    return !(filt === 'moved' && !moved.has(x.f))
  })
  const rows: PlugRow[] = shown.map(({ x, i, num }) => {
    const inf = G.pinfo(x.f)
    return {
      f: x.f,
      i,
      num,
      on: x.on,
      lock: !!x.lock,
      mod: inf.mod
        ? G.CAT[inf.mod]?.name ?? ''
        : '',
      note: inf.note,
      missing: mm.filter((m) => m[0] === x.f).map((m) => m[1]),
      move: moved.get(x.f) ?? null,
      ooo: oooSet.has(x.f),
      canShow: !x.on && !!inf.mod,
      drop: !!D && D.id !== x.f && D.to === order.filter((y) => y.f !== D.id).indexOf(x),
      cls: [
        moved.has(x.f)
          ? 'moved'
          : '',
        D?.id === x.f
          ? 'dragsrc'
          : '',
      ].join(' '),
    }
  })
  /* the status line after the counts: plain text for a preview, else a state with its icon */
  let plain = ''
  const status: [kind: string, text: string][] = []
  if (prev) {
    plain = ` · preview, ${G.plural(prev.moves.length, 'move')}`
  } else if (mm.length) {
    status.push([
      'err',
      G.plural(mm.length, 'missing master'),
    ])
  } else if (ooo) {
    status.push(['warn', `${ooo} out of order`])
  } else {
    status.push(['ok', 'sorted'])
  }
  if (!G.stableNow(p)) status.push(['warn', 'untested change'])
  const undo = U.undo[p.id] ?? []
  const last = undo[undo.length - 1]
  const buttons: ActBtn[] = prev
    ? [
        { label: 'Cancel', kind: 'ghost', act: 'sortCancel' },
        {
          label: prev.moves.length
            ? `Apply ${G.plural(prev.moves.length, 'move')}`
            : 'Nothing to move',
          kind: 'primary',
          act: 'sortApply',
          tour: 'sort-apply',
          dis: !prev.moves.length,
        },
      ]
    : [
        ...(last
          ? [
              {
                label: 'Undo',
                kind: 'ghost' as const,
                act: 'undo',
                title: `Undo: ${last.label}`,
              },
            ]
          : []),
        {
          label: 'Sort…',
          kind: ooo
            ? 'primary'
            : 'sec',
          act: 'sortGo',
          tour: 'sort-go',
        },
      ]
  const chips: [string, string, number][] = prev
    ? [
        ['all', 'All', order.length],
        ['moved', 'Moved', prev.moves.length],
      ]
    : [
        ['all', 'All', vis.length],
        ['ooo', 'Out of order', ooo],
      ]
  return {
    prev,
    counts: `${G.plural(fixed + vis.length, 'plugin')} · ${active.length} enabled${plain}${status.length
      ? ' ·'
      : ''}`,
    status,
    stable: p.mods.some((m) => m.on)
      ? G.stableNow(p)
      : null,
    buttons,
    q,
    filt,
    chips,
    total: vis.length,
    rows,
    end: !!D && D.to === order.length - 1,
    empty: vis.length
      ? 'No plugins match.'
      : 'No plugins yet. Mods with plugins add them here.',
    ghost: D
      ? {
          x: G.gx(D.x),
          y: G.gy(D.y),
          label: D.id,
        }
      : null,
  }
})
</script>

<template>
  <UiPage v-if="v" id="load">
    <template #bar>
      <UiPageBar icon="load" title="Load order">
        <template v-if="v.stable !== null" #chips>
          <UiStatus v-if="v.stable" kind="ok" label="Tested stable" />
          <UiStatus v-else kind="warn" label="Not tested yet" />
        </template>
        <template #status>
          {{ v.counts }}
          <UiStatus v-for="s in v.status" :key="s[1]" :kind="s[0]" :label="s[1]" />
        </template>
        <template #actions><PageActs :buttons="v.buttons" /></template>
        <template #search>
          <UiSearch
            :model-value="v.q" label="Search plugins" ph="Search plugins"
            @update:model-value="inp('fbq', $event ?? '', { fb: 'load' })"
          />
        </template>
        <template #filters>
          <UiSeg :model-value="v.filt" :opts="v.chips" label="Filter" @update:model-value="act('fbf', `load|${$event}`)" />
        </template>
      </UiPageBar>
    </template>

    <UiGroup
      v-if="v.prev" :title="v.prev.moves.length ? `The ${G.plural(v.prev.moves.length, 'move')}` : 'Already sorted'"
      :parts="MOVES" :foldable="false"
    >
      <UiRow v-for="m in v.prev.moves" :key="m[0]" :name="m[0]" mono>
        <template #tags>
          <UiTag :label="m[1] > 0 ? `Up ${m[1]}` : `Down ${-m[1]}`" tone="acc" :icon="m[1] > 0 ? 'up' : 'down'" />
        </template>
      </UiRow>
      <UiRow v-if="!v.prev.moves.length" name="Every plugin is where LOOT’s sorting rules want it." />
    </UiGroup>
    <UiText v-if="v.prev" spacing="note" text="A restore point is made first, and Undo stays after." />

    <RecSnack where="load" />

    <UiGroup title="Your plugins" :parts="LIST" :foldable="false">
      <template #chip><UiChip :n="v.total" /></template>
      <template v-for="r in v.rows" :key="r.f">
        <UiDropLine v-if="r.drop" />
        <UiRow
          :grip="v.prev ? 'off' : true" :num="r.num" mono :dim="!r.on" :sub="r.mod" :cls="r.cls"
          :reorder="v.prev ? undefined : { kind: 'plugin', id: r.f, k: `plug:${r.f}` }" :data-plugin="r.f"
          :data-idx="r.i"
        >
          <template #name><UiHit :text="r.f" :q="v.q" /></template>
          <template v-if="r.missing.length || r.note" #extra>
            <UiStatus
              v-for="m in r.missing" :key="m" kind="err" :label="`Requires ${m}, which is disabled or missing`"
            />
            <UiStatus v-if="r.note" kind="info" :label="r.note" />
          </template>
          <template #tags>
            <UiStatus v-if="r.on" kind="ok" label="Active" />
            <UiTag v-else label="Off in Installed" icon="off" />
            <UiTag
              v-if="r.move !== null" :label="r.move > 0 ? `Up ${r.move}` : `Down ${-r.move}`" tone="acc"
              :icon="r.move > 0 ? 'up' : 'down'"
            />
            <UiTag v-else-if="!v.prev && r.ooo" label="Out of order" tone="warn" />
            <UiTag v-if="r.lock" label="Locked" tone="info" icon="lock" />
          </template>
          <template #acts>
            <UiButton
              v-if="r.canShow" kind="ghost" sm icon="ext" label="Show" act="plugShow" :arg="r.f"
              title="Show the mod in Installed, where it is switched on"
            />
            <UiButton
              v-if="!v.prev" kind="ghost" :icon="r.lock ? 'off' : 'lock'" act="plugLock" :arg="r.f"
              :title="r.lock ? 'Unlock: Sort may move it' : 'Lock: Sort leaves it where it is'"
            />
          </template>
        </UiRow>
      </template>
      <UiDropLine v-if="v.end" />
      <UiEmpty v-if="!v.rows.length" :text="v.empty" />
    </UiGroup>
    <UiDragGhost v-if="v.ghost" :x="v.ghost.x" :y="v.ghost.y" :label="v.ghost.label" tag="Moving" mono />
  </UiPage>
</template>
