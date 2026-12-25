<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What comes next: the next version of each product with its features and its work, later ones short, and how much is
     not planned yet. No day stands here, because nobody can promise one. -->
<script setup lang="ts">
import type { PlannedVersion, Product } from '../data'
import { computed } from 'vue'
import { UiEmpty } from '../../ui'
import { useSite } from '../data'
import StageMark from '../parts/StageMark.vue'
import TitleText from '../parts/TitleText.vue'
import { to } from '../route'
import { count, plainTitle } from '../words'

const site = useSite()
const products = computed(() => (site.roadmap?.products ?? []).map((product: Product) => {
  const open = product.versions.filter((version) => !version.finished)
  return {
    ...product,
    next: open[0],
    later: open.slice(1),
    finished: product.versions.filter((version) => version.finished).reverse(),
  }
}))
const waiting = computed(() =>
  (site.roadmap?.tracks ?? []).filter((track) => track.not_planned + track.without_version > 0))

function split(version: PlannedVersion): { open: PlannedVersion['issues']; done: PlannedVersion['issues'] } {
  return {
    open: version.issues.filter((one) => !one.done),
    done: version.issues.filter((one) => one.done),
  }
}

/* what is in a later version, in a few words */
function short(version: PlannedVersion): string {
  const features = version.features.length > 0 && count(version.features.length, 'feature')
  const work = version.issues.length > 0 && count(version.issues.length, 'piece', 'pieces').concat(' of work')
  return [features, work].filter(Boolean).join(', ') || 'Nothing is written down for it yet'
}

function issue(number: number): string {
  return `${site.roadmap?.repository}/issues/${number}`
}
</script>

<template>
  <h1>Roadmap</h1>
  <p class="s-lead">What comes next, in order. There are no days here: a version is ready when it is ready.</p>
  <UiEmpty v-if="!products.length" text="The roadmap has not been written yet." />

  <section v-for="product in products" :key="product.id">
    <h2>{{ product.title }}</h2>
    <UiEmpty v-if="!product.versions.length" text="No version is planned yet." />

    <article v-if="product.next" class="s-panel">
      <p class="s-kicker">Next</p>
      <h3>{{ product.title }} {{ product.next.version }}</h3>
      <p v-if="product.next.summary">{{ product.next.summary }}</p>
      <p v-if="!product.next.issues.length && !product.next.features.length" class="s-quiet">Nothing is written down for it yet.</p>
      <template v-if="product.next.features.length">
        <h4>What you get</h4>
        <ul class="s-list">
          <li v-for="(feature, i) in product.next.features" :key="i">
            <span><TitleText :title="feature.title" /></span><StageMark :stage="feature.stage" />
          </li>
        </ul>
      </template>
      <template v-if="product.next.issues.length">
        <h4>The work</h4>
        <p class="s-quiet">{{ split(product.next).done.length }} of {{ count(product.next.issues.length, 'piece', 'pieces') }} done</p>
        <ul class="s-list">
          <li v-for="one in split(product.next).open" :key="one.number">
            <a :href="issue(one.number)"><bdi>{{ plainTitle(one.title) }}</bdi></a>
          </li>
        </ul>
        <details v-if="split(product.next).done.length">
          <summary>What is done already</summary>
          <ul class="s-list">
            <li v-for="one in split(product.next).done" :key="one.number">
              <a :href="issue(one.number)"><bdi>{{ plainTitle(one.title) }}</bdi></a>
            </li>
          </ul>
        </details>
      </template>
    </article>

    <template v-if="product.later.length">
      <h3>After that</h3>
      <ul class="s-rows">
        <li v-for="version in product.later" :key="version.version">
          <b>{{ product.title }} {{ version.version }}</b>
          <span>{{ version.summary }} <span class="s-quiet">{{ short(version) }}.</span></span>
        </li>
      </ul>
    </template>
    <template v-if="product.finished.length">
      <h3>Finished</h3>
      <ul class="s-rows">
        <li v-for="version in product.finished" :key="version.version">
          <b>{{ product.title }} {{ version.version }}</b>
          <span>{{ version.summary }} <span class="s-quiet">{{ short(version) }}.</span></span>
        </li>
      </ul>
    </template>
  </section>

  <section v-if="waiting.length">
    <h2>Not planned yet</h2>
    <p class="s-quiet">Features that are on the list and that no version holds.</p>
    <ul class="s-rows">
      <li v-for="track in waiting" :key="track.id">
        <b><a :href="to('progress', track.id)">{{ track.title }}</a></b>
        <span>
          {{ count(track.not_planned, 'feature') }} not planned yet<!--
          --><template v-if="track.without_version">, {{ track.without_version }} planned without a version</template>
        </span>
      </li>
    </ul>
  </section>
</template>
