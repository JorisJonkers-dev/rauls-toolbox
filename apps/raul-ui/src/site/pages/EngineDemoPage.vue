<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What the engine draws today of the made-up town: one large picture, options off and on, and a row for each theme. -->
<script setup lang="ts">
import { computed } from 'vue'
import { useSite } from '../data'
import CompareSlider from '../parts/CompareSlider.vue'
import DemoTabs from '../parts/DemoTabs.vue'
import FlightPicture from '../parts/FlightPicture.vue'
import MakeAgain from '../parts/MakeAgain.vue'
import { InlineText } from '../parts/MarkdownText'
import SitePicture from '../parts/SitePicture.vue'
import { COMPARES, FLIGHT, HERO, ROWS } from '../pictures'
import { to } from '../route'
import { forPlayers } from '../words'

const REPOSITORY = 'https://github.com/JorisJonkers-dev/rauls-toolbox/blob/main'

const site = useSite()
/* the words of the feature page of each row, as the guide of the site has them */
const rows = computed(() => ROWS.map((row) => ({
  ...row,
  page: site.guide.flatMap((group) => group.pages).find((one) => one.name === row.feature),
})))
</script>

<template>
  <h1>Live demo</h1>
  <DemoTabs current="engine" />
  <p class="s-lead">
    Every picture here is drawn by the engine of this project, as it is today, from worlds that code makes
    up. Nothing of a game is in them. The engine cannot play the games yet.
  </p>

  <figure class="s-hero">
    <SitePicture :picture="HERO" sizes="(max-width: 1120px) 100vw, 1080px" first />
    <figcaption>{{ HERO.says }} <MakeAgain :names="[HERO.name]" /></figcaption>
  </figure>

  <section>
    <h2>The same place, off and on</h2>
    <p class="s-quiet">Drag the line, or move it with the arrow keys.</p>
    <div class="s-compares">
      <figure v-for="one in COMPARES" :key="one.id">
        <h3>{{ one.title }}</h3>
        <CompareSlider :compare="one" sizes="(max-width: 700px) 100vw, 530px" />
        <figcaption>{{ one.says }} <MakeAgain :names="[one.off.name, one.on.name]" /></figcaption>
      </figure>
    </div>
  </section>

  <section v-for="row in rows" :id="`row-${row.id}`" :key="row.id">
    <h2>{{ row.title }}</h2>
    <p v-if="row.page" class="s-quiet">
      <InlineText :text="forPlayers(row.page.summary)" /> <a :href="to('guide', row.page.name)">{{ row.page.title }}</a>
    </p>
    <div class="s-shots">
      <figure v-for="shot in row.shots" :key="shot.name">
        <SitePicture :picture="shot" sizes="(max-width: 700px) 100vw, 530px" />
        <figcaption>{{ shot.says }} <MakeAgain :names="[shot.name]" /></figcaption>
      </figure>
      <figure v-if="row.id === 'town'">
        <FlightPicture :still="FLIGHT.still" :moving="FLIGHT.moving" />
        <figcaption>{{ FLIGHT.says }} <MakeAgain :names="[FLIGHT.moving.name]" /></figcaption>
      </figure>
    </div>
  </section>

  <section>
    <h2>Who made what is in the pictures</h2>
    <p class="s-quiet">
      The moon is from NASA's Scientific Visualization Studio (<a :href="`${REPOSITORY}/notices/nasa-svs/NOTICE.md`">notice</a>)
      and the Milky Way is by ESO/S. Brunier, <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>, changed
      (<a :href="`${REPOSITORY}/notices/eso-milky-way/NOTICE.md`">notice</a>). The stars are from Wikidata, CC0. The photographs
      in the menus are free ones, most of them of the National Park Service
      (<a :href="`${REPOSITORY}/notices/free-pictures/NOTICE.md`">all of them</a>).
    </p>
    <p class="s-quiet">
      The commands are run in <code>apps/raul-ui</code> of a checkout.
      <a :href="`${REPOSITORY}/docs/features/demo-town.md`">What they need</a>.
    </p>
  </section>
</template>
