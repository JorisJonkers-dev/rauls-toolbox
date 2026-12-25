<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The pages of the guide in their groups, and a search in all their text. -->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { UiEmpty, UiSearch } from '../../ui'
import { useSite } from '../data'
import { InlineText } from '../parts/MarkdownText'
import { to } from '../route'
import { textOf } from '../words'

const site = useSite()
const wanted = ref('')
const words = computed(() => wanted.value.toLowerCase().split(/\s+/).filter(Boolean))
/* every word has to stand somewhere on the page */
const groups = computed(() => site.guide.map((group) => ({
  ...group,
  pages: group.pages.filter((page) => {
    const text = words.value.length
      ? textOf(page)
      : ''
    return words.value.every((word) => text.includes(word))
  }),
})).filter((group) => group.pages.length))
</script>

<template>
  <h1>Guide</h1>
  <p class="s-lead">
    What Raul can do and how to use it, a page for each thing. Every page says how far it is: planned, partly built or
    built.
  </p>
  <UiEmpty v-if="!site.guide.length" text="There is no page yet." />
  <UiSearch v-else v-model="wanted" label="Search the guide" ph="Search the guide" wide />
  <UiEmpty v-if="site.guide.length && !groups.length" text="No page has all these words." />
  <section v-for="group in groups" :key="group.title">
    <h2>{{ group.title }}</h2>
    <ul class="s-pages">
      <li v-for="page in group.pages" :key="page.name">
        <a :href="to('guide', page.name)">{{ page.title }}</a>
        <p v-if="page.summary.length" class="s-quiet"><InlineText :text="page.summary" /></p>
      </li>
    </ul>
  </section>
</template>
