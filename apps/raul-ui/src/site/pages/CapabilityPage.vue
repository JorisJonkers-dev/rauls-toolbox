<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One part of a track: its numbers, then its features, those that are still to build first. When there are several groups of
     them, a card has a bar for each and leads to it, and each group stands on a card of its own. -->
<script setup lang="ts">
import { computed } from 'vue'
import { useSite } from '../data'
import FeatureTable from '../parts/FeatureTable.vue'
import MissingPage from '../parts/MissingPage.vue'
import StageBar from '../parts/StageBar.vue'
import StageCard from '../parts/StageCard.vue'
import TitleText from '../parts/TitleText.vue'
import { to } from '../route'
import { inOrder, nOfM } from '../words'

const p = defineProps<{ track: string; part: string }>()
const site = useSite()
const track = computed(() => site.progress?.tracks.find((one) => one.id === p.track))
const part = computed(() => track.value?.capabilities.find((one) => one.id === p.part))
const groups = computed(() => (part.value?.feature_sets ?? []).map((set) => ({
  id: `${set.catalogue}.${set.id}`,
  title: set.title,
  counts: set.counts,
  rows: inOrder(set.features).map((feature) => ({ key: `${set.catalogue}.${feature.id}`, feature })),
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
    <StageCard :counts="part.counts" :of="part.title" />
    <template v-if="groups.length > 1">
      <h2>Groups</h2>
      <ul class="s-card s-sets">
        <li v-for="group in groups" :key="group.id">
          <a :href="to('progress', track.id, part.id, group.id)"><TitleText :title="group.title" /></a>
          <StageBar :counts="group.counts" :of="group.title" thin />
          <span class="s-num">{{ nOfM(group.counts) }}</span>
        </li>
      </ul>
    </template>
    <h2 v-if="groups.length">Features</h2>
    <FeatureTable v-if="groups.length === 1" :id="groups[0]?.id" :rows="groups[0]?.rows ?? []" />
    <FeatureTable v-for="group in groups" v-else :id="group.id" :key="group.id" class="s-group" :rows="group.rows">
      <div class="s-card-head">
        <h3><TitleText :title="group.title" /></h3>
        <p class="s-num">{{ nOfM(group.counts) }}</p>
      </div>
      <StageBar :counts="group.counts" :of="group.title" thin />
    </FeatureTable>
  </template>
</template>
