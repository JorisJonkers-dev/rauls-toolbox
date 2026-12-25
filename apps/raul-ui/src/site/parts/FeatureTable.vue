<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Features with their stage and where each belongs. In a narrow window that stands under the title of the feature. -->
<script setup lang="ts">
import type { Feature } from '../data'
import { hints, stageOf } from '../words'
import StageMark from './StageMark.vue'
import TitleText from './TitleText.vue'

/* place: the title of where the feature belongs, and href the page of it, when it has one */
defineProps<{ heading: string; rows: { key: string; feature: Feature; place: string; href?: string }[] }>()
</script>

<template>
  <table class="s-table">
    <thead>
      <tr><th scope="col">Feature</th><th scope="col" class="s-wide">{{ heading }}</th><th scope="col">Stage</th></tr>
    </thead>
    <tbody>
      <tr v-for="row in rows" :key="row.key">
        <th scope="row"><TitleText :title="row.feature.title" /><small class="s-narrow"><TitleText :title="row.place" /></small></th>
        <td class="s-wide">
          <a v-if="row.href" :href="row.href"><TitleText :title="row.place" /></a>
          <TitleText v-else :title="row.place" />
        </td>
        <td>
          <StageMark :stage="row.feature.stage" :words="stageOf(row.feature)" />
          <small v-for="hint in hints(row.feature)" :key="hint">{{ hint }}</small>
        </td>
      </tr>
    </tbody>
  </table>
</template>
