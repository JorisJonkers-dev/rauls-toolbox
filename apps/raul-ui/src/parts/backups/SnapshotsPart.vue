<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The backups of the lists of the open profile: those that Raul makes before a change, those that the player made, and those that
     Mod Organizer 2 left. One is put back after a plan, and the state before is a new backup, at the top of the list. A saved
     version is a backup too; it is opened again on its own page. -->
<script setup lang="ts">
import type { OutcomeOf } from '../../service'
import type { ListState, MenuItem, RowParts } from '../../ui'
import { computed, ref } from 'vue'
import { newList, sortRows, UiButton, UiColumns, UiEmpty, UiGroup, UiIcon, UiMore, UiRow, UiTag, UiText } from '../../ui'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { dateOf, sizeOf } from '../words'

type Line = OutcomeOf<'backup_list'>['snapshots'][number]
const LIST: RowParts = {
  lead: '24px',
  tags: '190px',
  meta: ['60px', '80px'],
  acts: '150px',
  menu: true,
}
const WHAT = 'A backup holds the mod list, the load order and the settings files of the profile. The files of the mods are not copied.'

const opened = useOpened()
const found = useOfProfile(opened, 'backup_list', () => ({}))
const versions = useOfProfile(opened, 'profile_versions_list', () => ({}))
const list = ref<ListState>(newList({ s: 'made', d: 'desc' }))
const rows = computed(() => sortRows(found.value?.snapshots ?? [], list.value, {
  made: (one) => one.created_unix,
  files: (one) => one.files,
  size: (one) => one.bytes,
}))
/* the saved version that a pinned backup belongs to: both have the time that it was made */
function versionOf(one: Line): string | null {
  return one.pinned
    ? versions.value?.versions.find((version) => version.saved_at === one.created_unix)?.name ?? null
    : null
}
const when = (one: Line): string => dateOf(one.created_unix)
function subOf(one: Line): string | undefined {
  if (one.problem) return `It cannot be read: ${one.problem}`
  return one.source === 'mo2'
    ? 'Made by Mod Organizer 2'
    : undefined
}
function menuOf(one: Line): MenuItem[] {
  if (one.source === 'mo2' || versionOf(one) !== null) return []
  return [
    one.pinned
      ? {
          label: 'Do not keep it any longer…',
          icon: 'off',
          run: () => changeProfile(opened, 'backup_unpin', { id: one.id }, `Let the backup of ${when(one)} go when it is old?`, { ok: 'Go on' }),
        }
      : {
          label: 'Keep it…',
          icon: 'lock',
          dis: !!one.problem,
          run: () => changeProfile(opened, 'backup_pin', { id: one.id }, `Keep the backup of ${when(one)}?`, { ok: 'Keep it' }),
        },
  ]
}
function restore(one: Line): void {
  changeProfile(opened, 'backup_restore', { id: one.id }, `Put the lists back as on ${when(one)}?`, { ok: 'Put them back' })
}
</script>

<template>
  <PageWait v-if="!found.value" :wait="waitOf(found)" />
  <UiGroup v-else title="Backups of the lists" :parts="LIST" :foldable="false">
    <UiColumns
      v-if="rows.length" v-model="list"
      :cols="{ name: { label: 'Made', sort: 'made' }, meta0: { label: 'Files', sort: 'files' }, meta1: { label: 'Size', sort: 'size' } }"
    />
    <UiRow
      v-for="one in rows" :key="one.id" :name="when(one)" :sub="subOf(one)"
      :meta="[String(one.files), sizeOf(one.bytes)]"
    >
      <template #lead><UiIcon :name="one.problem ? 'warn' : one.pinned ? 'lock' : 'archive'" /></template>
      <template #tags>
        <UiTag v-if="versionOf(one) !== null" :label="`Version ${versionOf(one)}`" tone="acc" />
        <UiTag v-else-if="one.pinned" label="Kept" tone="acc" />
        <UiTag v-if="one.with_saves" label="With saves" />
      </template>
      <template #acts>
        <UiButton v-if="versionOf(one) !== null" kind="ghost" sm label="Open Versions" act="nav" arg="vers" />
        <UiButton v-else kind="sec" sm icon="undo" label="Put back…" :dis="!!one.problem" @click="restore(one)" />
      </template>
      <template #menu>
        <UiMore v-if="menuOf(one).length" :items="menuOf(one)" :title="`Options of the backup of ${when(one)}`" />
      </template>
    </UiRow>
    <UiEmpty v-if="!rows.length" text="No backup yet" :detail="`Raul makes one before it changes the lists, when the last one is older than an hour. ${WHAT}`" />
  </UiGroup>
  <UiText v-if="rows.length" spacing="note" :text="WHAT" />
</template>
