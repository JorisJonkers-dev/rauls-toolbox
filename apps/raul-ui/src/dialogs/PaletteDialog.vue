<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Search or go to (Ctrl K): pages, actions, profiles and mods. The legacy state holds the text and the chosen row and moves
     it with the arrow keys; Enter and a click run the row. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiPalette } from '../ui'

const m = computed(() => {
  tick()
  return G.U.pal
    ? G.palModel()
    : null
})
</script>

<template>
  <UiPalette
    v-if="m" k="palIn" label="Search or go to…" ph="Pages, actions, profiles, mods" :model-value="m.q" :items="m.items"
    :cur="m.i" @update:model-value="inp('palQ', $event)" @go="act('palGo', String($event))" @close="act('scrim')"
  />
</template>
