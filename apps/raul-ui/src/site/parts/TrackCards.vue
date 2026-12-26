<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The parts of a track, a card for each: its title, its percentage, its bar and "n of m". A card opens the page of its
     features. -->
<script setup lang="ts">
import type { Track } from '../data'
import { to } from '../route'
import { notes } from '../words'
import StageBar from './StageBar.vue'
import StageShare from './StageShare.vue'

defineProps<{ track: Track }>()
</script>

<template>
  <ul v-if="track.capabilities.length" class="s-cards">
    <li v-for="part in track.capabilities" :key="part.id" class="s-card">
      <div class="s-card-head">
        <div>
          <h3><a :href="to('progress', track.id, part.id)">{{ part.title }}</a></h3>
          <p v-if="part.summary">{{ part.summary }}</p>
        </div>
        <StageShare :counts="part.counts" />
      </div>
      <StageBar :counts="part.counts" :of="part.title" thin />
      <p v-if="notes(part.counts).length" class="s-note">{{ notes(part.counts).join(', ') }}</p>
    </li>
  </ul>
</template>
