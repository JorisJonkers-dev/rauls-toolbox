<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The backups of the saves of the open profile: those that Raul makes before the game starts and those that the player made. One is
     put back after a plan, and the saves as they were are a new backup, at the top of the list. -->
<script setup lang="ts">
import type { OutcomeOf } from '../../service'
import type { RowParts } from '../../ui'
import { UiButton, UiEmpty, UiGroup, UiIcon, UiRow } from '../../ui'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { dateOf, plural, sizeOf } from '../words'

type Line = OutcomeOf<'saves_backups'>['backups'][number]
const LIST: RowParts = {
  lead: '24px',
  meta: ['80px', '80px'],
  acts: '150px',
}

const opened = useOpened()
const found = useOfProfile(opened, 'saves_backups', () => ({}))
/* one that cannot be read does not say when it was made, and its id does */
function when(one: Line): string {
  return one.created_unix == null
    ? one.id
    : dateOf(one.created_unix)
}
function restore(one: Line): void {
  changeProfile(opened, 'saves_restore', { id: one.id }, `Put the saves back as on ${when(one)}?`, {
    ok: 'Put them back',
    note: 'A save of the same name is replaced, and any other one stays. The saves as they are now become a new backup first, so putting that one back undoes this.',
  })
}
</script>

<template>
  <PageWait v-if="!found.value" :wait="waitOf(found)" />
  <UiGroup v-else title="Backups of the saves" :parts="LIST" :foldable="false">
    <UiRow
      v-for="one in found.value.backups" :key="one.id" :name="when(one)" :sub="one.problem ? `It cannot be read: ${one.problem}` : undefined"
      :meta="one.problem ? ['', ''] : [plural(one.saves, 'save'), sizeOf(one.bytes)]"
    >
      <template #lead><UiIcon :name="one.problem ? 'warn' : 'archive'" /></template>
      <template #acts><UiButton kind="sec" sm icon="undo" label="Put back…" :dis="!!one.problem" @click="restore(one)" /></template>
    </UiRow>
    <UiEmpty v-if="!found.value.backups.length" text="No backup of the saves yet" detail="Raul makes one before the game starts, when the last one does not have every save." />
  </UiGroup>
</template>
