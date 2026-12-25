<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The progress of every track, or of one: a bar for the track, then a card for each of its parts. -->
<script setup lang="ts">
import type { Track } from '../data'
import { computed } from 'vue'
import { UiEmpty } from '../../ui'
import { useSite } from '../data'
import MissingPage from '../parts/MissingPage.vue'
import StageBar from '../parts/StageBar.vue'
import StageLegend from '../parts/StageLegend.vue'
import TrackCards from '../parts/TrackCards.vue'
import { to } from '../route'
import { day, nOfM, notes } from '../words'

const p = defineProps<{ only?: string | undefined }>()
const site = useSite()
const all = computed(() => site.progress?.tracks ?? [])
const one = computed(() => all.value.find((track) => track.id === p.only))
const shown = computed(() => one.value
  ? [one.value]
  : all.value)

/* there is something to say about where code came from when a feature has a source */
const ported = computed(() => site.progress?.sources?.some((source) => source.id !== undefined))

/* the picture that tally draws of the days so far; a new site has none */
function trend(track: Track, theme: string): string | undefined {
  return site.files.find((file) => file === `progress/${track.id}/trend-${theme}.svg`)
}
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
      <h2 v-if="!one"><a :href="to('progress', track.id)">{{ track.title }}</a></h2>
      <p v-if="track.summary" :class="one ? 's-lead' : 's-quiet'">{{ track.summary }}</p>
      <StageBar :counts="track.counts" :of="track.title" />
      <p class="s-count">
        <b>{{ nOfM(track.counts) }}</b> built<template v-if="notes(track.counts).length">, {{ notes(track.counts).join(', ') }}</template>
      </p>
      <h2 v-if="one">Its parts</h2>
      <TrackCards :track="track" />
      <template v-if="one && trend(track, 'light')">
        <h2>Over time</h2>
        <picture>
          <source :srcset="trend(track, 'dark')" media="(prefers-color-scheme: dark)">
          <img :src="trend(track, 'light')" alt="How many of the features that are known today were built on each day">
        </picture>
      </template>
    </section>

    <StageLegend v-if="all.length" />
    <p v-if="site.progress && !site.progress.results" class="s-small">No test results yet, so nothing counts as proven.</p>
    <p v-if="site.progress?.date" class="s-small">Counted on {{ day(site.progress.date) }}.</p>
  </template>
</template>
