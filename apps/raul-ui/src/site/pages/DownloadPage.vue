<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The releases with their files and their notes, the newest first; without a release the page says so and offers nothing. -->
<script setup lang="ts">
import { computed } from 'vue'
import { UiEmpty, UiTag } from '../../ui'
import { useSite } from '../data'
import { MarkdownText } from '../parts/MarkdownText'
import { to } from '../route'
import { day, size } from '../words'

const site = useSite()
/* the newest release of each product is open, older ones are folded */
const releases = computed(() => site.releases.map((release, i) => ({
  ...release,
  newest: site.releases.findIndex((other) => other.product === release.product) === i,
})))
</script>

<template>
  <h1>Download</h1>
  <template v-if="!releases.length">
    <UiEmpty text="There is no release yet." detail="When there is one, its files and its notes are on this page." />
    <p>Until then, <a :href="to('progress')">the progress</a> shows what works and <a :href="to('roadmap')">the roadmap</a> what comes next.</p>
  </template>
  <p v-else class="s-lead">The releases of the project, the newest first. You need your own copy of the game.</p>

  <details v-for="release in releases" :key="release.tag" class="s-panel s-release" :open="release.newest">
    <summary>
      <h2>{{ release.title }}</h2>
      <UiTag v-if="release.prerelease" label="Test version" tone="warn" />
      <span class="s-quiet">{{ day(release.date) }}</span>
    </summary>
    <p v-if="!release.files.length" class="s-quiet">This release has no file to download.</p>
    <ul v-else class="s-files">
      <li v-for="file in release.files" :key="file.url">
        <a :href="file.url">{{ file.name }}</a> <span class="s-quiet">{{ size(file.bytes) }}</span>
        <p v-if="file.digest"><code>{{ file.digest }}</code></p>
      </li>
    </ul>
    <h3>What is new</h3>
    <p v-if="!release.notes.length" class="s-quiet">Nothing is written down about it.</p>
    <MarkdownText v-else :text="release.notes" :shift="2" />
  </details>
</template>
