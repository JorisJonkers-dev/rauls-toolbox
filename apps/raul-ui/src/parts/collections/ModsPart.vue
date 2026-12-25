<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The mods of a list under its headings, in the order in which they go in: whether the open profile has each, where its archive comes
     from, and what to know before. A mod that is not there is got and installed alone, and the page of its file is opened. -->
<script setup lang="ts">
import type { ListState, RowParts } from '../../ui'
import type { ListMod } from './lists'
import { computed, ref } from 'vue'
import { hit, newList, UiButton, UiDetail, UiEmpty, UiFilterBar, UiGroup, UiRow, UiStatus } from '../../ui'
import { FROM, whereOf } from './lists'

const p = defineProps<{ mods: ListMod[]; ready: boolean }>()
const emit = defineEmits<{ get: [mod: ListMod]; page: [mod: string]; answer: [mod: string] }>()
const ROW: RowParts = {
  num: true,
  lead: '24px',
  meta: ['130px', '110px'],
  acts: '110px',
  chev: true,
}
const STATE = {
  present: { kind: 'ok', title: 'In the profile' },
  missing: { kind: 'wait', title: 'Not in the profile yet' },
  skipped: { kind: 'off', title: 'The list leaves it out' },
  unknown: { kind: 'info', title: 'No profile is open to compare it with' },
}
const list = ref<ListState>(newList())
const open = ref<string | null>(null)
function stateOf(mod: ListMod): keyof typeof STATE {
  return mod.state ?? (mod.enabled
    ? 'unknown'
    : 'skipped')
}
const count = (state: string): number => p.mods.filter((one) => stateOf(one) === state).length
const chips = computed((): [string, string, number][] => [
  ['all', 'All', p.mods.length],
  [
    'missing',
    'Missing',
    count('missing'),
  ],
  [
    'present',
    'Installed',
    count('present'),
  ],
  [
    'skipped',
    'Left out',
    count('skipped'),
  ],
])
const found = computed(() => p.mods.filter((one) => hit(list.value.q, one.name) && (list.value.f === 'all' || stateOf(one) === list.value.f)))
/* the headings in the order of the list */
const groups = computed(() => [
  ...new Set(found.value.map((one) => one.group ?? null)),
].map((title) => ({
  title: title ?? 'Without a heading',
  mods: found.value.filter((one) => (one.group ?? null) === title),
})))
</script>

<template>
  <UiFilterBar v-model="list" label="Search the mods of the list" ph="Search mods" :chips="chips" :count="[found.length, mods.length]" noun="mod" />
  <UiGroup v-for="group in groups" :key="group.title" :title="group.title" :parts="ROW">
    <UiRow
      v-for="one in group.mods" :key="one.id" :num="one.position" :name="one.name" :meta="[FROM[one.get.how], one.version ?? '']"
      :dim="!one.enabled" click chev :open="open === one.id" @open="open = open === one.id ? null : one.id"
    >
      <template #lead><UiStatus v-bind="STATE[stateOf(one)]" /></template>
      <template #acts>
        <UiButton v-if="stateOf(one) === 'missing'" kind="sec" sm icon="dl" label="Get it…" :dis="!ready" @click="emit('get', one)" />
      </template>
      <template #detail>
        <UiDetail :items="whereOf(one)">
          <template #acts>
            <UiButton v-if="one.get.page && stateOf(one) === 'missing'" kind="sec" sm icon="ext" label="Open its page…" :dis="!ready" @click="emit('page', one.id)" />
            <UiButton v-if="one.choices" kind="ghost" sm label="Its choices" :dis="!ready" @click="emit('answer', one.id)" />
          </template>
        </UiDetail>
      </template>
    </UiRow>
  </UiGroup>
  <UiEmpty v-if="!found.length" :text="mods.length ? 'No mod of the list is like this.' : 'The list names no mod.'" />
</template>
