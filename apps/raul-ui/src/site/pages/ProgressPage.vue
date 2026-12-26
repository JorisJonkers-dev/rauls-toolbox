<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The progress of every track, or of one: a card for the track, then one for each of its parts. Under the tracks stands
     what is counted apart from them, in the same cards. -->
<script setup lang="ts">
import { computed } from 'vue'
import { UiEmpty } from '../../ui'
import { useSite } from '../data'
import MissingPage from '../parts/MissingPage.vue'
import StageCard from '../parts/StageCard.vue'
import StageLegend from '../parts/StageLegend.vue'
import TrackCards from '../parts/TrackCards.vue'
import { to } from '../route'
import { day } from '../words'

const p = defineProps<{ only?: string | undefined }>()
const site = useSite()
const all = computed(() => site.progress?.tracks ?? [])
const one = computed(() => all.value.find((track) => track.id === p.only))
const shown = computed(() => one.value
  ? [one.value]
  : all.value)

/* there is something to say about where code came from when a feature has a source */
const ported = computed(() => site.progress?.sources?.some((source) => source.id !== undefined))

/* the picture that tally draws of the days of one track; a track with a few days has none */
function trend(theme: string): string | undefined {
  return site.files.find((file) => file === `progress/${one.value?.id}/trend-${theme}.svg`)
}
const overTime = computed(() => ({
  light: trend('light'),
  dark: trend('dark'),
}))
</script>

<template>
  <MissingPage v-if="only && !one" />
  <template v-else>
    <nav v-if="one" class="s-crumbs" aria-label="The pages above"><a :href="to('progress')">Progress</a></nav>
    <h1>{{ one ? one.title : 'Progress' }}</h1>
    <p v-if="!one" class="s-lead">
      What works today. Every number is counted from the list of features and the tests that check them.
    </p>
    <p v-if="!one && ported"><a :href="to('sources')">Where the code comes from</a></p>
    <UiEmpty v-if="!all.length" text="The progress has not been counted yet." />

    <section v-for="track in shown" :key="track.id">
      <template v-if="one">
        <p v-if="track.summary" class="s-lead">{{ track.summary }}</p>
        <StageCard :counts="track.counts" :of="track.title" />
        <h2 v-if="track.capabilities.length">Its parts</h2>
      </template>
      <StageCard
        v-else class="s-track" :counts="track.counts" :of="track.title" :title="track.title" :summary="track.summary"
        :href="to('progress', track.id)"
      />
      <TrackCards :track="track" />
    </section>

    <template v-if="!one">
      <section v-for="group in site.progress?.apart" :key="group.id">
        <StageCard class="s-track" :counts="group.counts" :of="group.title" :title="group.title" :summary="group.summary" />
        <TrackCards :track="group" apart />
      </section>
    </template>

    <!-- beside the picture over time stands what its colours mean -->
    <div v-if="one ? one.counts.total : all.length" :class="{ 's-pair': overTime.light }">
      <section v-if="overTime.light">
        <h2>Over time</h2>
        <picture>
          <source :srcset="overTime.dark" media="(prefers-color-scheme: dark)">
          <img :src="overTime.light" alt="How many of the features that are known today were built on each day">
        </picture>
      </section>
      <StageLegend />
    </div>
    <p v-if="site.progress && !site.progress.results" class="s-small s-gap">No test results yet, so nothing counts as proven.</p>
    <p v-if="site.progress?.date" class="s-small s-gap">Counted on {{ day(site.progress.date) }}.</p>
  </template>
</template>
