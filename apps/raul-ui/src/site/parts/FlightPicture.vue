<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The moving picture. Its first picture stands there; the flight is loaded and moves only when somebody asks for it. -->
<script setup lang="ts">
import type { Picture } from '../pictures'
import { ref } from 'vue'
import SitePicture from './SitePicture.vue'

defineProps<{ still: Picture; moving: Picture }>()
const flies = ref(false)
</script>

<template>
  <div class="s-flight">
    <SitePicture :picture="flies ? moving : still" sizes="(max-width: 700px) 100vw, 640px" />
    <button type="button" class="s-button" :aria-pressed="flies" @click="flies = !flies">
      {{ flies ? 'Stop the flight' : 'Play the flight' }}
    </button>
  </div>
</template>
