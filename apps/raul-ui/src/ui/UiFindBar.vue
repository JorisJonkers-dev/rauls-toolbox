<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The search bar under a folder field: while looking (p 0..1) it names each place it looks in; then it fills green
     with where the thing was found, or red with what to do. Shares the folder block's space-bar look. -->
<script setup lang="ts">
import { computed } from 'vue'
import UiBar from './UiBar.vue'
import UiStatus from './UiStatus.vue'

const props = defineProps<{ p: number | null; places: string[]; ok?: string | null | undefined; fail: string }>()
const place = computed(() => props.places[Math.min(props.places.length - 1, Math.floor((props.p ?? 0) * props.places.length))] ?? '')
</script>

<template>
  <div class="ui-folder-space" role="status">
    <UiBar v-if="ok && p === null" :segs="[['ok', 1]]" :total="1" />
    <UiBar v-else :p="p ?? 1" :tone="p !== null ? undefined : 'err'" />
    <span class="ui-folder-info">
      <UiStatus v-if="p !== null" kind="run" :label="`Looking in ${place}`" />
      <UiStatus v-else-if="ok" kind="ok" :label="ok" />
      <UiStatus v-else kind="fail" :label="fail" />
    </span>
  </div>
</template>
