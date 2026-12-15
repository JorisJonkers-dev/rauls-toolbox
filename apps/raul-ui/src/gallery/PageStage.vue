<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A stage that shows its components the way an app page does: the page place, so bars stick, rows sit on the page and banners are
     flat lines, in the same scrolling area (gutters included) as the app. -->
<script setup lang="ts">
import PlaceScope from '../ui/internal/PlaceScope.vue'
</script>

<template>
  <PlaceScope place="page"><div class="jg-stage jg-page"><slot /></div></PlaceScope>
</template>
