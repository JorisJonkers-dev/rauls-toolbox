<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The frame of the site: the header with its sections, the page of the address, and the foot. -->
<script setup lang="ts">
import { computed, nextTick, useTemplateRef, watchEffect } from 'vue'
import { UiIcon, UiNotice } from '../ui'
import { useSite } from './data'
import CapabilityPage from './pages/CapabilityPage.vue'
import DownloadPage from './pages/DownloadPage.vue'
import ProgressPage from './pages/ProgressPage.vue'
import RoadmapPage from './pages/RoadmapPage.vue'
import MissingPage from './parts/MissingPage.vue'
import { to, useRoute } from './route'

const REPOSITORY = 'https://github.com/JorisJonkers-dev/rauls-toolbox'
const SECTIONS = [
  { id: 'progress', title: 'Progress' },
  { id: 'roadmap', title: 'Roadmap' },
  { id: 'download', title: 'Download' },
]

const site = useSite()
const main = useTemplateRef<HTMLElement>('main')

/* a new page starts at its top, and a screen reader goes on there */
const route = useRoute(() => {
  void nextTick(() => {
    scrollTo(0, 0)
    main.value?.focus({ preventScroll: true })
  })
})
const section = computed(() => route.value[0] ?? 'progress')
/* what the page of the address is, and what it gets */
const page = computed(() => {
  const [, first, second, ...more] = route.value
  if (more.length) return { is: MissingPage, props: {} }
  if (section.value === 'progress') {
    return first && second
      ? {
          is: CapabilityPage,
          props: { track: first, part: second },
        }
      : {
          is: ProgressPage,
          props: { only: first },
        }
  }
  if (section.value === 'roadmap' && !first) return { is: RoadmapPage, props: {} }
  if (section.value === 'download' && !first) return { is: DownloadPage, props: {} }
  return { is: MissingPage, props: {} }
})
const plainPages = computed(() => site.files.includes('progress/index.html'))
const tools = computed(() => site.files.includes('progress/tooling/index.html'))

watchEffect(() => {
  const title = SECTIONS.find((one) => one.id === section.value)?.title
  document.title = [title, "Raul's Toolbox"].filter(Boolean).join(' - ')
})
</script>

<template>
  <a class="s-skip" href="#main" @click.prevent="main?.focus()">Go to the text</a>
  <header class="s-head">
    <div class="s-head-in">
      <a class="s-brand" :href="to()"><UiIcon name="app" :size="24" /> Raul's Toolbox</a>
      <nav aria-label="Sections">
        <a v-for="one in SECTIONS" :key="one.id" :href="to(one.id)" :aria-current="one.id === section ? 'page' : undefined">{{ one.title }}</a>
      </nav>
    </div>
  </header>
  <main id="main" ref="main" class="s-main" tabindex="-1">
    <UiNotice v-if="site.madeUp" class="s-gap" inline kind="warn" text="This is an example" details="Every number, title and release here is made up." />
    <component :is="page.is" v-bind="page.props" />
  </main>
  <footer class="s-foot">
    <div class="s-foot-in">
      <p>
        <a :href="REPOSITORY">The project on GitHub</a>
        <a v-if="plainPages" href="./progress/">The progress as plain pages</a>
        <a v-if="tools" href="./progress/tooling/">The project's own tools</a>
      </p>
      <p>
        Unofficial. Not affiliated with, endorsed by or sponsored by Bethesda Softworks, ZeniMax Media, Obsidian
        Entertainment or Microsoft. It contains no game content: you need your own copy of Fallout: New Vegas.
      </p>
    </div>
  </footer>
</template>
