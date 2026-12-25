<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One part of a track: a bar for each group of features, then all its features, those that are not built first. -->
<script setup lang="ts">
import { computed } from 'vue'
import { useSite } from '../data'
import FeatureTable from '../parts/FeatureTable.vue'
import MissingPage from '../parts/MissingPage.vue'
import StageBar from '../parts/StageBar.vue'
import TitleText from '../parts/TitleText.vue'
import { to } from '../route'
import { inOrder, nOfM, notes } from '../words'

const p = defineProps<{ track: string; part: string }>()
const site = useSite()
const track = computed(() => site.progress?.tracks.find((one) => one.id === p.track))
const part = computed(() => track.value?.capabilities.find((one) => one.id === p.part))
const rows = computed(() => inOrder(part.value?.feature_sets ?? []).map(({ set, feature }) => ({
  key: `${set.catalogue}.${feature.id}`,
  feature,
  place: set.title,
})))
</script>

<template>
  <MissingPage v-if="!track || !part" />
  <template v-else>
    <nav class="s-crumbs" aria-label="The pages above">
      <a :href="to('progress')">Progress</a> / <a :href="to('progress', track.id)">{{ track.title }}</a>
    </nav>
    <h1>{{ part.title }}</h1>
    <p v-if="part.summary" class="s-lead">{{ part.summary }}</p>
    <p><b>{{ nOfM(part.counts) }}</b> features are built<template v-if="notes(part.counts).length">, {{ notes(part.counts).join(', ') }}</template>.</p>
    <ul class="s-sets">
      <li v-for="set in part.feature_sets" :key="`${set.catalogue}.${set.id}`">
        <span><TitleText :title="set.title" /></span>
        <StageBar :counts="set.counts" :of="set.title" />
        <span class="s-num">{{ nOfM(set.counts) }}</span>
      </li>
    </ul>
    <h2>Features</h2>
    <FeatureTable heading="Group" :rows="rows" />
  </template>
</template>
