<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A settings page body: one scroll of sections (UiSetSection), at most 920px wide, each section a card. Its drop-downs are all one width. -->
<script setup lang="ts">
import { providePlace } from './context'

providePlace('gset')
</script>

<template>
  <div class="ui-settings"><slot /></div>
</template>

<style>
.ui-settings {
  display: block;
  width: 100%;
  max-width: 920px;

  /* in the middle of the page, as the settings of a game are */
  margin: 0 auto;
}
</style>
