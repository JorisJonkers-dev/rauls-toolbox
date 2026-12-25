<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A page of the guide, as a file of the repository has it. -->
<script setup lang="ts">
import { computed } from 'vue'
import { useSite } from '../data'
import { InlineText, MarkdownText } from '../parts/MarkdownText'
import MissingPage from '../parts/MissingPage.vue'
import { to } from '../route'

const p = defineProps<{ name: string }>()
const site = useSite()
const page = computed(() => site.guide.flatMap((group) => group.pages).find((one) => one.name === p.name))
</script>

<template>
  <MissingPage v-if="!page" />
  <article v-else class="s-text">
    <nav class="s-crumbs" aria-label="The pages above"><a :href="to('guide')">Guide</a></nav>
    <h1>{{ page.title }}</h1>
    <p v-if="page.summary.length" class="s-lead"><InlineText :text="page.summary" /></p>
    <MarkdownText :text="page.text" />
  </article>
</template>
