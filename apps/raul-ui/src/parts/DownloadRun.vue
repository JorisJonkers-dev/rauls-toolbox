<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The run of the downloads of a collection, the same in Setup's Mods step and on the Collections page: UiDownloadRun with
     its three row buttons wired to the legacy actions the caller names (open a mod's page, choose its file, download it
     now). A Ctrl or middle click on Open page opens it behind, so the page asks for "id|bg". The caller's default slot
     goes between the head and the bar (a folder), #acts holds the buttons at the end of the head. -->
<script setup lang="ts">
import type { RunItem } from '../ui'
import { act } from '../made-up'
import { UiDownloadRun } from '../ui'

defineProps<{
  items: RunItem[]
  title: string
  sub: string
  icon: string
  note: string
  fit?: 'tall' | 'mid' | undefined
  /* the legacy actions: open the mod's page, choose its file, download it now */
  open: string
  choose: string
  get: string
}>()
</script>

<template>
  <UiDownloadRun
    :title="title" :icon="icon" :sub="sub" :note="note" :items="items" :fit="fit"
    @open="(id, behind) => act(open, behind ? `${id}|bg` : id)" @choose="act(choose, $event)" @get="act(get, $event)"
  >
    <slot />
    <template v-if="$slots.acts" #acts><slot name="acts" /></template>
  </UiDownloadRun>
</template>
