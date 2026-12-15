<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's path: cut in the middle, so the start and the folder name stay visible; the full path on hover. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{ path: string }>()
const cut = computed(() => {
  const s = p.path
  const i = Math.max(s.lastIndexOf('\\', s.length - 2), s.lastIndexOf('/', s.length - 2))
  const j = Math.max(i, s.length - 26)
  return [
    s.slice(0, j),
    s.slice(j),
  ]
})
</script>

<template>
  <span class="ui-path" :title="path"><span class="ui-path-head">{{ cut[0] }}</span><span class="ui-path-tail">{{ cut[1] }}</span></span>
</template>

<style>
.ui-path {
  display: flex;
  font-family: var(--mono);
  font-size: 0.84rem;
  min-width: 0;
  max-width: 100%;
}

/* the long front of the path is cut with an ellipsis, the end (the folder's own name) stays */
.ui-path-head {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ui-path-tail {
  flex: none;
  white-space: nowrap;
}
</style>
