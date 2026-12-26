<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The parts of a track, a card for each: its title, its percentage, its bar and "n of m". A card opens the page of its
     features. The parts of what is counted apart have no page. -->
<script setup lang="ts">
import type { Apart, Track } from '../data'
import { to } from '../route'
import { NO_LIST, notes } from '../words'
import StageBar from './StageBar.vue'
import StageShare from './StageShare.vue'

defineProps<{ track: Track | Apart; apart?: boolean }>()
</script>

<template>
  <ul v-if="track.capabilities.length" class="s-cards">
    <li v-for="part in track.capabilities" :key="part.id" class="s-card">
      <div class="s-card-head">
        <div>
          <h3>
            <template v-if="apart">{{ part.title }}</template><a v-else :href="to('progress', track.id, part.id)">{{ part.title }}</a>
          </h3>
          <p v-if="part.summary">{{ part.summary }}</p>
        </div>
        <StageShare v-if="part.counts.total" :counts="part.counts" />
      </div>
      <p v-if="!part.counts.total" class="s-none">{{ NO_LIST }}</p>
      <template v-else>
        <StageBar :counts="part.counts" :of="part.title" thin />
        <p v-if="notes(part.counts).length" class="s-note">{{ notes(part.counts).join(', ') }}</p>
      </template>
    </li>
  </ul>
</template>
