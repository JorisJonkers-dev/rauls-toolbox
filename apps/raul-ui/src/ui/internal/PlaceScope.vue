<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Draws nothing: it only tells the buttons in its slot where they sit (see context.ts). Used where one slot of a component
     needs a scope and the rest of the component does not. -->
<script setup lang="ts">
import type { Place } from '../context'
import { providePlace } from '../context'

const props = defineProps<{ place: Place }>()
providePlace(() => props.place)
</script>

<template>
  <slot />
</template>
