<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The frame of the site: the header with its sections, the page of the address, and the foot. -->
<script setup lang="ts">
import { computed, nextTick, onMounted, useTemplateRef, watchEffect } from 'vue'
import { UiIcon, UiNotice } from '../ui'
import { useSite } from './data'
import CapabilityPage from './pages/CapabilityPage.vue'
import DemoPage from './pages/DemoPage.vue'
import DownloadPage from './pages/DownloadPage.vue'
import EngineDemoPage from './pages/EngineDemoPage.vue'
import GuideIndexPage from './pages/GuideIndexPage.vue'
import GuidePage from './pages/GuidePage.vue'
import HomePage from './pages/HomePage.vue'
import ProgressPage from './pages/ProgressPage.vue'
import RoadmapPage from './pages/RoadmapPage.vue'
import SourcesPage from './pages/SourcesPage.vue'
import { headingId } from './parts/MarkdownText'
import MissingPage from './parts/MissingPage.vue'
import { to, useRoute } from './route'

const REPOSITORY = 'https://github.com/JorisJonkers-dev/rauls-toolbox'
const SECTIONS = [
  { id: 'progress', title: 'Progress' },
  { id: 'roadmap', title: 'Roadmap' },
  { id: 'guide', title: 'Guide' },
  { id: 'demo', title: 'Live demo' },
  { id: 'download', title: 'Download' },
]

const site = useSite()
const main = useTemplateRef<HTMLElement>('main')

/* a new page starts at its top, or at what the address names, and a screen reader goes on there */
const route = useRoute(() => {
  void nextTick(() => {
    main.value?.focus({ preventScroll: true })
    show()
  })
})
function show(): void {
  /* a page of the guide has headings, and a part of a track has groups and features */
  const [first, , heading, row] = route.value
  const id = first === 'guide'
    ? heading && headingId(heading)
    : row
  const at = id
    ? document.getElementById(id)
    : null
  if (at) at.scrollIntoView()
  else scrollTo(0, 0)
}
onMounted(show)

const section = computed(() => route.value[0] ?? '')
/* a page that is reached from a section is not in the header: that section is marked as the one it is in */
function current(id: string): 'page' | 'true' | undefined {
  if (id === section.value) return 'page'
  return id === 'progress' && section.value === 'sources'
    ? 'true'
    : undefined
}
/* what the page of the address is, and what it gets */
const page = computed(() => {
  const [, first, second, ...more] = route.value
  const missing = { is: MissingPage, props: {} }
  if (more.length > (section.value === 'progress'
    ? 1
    : 0)) {
    return missing
  }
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
  if (section.value === 'guide') {
    return first
      ? {
          is: GuidePage,
          props: { name: first },
        }
      : { is: GuideIndexPage, props: {} }
  }
  /* the live demo has two parts; without a name it is that of the engine */
  if (section.value === 'demo' && !second) {
    const part = { engine: EngineDemoPage, raul: DemoPage }[first ?? 'engine']
    return part
      ? { is: part, props: {} }
      : missing
  }
  const single = {
    '': HomePage,
    'roadmap': RoadmapPage,
    'sources': SourcesPage,
    'download': DownloadPage,
  }[section.value]
  return single && !first
    ? { is: single, props: {} }
    : missing
})
const plainPages = computed(() => site.files.includes('progress/index.html'))
const tools = computed(() => site.files.includes('progress/tooling/index.html'))

watchEffect(() => {
  const [, first, second] = route.value
  const track = site.progress?.tracks.find((one) => section.value === 'progress' && one.id === first)
  document.title = [
    track?.capabilities.find((one) => one.id === second)?.title,
    track?.title,
    site.guide.flatMap((group) => group.pages).find((one) => section.value === 'guide' && one.name === first)?.title,
    section.value === 'sources' && 'Where the code comes from',
    section.value === 'demo' && (first === 'raul'
      ? 'Raul'
      : 'The engine'),
    SECTIONS.find((one) => one.id === section.value)?.title,
    "Raul's Toolbox",
  ].filter(Boolean).join(' - ')
})
</script>

<template>
  <a class="s-skip" href="#main" @click.prevent="main?.focus()">Go to the text</a>
  <header class="s-head">
    <div class="s-head-in">
      <a class="s-brand" :href="to()"><UiIcon name="app" :size="24" /> Raul's Toolbox</a>
      <nav aria-label="Sections">
        <a v-for="one in SECTIONS" :key="one.id" :href="to(one.id)" :aria-current="current(one.id)">{{ one.title }}</a>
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
        Entertainment or Microsoft. It contains no game content: you need your own copy of the game that you play.
      </p>
    </div>
  </footer>
</template>
