<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The files of the open instance: the free space of its folders, the last change with Undo, and the trash. -->
<script setup lang="ts">
import type { RowParts } from '../../ui'
import { computed, ref } from 'vue'
import TrashDialog from '../../dialogs/TrashDialog.vue'
import { plainText } from '../../service'
import { UiBar, UiButton, UiGroup, UiIcon, UiRow } from '../../ui'
import { undo } from '../change'
import { waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { useRead } from '../reads'
import { plural, sizeOf } from '../words'

const p = defineProps<{ instance: string }>()
const SPACE: RowParts = {
  lead: '24px',
  bar: '220px',
  meta: ['150px'],
}
const KEPT: RowParts = { lead: '24px', acts: 'max-content' }
const space = useRead('game_space', () => ({ instance: p.instance }))
const trash = useRead('instance_trash', () => ({ instance: p.instance }))
const open = ref(false)
const folders = computed(() => space.value
  ? ([
      ['Mods, profiles and LOD', space.value.folder],
      ['Downloads', space.value.downloads],
    ] as const).map(([name, at]) => ({
      name,
      sub: at.problem
        ? plainText(at.problem)
        : at.folder,
      free: typeof at.free_bytes === 'number'
        ? `${sizeOf(at.free_bytes)} free`
        : 'Not known',
      used: typeof at.free_bytes === 'number' && at.total_bytes
        ? 1 - at.free_bytes / at.total_bytes
        : null,
    }))
  : [])
</script>

<template>
  <PageWait v-if="!space.value" :wait="waitOf(space)" />
  <UiGroup v-else :title="space.value.shared ? 'Free space, on the same drive' : 'Free space'" :parts="SPACE" :foldable="false">
    <UiRow v-for="one in folders" :key="one.name" :name="one.name" :sub="one.sub" :meta="[one.free]">
      <template #lead><UiIcon name="drive" /></template>
      <template #bar><UiBar v-if="one.used !== null" :p="one.used" /></template>
    </UiRow>
  </UiGroup>
  <PageWait v-if="!trash.value" :wait="waitOf(trash)" />
  <UiGroup v-else title="Changes" :parts="KEPT" :foldable="false">
    <UiRow
      name="Undo" acts
      :sub="trash.value.changes ? `${plural(trash.value.changes, 'change')} can be taken back, the newest first.` : 'There is no change to take back.'"
    >
      <template #lead><UiIcon name="undo" /></template>
      <template #acts><UiButton sm label="Undo the last change…" :dis="!trash.value.changes" @click="undo(instance)" /></template>
    </UiRow>
    <UiRow
      name="Trash" acts
      :sub="trash.value.files ? `${sizeOf(trash.value.bytes)} in ${plural(trash.value.files, 'file')}, kept so that Undo can put it back.` : 'The trash is empty.'"
    >
      <template #lead><UiIcon name="trash" /></template>
      <template #acts><UiButton sm label="Open the trash…" @click="open = true" /></template>
    </UiRow>
  </UiGroup>
  <TrashDialog v-if="open" :instance="instance" @close="open = false" />
</template>
