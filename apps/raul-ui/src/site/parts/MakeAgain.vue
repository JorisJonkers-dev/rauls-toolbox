<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one command that draws a picture again, closed until somebody asks. -->
<script setup lang="ts">
import { command } from '../pictures'

defineProps<{ names: string[] }>()
</script>

<template>
  <details class="s-again">
    <summary>How to draw it again</summary>
    <code v-for="name in names" :key="name">{{ command(name) }}</code>
  </details>
</template>
