<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Where the code of the features came from: a bar for each source and one for the project's own work, each with the
     features behind it. The counts are those of tally; a feature says itself which source it has. -->
<script setup lang="ts">
import { computed } from 'vue'
import { UiEmpty } from '../../ui'
import { useSite } from '../data'
import FeatureTable from '../parts/FeatureTable.vue'
import StageBar from '../parts/StageBar.vue'
import StageLegend from '../parts/StageLegend.vue'
import { to } from '../route'
import { count, day, fromSource, nOfM, notes } from '../words'

const site = useSite()
const sources = computed(() => (site.progress?.sources ?? []).map((source) => ({
  ...source,
  /* what stands after the number, as on the progress page */
  more: notes(source.counts).map((note) => `, ${note}`).join(''),
  rows: fromSource(site.progress?.tracks ?? [], source.id).map(({ track, part, set, feature }) => ({
    key: `${track.id}.${set.catalogue}.${feature.id}`,
    feature,
    place: `${track.title}: ${part.title}`,
    href: to('progress', track.id, part.id),
  })),
})))
</script>

<template>
  <nav class="s-crumbs" aria-label="The pages above"><a :href="to('progress')">Progress</a></nav>
  <h1>Where the code comes from</h1>
  <p class="s-lead">
    Some features came here from another project, and count for it also when their code was rewritten since. Each bar
    counts the features of one source, in the stages of the progress. What names no source counts as the project's
    own work. For the readers of the game's files that is not sorted out yet.
  </p>
  <UiEmpty v-if="!sources.length" text="The sources have not been counted yet." />

  <section v-for="source in sources" :key="source.id ?? ''">
    <h2>{{ source.name }}</h2>
    <p v-if="source.license" class="s-quiet">Licence: {{ source.license }}</p>
    <StageBar :counts="source.counts" :of="source.name" />
    <p class="s-count"><b>{{ nOfM(source.counts) }}</b> built{{ source.more }}</p>
    <details>
      <summary>{{ count(source.rows.length, 'feature') }} behind this bar</summary>
      <FeatureTable heading="Part" :rows="source.rows" />
    </details>
  </section>

  <StageLegend v-if="sources.length" />
  <p v-if="site.progress && !site.progress.results" class="s-small">No test results yet, so nothing counts as proven.</p>
  <p v-if="site.progress?.date" class="s-small">Counted on {{ day(site.progress.date) }}.</p>
</template>
