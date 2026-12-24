<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The picture of an install option shown full size, over the dialog that opened it. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiZoom } from '../ui'

const m = computed(() => {
  tick()
  return G.zoomModel()
})
</script>

<template>
  <UiZoom v-if="m" v-bind="m" @close="act('zoomClose')" />
</template>
