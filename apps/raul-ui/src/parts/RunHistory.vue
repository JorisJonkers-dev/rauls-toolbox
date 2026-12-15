<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The history of the runs of a test, the same table for every page that has one: a filter bar with the version, the
     column header row with the sort, the rows and the pager. The page says what a row shows (a mark or a date at its
     start, its tags, its cells) and by what each column sorts; this part filters, sorts and slices. -->
<script setup lang="ts">
import type { Column, ListState, RowParts } from '../ui'
import { computed, ref, watch } from 'vue'
import {
  newList,
  pageSlice,
  sortRows,
  UiColumns,
  UiEmpty,
  UiFilterBar,
  UiPager,
  UiRow,
  UiRows,
  UiStatus,
  UiTag,
} from '../ui'

export interface HistRow {
  key: string
  name: string
  /* the version the run was made on, for the filter */
  vid: string | null | undefined
  /* lead: a result mark (ok or err), or a text such as the date */
  lead: { mark: 'ok' | 'err' } | { text: string }
  tags: { label: string; tone: 'acc' }[]
  meta: string[]
  /* the value each sortable column sorts by; the name column sorts by name */
  sort: Record<string, string | number>
}
const p = defineProps<{
  parts: RowParts
  cols: Record<string, Column>
  rows: HistRow[]
  versions: [string, string][]
  /* the column the table starts sorted by, newest first */
  by: string
  noun: string
  empty: string
}>()
const list = ref<ListState>(newList({ s: p.by, d: 'desc' }))
const page = ref(0)
const size = ref(10)
watch(list, () => {
  page.value = 0
})
const v = computed(() => {
  const vid = list.value.x.v ?? 'all'
  const own = vid === 'all'
    ? p.rows
    : p.rows.filter((r) => r.vid === vid)
  const keys = [
    ...new Set(p.rows.flatMap((r) => Object.keys(r.sort))),
  ]
  const get: Record<string, (r: HistRow) => string | number> = {
    name: (r) => r.name,
    ...Object.fromEntries(keys.map((k) => [
      k,
      (r: HistRow): string | number => r.sort[k] ?? 0,
    ])),
  }
  const sorted = sortRows(own, list.value, get)
  return {
    shown: pageSlice(sorted, page.value, size.value),
    total: sorted.length,
  }
})
</script>

<template>
  <UiFilterBar v-model="list" :search="false" :sels="[['v', 'Version', versions]]" :count="[v.total, rows.length]" :noun="noun" />
  <UiColumns v-model="list" :parts="parts" :cols="cols" />
  <UiRows>
    <UiRow v-for="r in v.shown" :key="r.key" :parts="parts" :name="r.name" :meta="r.meta" :lead-text="!('mark' in r.lead)">
      <template #lead>
        <UiStatus v-if="'mark' in r.lead" :kind="r.lead.mark" />
        <template v-else>{{ r.lead.text }}</template>
      </template>
      <template #tags><UiTag v-for="t in r.tags" :key="t.label" :label="t.label" :tone="t.tone" /></template>
    </UiRow>
  </UiRows>
  <UiEmpty v-if="!v.shown.length" :text="empty" />
  <UiPager v-model:page="page" v-model:size="size" :total="v.total" />
</template>
