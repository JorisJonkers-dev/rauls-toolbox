<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The run action of a page of test runs, at the right end of its page bar: Cancel while the job runs, else the Run
     button with the settings of the run in its menu. -->
<script setup lang="ts">
import type { MenuItem } from '../ui'
import { UiButton, UiRunSplit } from '../ui'

defineProps<{
  /* job: the key of the legacy job (bench:p1); it is running when running is set */
  job: string
  running: boolean
  items: MenuItem[]
  title: string
  menuTitle: string
  dis?: boolean | undefined
  cancelIcon?: string | undefined
}>()
const emit = defineEmits<{ run: [] }>()
</script>

<template>
  <UiButton v-if="running" kind="ghost" :icon="cancelIcon" label="Cancel" act="cancelJob" :arg="job" />
  <UiRunSplit v-else :items="items" :title="title" :dis="dis" :menu-title="menuTitle" @run="emit('run')" />
</template>
