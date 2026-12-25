<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The parts of a track, a card for each: its title, its bar and "n of m". A card opens the page of its features. -->
<script setup lang="ts">
import type { Track } from '../data'
import { UiEmpty } from '../../ui'
import { to } from '../route'
import { nOfM, notes } from '../words'
import StageBar from './StageBar.vue'

defineProps<{ track: Track }>()
</script>

<template>
  <UiEmpty v-if="!track.capabilities.length" class="s-gap" text="No feature is listed here yet." />
  <ul v-else class="s-cards">
    <li v-for="part in track.capabilities" :key="part.id" class="s-card">
      <div>
        <h3><a :href="to('progress', track.id, part.id)">{{ part.title }}</a></h3>
        <p v-if="part.summary" class="s-quiet">{{ part.summary }}</p>
      </div>
      <div>
        <StageBar :counts="part.counts" :of="part.title" />
        <p class="s-count"><b>{{ nOfM(part.counts) }}</b> built</p>
      </div>
      <p class="s-small">{{ notes(part.counts).join(', ') }}</p>
    </li>
  </ul>
</template>
