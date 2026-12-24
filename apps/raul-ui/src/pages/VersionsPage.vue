<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Versions, built only from the shared components: the saved points of the profile, newest first. The search and the
     status filter sit in the page bar with the count; the column header row sorts; every row has its fps, status and size,
     Restore (Use this version for a later one), Compare and, apart from the current one, a menu to delete it. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { legacyList, legacyPaging } from '../parts/lists'
import PageActs from '../parts/PageActs.vue'
import RecSnack from '../parts/RecSnack.vue'
import {
  hit,
  pageSlice,
  sortRows,
  UiButton,
  UiColumns,
  UiEmpty,
  UiGroup,
  UiIcon,
  UiMore,
  UiPage,
  UiPageBar,
  UiPager,
  UiRow,
  UiSearch,
  UiSelect,
  UiStatus,
  UiTag,
  UiTip,
} from '../ui'

const LIST: RowParts = {
  lead: '24px',
  tags: '90px',
  meta: ['84px', '118px', '72px'],
  acts: '300px',
}
const STATUS: [string, string][] = [
  ['all', 'Any status'],
  ['pass', 'Stable'],
  ['fail', 'Crashed'],
  ['untested', 'Not tested'],
]
const ORDER = { pass: 0, untested: 1, fail: 2 }
const list = legacyList('vers', { s: 't', d: 'desc' })
const { page, size } = legacyPaging('vers')

const v = computed(() => {
  tick()
  const p = G.P()
  if (!p) return null
  const state = list.value
  const sel = state.x.v ?? 'all'
  const sorted = [...p.versions].sort((a, b) => b.t - a.t)
  const cur = p.versions.find((x) => x.id === p.cur)
  const shown = sorted
    .filter((x) => sel === 'all' || G.vStatus(p, x) === sel)
    .filter((x) => hit(state.q, G.vName(x), G.vLabel(x.t)))
  const fps = (id: string): number | null => p.bench.filter((r) => r.vid === id).slice(-1)[0]?.avg ?? null
  const ordered = sortRows(shown, state, {
    t: (x) => x.t,
    name: (x) => G.vName(x),
    fps: (x) => fps(x.id) ?? 0,
    state: (x) => ORDER[G.vStatus(p, x)],
    size: (x) => G.vSize(p, x),
  })
  const rows = pageSlice(ordered, page.value, size.value).map((x) => {
    const st = G.vStatus(p, x)
    const on = x.snap.mods.filter((m) => m.on).length
    const f = fps(x.id)
    const isCur = x.id === p.cur
    const later = !!cur && x.t > cur.t
    const menu: MenuItem[] = [
      {
        label: 'Delete version…',
        icon: 'trash',
        danger: true,
        tour: 'version-delete',
        run: () => act('vDelete', x.id),
      },
    ]
    return {
      id: x.id,
      name: G.vName(x),
      sub: `${G.vLabel(x.t)} · ${on} of ${x.snap.mods.length} mods on`,
      cur: isCur,
      st,
      fps: f === null
        ? 'No run'
        : `${f} fps`,
      size: G.GB(G.vSize(p, x)),
      share: G.vShare(p, x),
      later,
      menu,
    }
  })
  const stable = p.mods.some((m) => m.on)
    ? G.stableNow(p)
    : null
  return {
    name: p.name,
    stable,
    q: state.q,
    sel: (STATUS.find((o) => o[0] === sel) ?? STATUS[0])?.[1] ?? '',
    total: shown.length,
    count: shown.length === p.versions.length
      ? G.plural(p.versions.length, 'version')
      : `${shown.length} of ${p.versions.length}`,
    rows,
  }
})
function pickStatus(label: string): void {
  const o = STATUS.find((x) => x[1] === label)
  if (o) {
    list.value = {
      ...list.value,
      x: { ...list.value.x, v: o[0] },
    }
  }
}
</script>

<template>
  <UiPage v-if="v" id="mods-versions">
    <template #bar>
      <UiPageBar icon="clock" :title="`Versions of ${v.name}`" :count="v.count">
        <template v-if="v.stable !== null" #chips>
          <UiStatus v-if="v.stable" kind="ok" label="Tested stable" />
          <UiStatus v-else kind="warn" label="Not tested yet" />
        </template>
        <template #actions>
          <PageActs :buttons="[{ label: 'Create version…', kind: 'sec', act: 'vCreateNew', icon: 'plus' }]" />
        </template>
        <template #search>
          <UiSearch
            :model-value="v.q" label="Search versions" ph="Search versions"
            @update:model-value="inp('fbq', $event ?? '', { fb: 'vers' })"
          />
        </template>
        <template #filters>
          <UiSelect :model-value="v.sel" :opts="STATUS.map((o) => o[1])" label="Status" @update:model-value="pickStatus" />
        </template>
      </UiPageBar>
    </template>

    <RecSnack where="mods" />

    <UiGroup title="Versions" :parts="LIST" :foldable="false">
      <UiColumns
        v-model="list"
        :cols="{
          name: { label: 'Version', sort: 't' },
          meta0: { label: 'FPS', sort: 'fps' },
          meta1: { label: 'Status', sort: 'state' },
          meta2: { label: 'Size', sort: 'size' },
        }"
      />
      <UiRow v-for="r in v.rows" :key="r.id" :name="r.name" :sub="r.sub" :meta="[r.fps]">
        <template #lead><UiIcon :name="r.cur ? 'ok' : 'off'" /></template>
        <template #tags><UiTag v-if="r.cur" label="Current" tone="acc" /></template>
        <template #meta1>
          <UiStatus v-if="r.st === 'pass'" kind="ok" label="Stable" />
          <UiStatus v-else-if="r.st === 'fail'" kind="err" label="Crashed" />
          <UiStatus v-else kind="off" label="Not tested" />
        </template>
        <template #meta2><UiTip :tip="r.share" edge="l" :data-tour="r.share.startsWith('Shared') ? 'shared-size' : undefined">{{ r.size }}</UiTip></template>
        <template #acts>
          <UiButton
            v-if="!r.cur" kind="sec" sm :icon="r.later ? 'redo' : 'undo'" :label="r.later ? 'Use this version' : 'Restore'"
            act="vRevert" :arg="r.id"
          />
          <UiButton kind="ghost" sm icon="camera" label="Compare" act="nav" arg="pics" />
          <UiMore v-if="!r.cur" :items="r.menu" title="More: delete this version" tour="version-more" />
        </template>
      </UiRow>
      <UiEmpty v-if="!v.rows.length" text="No version matches." />
    </UiGroup>
    <UiPager v-model:page="page" v-model:size="size" :total="v.total" />
  </UiPage>
</template>
