<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- An account's picture: a circle with the first letter of its name, or an icon when there is no account yet. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ name?: string | undefined; icon?: string | undefined }>()
</script>

<template>
  <span class="ui-avatar" :class="{ 'ui-avatar-none': !name }" aria-hidden="true">
    <template v-if="name">{{ name.slice(0, 1).toUpperCase() }}</template>
    <UiIcon v-else :name="icon ?? 'user'" :size="18" />
  </span>
</template>

<style>
/* an account: its letter in a circle */
.ui-avatar {
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  border-radius: 50%;
  background: color-mix(in srgb, var(--accent) 16%, var(--raise2));
  color: var(--accent);
  font-weight: 700;
  font-size: 1rem;

  &.ui-avatar-none {
    background: var(--ctl);
    color: var(--muted);
  }
}
</style>
