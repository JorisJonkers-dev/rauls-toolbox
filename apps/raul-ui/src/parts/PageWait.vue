<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What a page shows while it has nothing to show: that it is being read, or why it could not be, with a button to try again. -->
<script setup lang="ts">
import type { Waiting } from './opened'
import { UiButton, UiEmpty } from '../ui'

defineProps<{ wait: Waiting }>()
</script>

<template>
  <UiEmpty :loading="wait.loading" :text="wait.text" :detail="wait.detail">
    <UiButton v-if="wait.again" kind="ghost" sm label="Try again" @click="wait.again()" />
  </UiEmpty>
</template>
