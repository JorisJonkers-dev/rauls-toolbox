<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What a page shows while it has nothing to show: that it is being read, or why it could not be, with a button to try again. When
     another job comes first, the button is for that one: the dialog shows what it would change, and the page reads again after it. -->
<script setup lang="ts">
import type { Waiting } from './opened'
import { computed } from 'vue'
import { UiButton, UiEmpty } from '../ui'
import { changes } from './change'

const props = defineProps<{ wait: Waiting }>()
const first = computed(() => changes.titleOf(props.wait.first))
</script>

<template>
  <UiEmpty :loading="wait.loading" :text="wait.text" :detail="wait.detail">
    <UiButton v-if="first && wait.first" kind="primary" sm :label="`${first}…`" data-tour="do-first" @click="changes.askFirst(wait.first)" />
    <UiButton v-else-if="wait.again" kind="ghost" sm label="Try again" @click="wait.again()" />
  </UiEmpty>
</template>
