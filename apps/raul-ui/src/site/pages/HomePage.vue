<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The first page: what the project is, how far it is, and where to go on. -->
<script setup lang="ts">
import { computed } from 'vue'
import { useSite } from '../data'
import SitePicture from '../parts/SitePicture.vue'
import StageCard from '../parts/StageCard.vue'
import { DEMOS } from '../pictures'
import { to } from '../route'

const site = useSite()
const tracks = computed(() => site.progress?.tracks ?? [])
/* the next version of each product that has one */
const next = computed(() => (site.roadmap?.products ?? []).flatMap((product) => {
  const version = product.versions.find((one) => !one.finished)
  return version
    ? [
        { id: product.id, title: `${product.title} ${version.version}`, summary: version.summary },
      ]
    : []
}))
</script>

<template>
  <h1>Mods and a new engine for Fallout: New Vegas and Fallout 3</h1>
  <p class="s-lead">
    Raul is a mod manager and launcher: it finds your copy of the game, installs and sorts mods, builds the distant land
    and starts the game. Next to it grows a new engine that will play both games from your own files, on Windows, macOS
    and Linux.
  </p>
  <ul class="s-demos">
    <li class="s-card">
      <SitePicture :picture="DEMOS.engine" sizes="(max-width: 700px) 100vw, 530px" first />
      <h2><a :href="to('demo', 'engine')">See the engine</a></h2>
      <p>Pictures of a made-up town, as the engine draws it today, and options off and on side by side.</p>
    </li>
    <li class="s-card">
      <SitePicture :picture="DEMOS.raul" sizes="(max-width: 700px) 100vw, 530px" first />
      <h2><a :href="to('demo', 'raul')">Try Raul</a></h2>
      <p>The window of the mod manager in your browser, with made-up mods.</p>
    </li>
  </ul>
  <p class="s-actions">
    <a class="s-button" :href="to('guide')">Read the guide</a>
    <a class="s-button" :href="to('download')">Download</a>
  </p>
  <p v-if="!site.releases.length" class="s-quiet">There is no release yet: the project is being built in the open.</p>

  <section v-if="tracks.length">
    <h2>How far it is</h2>
    <div class="s-tracks">
      <StageCard
        v-for="track in tracks" :key="track.id" :counts="track.counts" :of="track.title" :title="track.title"
        :summary="track.summary" :href="to('progress', track.id)" under
      />
    </div>
    <p class="s-quiet s-gap">
      Features that are built, of all that are on the list. <a :href="to('progress')">See every one of them</a>.
    </p>
  </section>

  <section v-if="next.length">
    <h2>What comes next</h2>
    <ul class="s-rows">
      <li v-for="version in next" :key="version.id">
        <b>{{ version.title }}</b><span>{{ version.summary }}</span>
      </li>
    </ul>
    <p><a :href="to('roadmap')">The roadmap</a></p>
  </section>

  <section>
    <h2>Good to know</h2>
    <ul>
      <li>
        You need your own copy of the game, from Steam or GOG. Nothing of the game is on this site or in the programs.
      </li>
      <li>
        Everything is free software under the GPL 3.0, and
        <a href="https://github.com/JorisJonkers-dev/rauls-toolbox">its source is on GitHub</a>.
      </li>
      <li>This site sets no cookie, and your browser asks no other site for anything while you read it.</li>
    </ul>
  </section>
</template>
