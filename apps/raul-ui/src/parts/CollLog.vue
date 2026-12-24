<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Run log of a collection: what happened to each mod of the last run, failures and manual items first, with a
     search and a filter. Retry on a failed mod installs it again. -->
<script setup lang="ts">
import type { InstallRun } from '../legacy'
import type { Coll } from './collection'
import { computed } from 'vue'
import { G, tick } from '../made-up'
import {
  hit,
  pageSlice,
  UiButton,
  UiEmpty,
  UiFilterBar,
  UiIcon,
  UiPager,
  UiRow,
  UiRows,
  UiSelect,
  UiText,
} from '../ui'
import { legacyList, legacyPaging } from './lists'

const p = defineProps<{ coll: Coll; run: InstallRun | null }>()
const list = legacyList('rl', { s: '', d: 'asc' })
const paging = legacyPaging('rl')
const RUNS = ['This run', 'Yesterday 21:40', '2 Dec 19:12']
/* what each kind of line looks like: its icon and the colour of it */
const LEG: Record<string, [string, 'ok' | 'warn' | 'err' | 'info']> = {
  ok: ['ok', 'ok'],
  there: ['ok', 'info'],
  fail: ['err', 'err'],
  hand: ['hand', 'warn'],
}
const v = computed(() => {
  tick()
  const { L, c } = p.coll
  const r = p.run ?? (G.S.g.scen.runSample
    ? G.sampleRun(L, c)
    : null)
  if (!r) return null
  const name = (id: string): string => L.mods.find((m) => m.id === id)?.name ?? id
  const ents = Object.entries(r.done)
  const ok = ents.filter(([, x]) => x === 'ok').map((e) => e[0])
  const fl = ents.filter(([, x]) => x === 'failed').map((e) => e[0])
  const hand = L.mods.filter((m) => m.src === 'manual' && c.st.get(m.id) !== 'present').map((m) => m.id)
  const there = L.mods.filter((m) => c.st.get(m.id) === 'present' && !ok.includes(m.id)).map((m) => m.id)
  const rows: [kind: string, id: string, why: string][] = [
    ...fl.map((id): [string, string, string] => ['fail', id, r.fail?.[id] ?? 'The file did not match the expected checksum']),
    ...hand.map((id): [string, string, string] => ['hand', id, 'Download this one by hand']),
    ...ok.map((id): [string, string, string] => ['ok', id, 'Downloaded and installed']),
    ...there.slice(0, 8).map((id): [string, string, string] => ['there', id, 'Already in your downloads']),
  ]
  const s = list.value
  const all = rows.filter((x) => (s.f === 'all' || x[0] === s.f) && hit(s.q, name(x[1]), x[2]))
  const shown = pageSlice(all, paging.page.value, paging.size.value)
  const chips: [string, string, number][] = [
    ['all', 'All', rows.length],
    ['ok', 'Downloaded', ok.length],
    ['there', 'Already there', there.length],
    ['fail', 'Failed', fl.length],
    ['hand', 'Manual action', hand.length],
  ]
  const t0 = 14 * 60 + 2
  const two = (n: number): string => String(n).padStart(2, '0')
  return {
    sample: !!r.sample,
    chips,
    when: `Today ${new Date(r.t ?? Date.now()).toTimeString().slice(0, 5)} · ${r.mins ?? 3} min`,
    total: all.length,
    rows: shown.map(([kind, id, why], i) => ({
      key: `${kind}${id}`,
      kind,
      icon: LEG[kind]?.[0] ?? 'ok',
      tone: LEG[kind]?.[1],
      name: name(id),
      why,
      time: `${two(Math.floor((t0 + i) / 60))}:${two((t0 + i) % 60)}`,
      retry: kind === 'fail'
        ? id
        : '',
    })),
    run: G.U.rlRun,
  }
})
const run = computed({
  get: () => v.value?.run ?? RUNS[0] ?? '',
  set: (x) => {
    G.U.rlRun = x
    G.render()
  },
})
</script>

<template>
  <UiEmpty v-if="!v" text="No run yet. Install the collection to see what happened." />
  <template v-else>
    <UiSelect v-if="v.sample" v-model="run" :opts="RUNS" label="Run" />
    <UiFilterBar v-model="list" ph="Search the run" label="Search the run" :chips="v.chips" />
    <UiText spacing="note" :text="v.when" />
    <UiRows v-if="v.rows.length">
      <UiRow
        v-for="r in v.rows" :key="r.key" :parts="{ lead: '24px', meta: ['56px'], acts: '120px' }" :name="r.name" :sub="r.why"
        :meta="[r.time]"
      >
        <template #lead><UiIcon :name="r.icon" :size="16" :tone="r.tone" /></template>
        <template #acts><UiButton v-if="r.retry" kind="sec" sm label="Retry" act="mlRetry" :arg="r.retry" /></template>
      </UiRow>
    </UiRows>
    <UiEmpty v-else text="Nothing here." />
    <UiPager v-model:page="paging.page.value" v-model:size="paging.size.value" :total="v.total" />
  </template>
</template>
