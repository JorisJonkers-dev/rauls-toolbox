<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Where a mod comes from, as muted text; mark puts the site's first letter in a small square in front of it (a mod on a
     site of its own, not Nexus Mods). -->
<script setup lang="ts">
defineProps<{ name: string; mark?: boolean | undefined; title?: string | undefined }>()
</script>

<template>
  <span class="ui-site" :title="title ?? name"><span v-if="mark && name" class="ui-site-mark" aria-hidden="true">{{ name.trim().charAt(0).toUpperCase() }}</span>{{ name }}</span>
</template>

<style>
.ui-site {
  color: var(--muted);
}

/* the first letter of the site in a little square */
.ui-site-mark {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  margin-right: var(--btn-ig);
  border-radius: var(--ui-r-bar);
  background: var(--raise2);
  color: var(--muted);
  font-size: 0.66rem;
  font-weight: 700;
  vertical-align: middle;
}
</style>
