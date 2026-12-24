<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The folder picker: the places the Toolbox found, one pick list, then Use this folder. While the drives are scanned
     it shows the loading row and only Other. -->
<script setup lang="ts">
import type { PickItem } from '../ui'
import { computed, onMounted, ref } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiDialog, UiEmpty, UiPickList } from '../ui'

const d = computed(() => {
  tick()
  return G.U.dlg
})
const kind = computed(() => d.value?.kind ?? '')
const isFile = computed(() => kind.value === 'ttwfile')
const title = computed(() => isFile.value
  ? 'Pick the TTW installer file'
  : kind.value.includes('store')
    ? 'Pick a storage folder'
    : kind.value.includes('fo3')
      ? 'Pick the Fallout 3 folder'
      : 'Pick the game folder')
const scanning = computed(() => (d.value?.scan ?? 0) > Date.now())
const items = computed((): PickItem[] => {
  const list = scanning.value
    ? []
    : (G.FOLDERS[kind.value.replace(/^w/, '')] ?? [])
  const icon = kind.value.includes('store')
    ? 'drive'
    : isFile.value ? 'archive' : 'folder'
  return [
    ...list.map(([name, path, , free], i) => ({
      id: String(i),
      icon,
      title: name,
      sub: path,
      path: true,
      meta: free
        ? `${free} GB free`
        : undefined,
    })),
    {
      id: 'other',
      icon: 'folderplus',
      title: isFile.value ? 'Other file…' : 'Other location…',
      sub: 'Opens the system picker',
    },
  ]
})
const sel = ref<string | null>(null)
function pick(id: string | null): void {
  sel.value = id
  if (id === 'other') act('folderOther')
  else if (id !== null) act('folderSel', id)
}
/* the folder in use is chosen when the picker opens */
onMounted(() => {
  const k = kind.value
  const { S } = G
  const cur = k === 'wstore'
    ? S.wiz.store?.path
    : k === 'store'
      ? S.g.storePath
      : k === 'fnv'
        ? S.g.gamePath
        : k === 'fo3'
          ? S.g.fo3Path
          : undefined
  const i = (G.FOLDERS[k.replace(/^w/, '')] ?? []).findIndex(([, p]) => p === cur)
  if (i >= 0) pick(String(i))
})
function ok(): void {
  if (sel.value !== null && sel.value !== 'other') act('folderOk')
}
</script>

<template>
  <UiDialog :title="title" @close="act('dlgClose')">
    <UiEmpty v-if="scanning" text="Looking for copies on your drives…" loading />
    <UiPickList :model-value="sel" :items="items" :label="isFile ? 'Files' : 'Folders'" @update:model-value="pick" @choose="pick($event); ok()" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" @click="act('dlgClose')" />
      <UiButton kind="primary" :label="isFile ? 'Use this file' : 'Use this folder'" :dis="sel === null || sel === 'other'" @click="ok" />
    </template>
  </UiDialog>
</template>
