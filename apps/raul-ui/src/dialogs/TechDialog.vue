<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Technical info: the versions and rules the Toolbox runs with. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiDialog, UiKv } from '../ui'

const v = computed(() => {
  tick()
  const rows = G.techModel()
  return {
    items: rows.map(([l, x, m]): [string, string, boolean] => [l, x, !!m]),
  }
})
</script>

<template>
  <UiDialog title="Technical info" @close="act('dlgClose')">
    <UiKv :items="v.items" />
    <template #actions><UiButton kind="primary" label="Close" act="dlgClose" /></template>
  </UiDialog>
</template>
