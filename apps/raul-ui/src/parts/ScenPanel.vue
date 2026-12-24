<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The test situations (Ctrl+Shift+D): switches that set up a failure or a warning for testing, and two buttons that add
     sample history. The legacy state holds them; this draws them. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiFloat, UiRow, UiRows, UiSwitch } from '../ui'

const rows = computed(() => {
  tick()
  return G.scenModel()
})
</script>

<template>
  <UiFloat title="Test situations" close-title="Close (Ctrl+Shift+D)" @close="act('scenClose')">
    <UiRows>
      <UiRow v-for="r in rows" :key="r.id" :name="r.title" :sub="r.desc" click sw tall @open="act('scen', r.id)">
        <template #sw><UiSwitch :label="r.title" :model-value="r.on" @update:model-value="act('scen', r.id)" /></template>
      </UiRow>
    </UiRows>
    <template #actions>
      <UiButton kind="ghost" sm label="Add play history" act="scenHistory" />
      <UiButton kind="ghost" sm label="TTW update" act="scenTtwUpd" />
    </template>
  </UiFloat>
</template>
