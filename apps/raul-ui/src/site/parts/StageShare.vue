<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- How much is built, as a large percentage, and "n of m" next to it. The slot goes on after that number. -->
<script setup lang="ts">
import type { Counts } from '../data'
import { nOfM, percent } from '../words'

defineProps<{ counts: Counts }>()
</script>

<template>
  <p class="s-share"><b>{{ percent(counts) }}<small>%</small></b> <span>{{ nOfM(counts) }}<slot /></span></p>
</template>

<style>
.s-share {
  display: grid;
  margin: 0;
  color: var(--muted);
  font-size: 0.8125rem;
  font-variant-numeric: tabular-nums;
  text-align: right;

  > b {
    color: var(--text);
    font-size: 2.25rem;
    font-weight: 650;
    line-height: 1;
    letter-spacing: -0.03em;

    > small {
      margin-left: 2px;
      color: var(--muted);
      font-size: 0.55em;
      letter-spacing: 0;
    }
  }
}
</style>
