<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The welcome mark: the app icon on a hill, in a round plate. Goes in UiHero's #mark. -->
<script setup lang="ts">
import { ICONS } from './icons'

const app = ICONS.app ?? ''
</script>

<template>
  <svg
    viewBox="0 0 200 200" width="180" height="180" role="img" aria-label="Raul's Toolbox" fill="none" stroke-linecap="round"
    stroke-linejoin="round"
  >
    <circle cx="100" cy="100" r="92" fill="var(--raise2)" />
    <path d="M20 132 Q60 112 100 126 T180 120" stroke="var(--line)" stroke-width="3" />
    <path d="M30 120 L58 90 L80 104 L106 74 L134 100 L156 86 L172 104" stroke="var(--muted)" stroke-width="2.4" opacity=".6" />
    <!-- eslint-disable-next-line vue/no-v-html -- a fixed icon from icons.ts -->
    <g transform="translate(46 40) scale(4.4)" stroke="var(--brand)" stroke-width="1.5" v-html="app" />
  </svg>
</template>
