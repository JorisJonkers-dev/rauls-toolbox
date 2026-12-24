<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Remove a collection from My collections; the mods installed from it stay. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiDialog, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mlRemoveModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m" :title="m.title" @close="act('dlgClose')">
    <UiText spacing="block" text="The collection leaves My collections. Mods you installed from it stay installed." />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" danger label="Remove collection" act="mlRemoveOk" :arg="m.list" k="dlgok" />
    </template>
  </UiDialog>
</template>
