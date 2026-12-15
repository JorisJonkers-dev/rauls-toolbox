<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Installing Tale of Two Wastelands, the one body of Setup's TTW step and of the TTW page: the Fallout 3 folder and the
     TTW installer file, each with its search bar; the TTW row with its own Install button; the progress of the install;
     the notice when the storage has no room. The caller passes its state and handles the actions. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { UiButton, UiFindBar, UiFolder, UiIcon, UiNotice, UiPanel, UiRow, UiRows, UiStatus, UiStepProgress } from '../ui'
import { opened } from './folders'
import { FILE_PLACES, FO3_PLACES, stageOf, TTW_GB, TTW_STAGES } from './ttw'

export interface TtwFolder {
  path: string
  state: 'ok' | 'err' | 'run' | 'off'
  /* p: how far the search is (0 to 1), or null when none is running */
  p: number | null
  ok: boolean
}
const p = defineProps<{
  /* id: the prefix of the two folder ids */
  id: string
  fo3: TtwFolder
  file: TtwFolder
  /* watching: Downloads is watched for the file */
  watching: boolean
  /* blocked: the step was pressed too early, what is missing says Required */
  blocked?: boolean | undefined
  ttw: { state: 'none' | 'run' | 'added' | 'update'; ver: string; p: number | null; eta: string }
  /* free: GB free on the storage drive; disabled: Install waits for what is missing */
  free: number
  disabled?: boolean | undefined
  /* nudge: the Install button pulses (the step was pressed too early and Install is what is left) */
  nudge?: boolean | undefined
}>()
const emit = defineEmits<{
  commitFo3: [path: string]
  browseFo3: []
  findFo3: []
  findFile: []
  browseFile: []
  getFile: []
  install: []
  changeStorage: []
  freeUp: []
}>()
const ROW = {
  lead: '24px',
  meta: ['max-content'],
  acts: 'max-content',
}
const room = computed(() => p.free >= TTW_GB)
/* the bar keeps its last place while the work is done */
const last = ref(0)
watch(() => p.ttw.p, (v) => {
  if (v !== null) last.value = v
})
const pct = computed(() => p.ttw.state === 'added'
  ? 100
  : Math.round((p.ttw.p ?? last.value) * 100))
const status = computed(() => ({
  none: ['wait', 'Not installed'],
  run: ['run', 'Installing'],
  added: ['ok', 'Installed'],
  update: ['dl', 'Update available'],
} as const)[p.ttw.state])
</script>

<template>
  <UiPanel>
    <UiFolder
      :id="`${id}-fo3`" label="Fallout 3 · Game of the Year Edition, any drive" :path="fo3.path" :state="fo3.state" find
      @commit="emit('commitFo3', $event)" @browse="emit('browseFo3')" @find="emit('findFo3')" @open="opened(fo3.path)"
    >
      <UiFindBar
        :p="fo3.p" :places="FO3_PLACES" :ok="fo3.ok ? 'Found Fallout 3 in your Steam library' : null"
        :fail="blocked ? 'Required for TTW. Browse for the Fallout 3 folder.' : 'Not found. Browse for the Fallout 3 folder.'"
      />
    </UiFolder>
    <UiFolder
      :id="`${id}-file`" divided label="TTW installer · from the TTW site, free" :path="file.path" :state="file.state" find fixed
      @find="emit('findFile')" @open="opened(file.path)"
    >
      <template #extra>
        <UiButton kind="ghost" sm icon="link" label="Get the file" @click="emit('getFile')" />
        <UiButton kind="ghost" sm icon="folder" title="Browse for the file" @click="emit('browseFile')" />
      </template>
      <UiFindBar
        :p="file.p" :places="FILE_PLACES" :ok="file.ok ? 'Found the TTW installer in Downloads' : null"
        :fail="watching ? 'Watching Downloads for the file…' : blocked ? 'Required for TTW. Download it from the TTW site.' : 'Not found. Download it from the TTW site.'"
      />
    </UiFolder>
    <UiRows divided>
      <UiRow
        :parts="ROW" :name="`Tale of Two Wastelands ${ttw.ver}`"
        :sub="`Fallout 3 inside New Vegas · about ${TTW_GB} GB · about 22 min`"
      >
        <template #lead><UiIcon name="ttw" :size="20" /></template>
        <template #meta0><UiStatus :kind="status[0]" :label="status[1]" /></template>
        <template #acts>
          <UiButton
            v-if="ttw.state === 'none' || ttw.state === 'update'" kind="primary" sm
            :verb="ttw.state === 'update' ? 'update' : 'install'" :dis="disabled" :nudge="nudge" data-tour="ttw-install" @click="emit('install')"
          />
        </template>
      </UiRow>
    </UiRows>
    <UiStepProgress
      v-if="ttw.state === 'run' || (ttw.state === 'added' && last > 0)" :pct="pct" :stages="TTW_STAGES"
      :stage="stageOf(ttw.p ?? last)" :done="ttw.state === 'added'" :right="ttw.eta"
    />
    <UiNotice
      v-if="!room" kind="err"
      :text="`Not enough space: TTW needs ${TTW_GB} GB, the storage has ${free} GB free.`"
      details="Free some space or move the Toolbox storage."
    >
      <template #action><UiButton label="Change storage" @click="emit('changeStorage')" /></template>
      <template #more><UiButton label="Free up space…" @click="emit('freeUp')" /></template>
    </UiNotice>
  </UiPanel>
</template>
