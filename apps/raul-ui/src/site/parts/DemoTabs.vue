<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The two parts of the live demo, each with its own address. -->
<script setup lang="ts">
import { to } from '../route'

defineProps<{ current: 'engine' | 'raul' }>()
</script>

<template>
  <nav class="s-tabs" aria-label="Parts of the demo">
    <a :href="to('demo', 'engine')" :aria-current="current === 'engine' ? 'page' : undefined">The engine</a>
    <a :href="to('demo', 'raul')" :aria-current="current === 'raul' ? 'page' : undefined">Raul</a>
  </nav>
</template>
