<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Enable a collection: only it, or on top of what is enabled. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiChoice, UiDialog } from '../ui'

const v = computed(() => {
  tick()
  const d = G.U.dlg
  return {
    name: d?.id
      ? G.mlGet(d.id)?.name ?? ''
      : '',
    mode: d?.mode ?? 'only',
  }
})
</script>

<template>
  <UiDialog :title="`Enable ${v.name}`" @close="act('dlgClose')">
    <UiChoice
      :model-value="v.mode" label="How to enable"
      :opts="[['only', 'Only this collection', 'Mods not in this collection will be disabled.'], ['top', 'Add on top of what you have', 'All mods in this collection will be enabled.']]"
      @update:model-value="act('collMode', $event)"
    />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" label="Enable" act="collOnGo" k="dlgok" />
    </template>
  </UiDialog>
</template>
