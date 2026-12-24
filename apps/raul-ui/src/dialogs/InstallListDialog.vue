<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install a collection into the profile: what it adds and what stays, and, when some mods have recommended install
     options, whether to use them for all or to be asked for each. -->
<script setup lang="ts">
import type { KvItem } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiChoice, UiDialog, UiKv } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mlInstallModel(d)
    : null
})
const kv = computed((): KvItem[] => m.value?.kv ?? [])
</script>

<template>
  <UiDialog v-if="m" :title="m.title" size="wide" @close="act('dlgClose')">
    <UiKv :items="kv" />
    <UiChoice v-if="m.opts" :model-value="m.cur" label="Install options" :opts="m.opts" @update:model-value="act('mlFm', $event)" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" icon="dl" label="Install" act="mlGo" k="dlgok" />
    </template>
  </UiDialog>
</template>
