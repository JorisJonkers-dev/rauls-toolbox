<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What the colours of the bars stand for. -->
<script setup lang="ts">
import { STAGE_MEANS, STAGES } from '../words'
import StageMark from './StageMark.vue'
</script>

<template>
  <section>
    <h2>What the stages mean</h2>
    <dl class="s-stages">
      <div v-for="stage in STAGES" :key="stage">
        <dt><StageMark :stage="stage" /></dt>
        <dd>{{ STAGE_MEANS[stage] }}</dd>
      </div>
    </dl>
  </section>
</template>
