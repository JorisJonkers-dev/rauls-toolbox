<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Storage: where mods, LOD and backups live. One question and the shared folder block, in the step's card. Next pressed with no folder marks it Required. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiFolder, UiNotice, UiPanel, UiStepNav } from '../ui'
import { useRequired } from './required'

const NEED = 30
const store = computed(() => {
  tick()
  return G.S.wiz.store ?? null
})
const { blocked, press } = useRequired(() => !!store.value)
const low = computed(() => !!store.value && store.value.free < 20)
/* a typed path: the free room comes from the drive it is on (the demo knows three drives) */
function typed(path: string): void {
  if (!path) {
    G.S.wiz.store = null
  } else {
    const drive = path.slice(0, 2).toUpperCase()
    const known = (G.FOLDERS.store ?? []).find(([, p]) => p.slice(0, 2).toUpperCase() === drive)
    G.S.wiz.store = { path, free: known?.[3] ?? 142 }
  }
  G.commit()
}
/* the app opens the folder in the file manager; the demo says so */
function opened(): void {
  G.toast(`Opened ${store.value?.path ?? ''} in the file manager`)
  G.commit()
}
</script>

<template>
  <UiPanel>
    <UiFolder
      id="wstore" label="Storage folder · Mods, LOD and backups, never the game folder" :path="store?.path ?? ''"
      :state="store ? 'ok' : blocked ? 'err' : 'off'" :why="store ? undefined : blocked ? 'Required' : 'Type a folder, or Browse for one.'"
      :space="store ? { free: store.free, need: NEED, total: G.driveSize(store.path) } : undefined"
      @commit="typed" @browse="act('pickFolder', 'wstore')" @open="opened"
    />
    <UiNotice v-if="low" kind="warn" inline text="Low on space. TTW and a High LOD may not fit." />
  </UiPanel>
  <UiStepNav :ready="!!store" @back="act('wizBack')" @next="act('wizNext')" @blocked="press" />
</template>
