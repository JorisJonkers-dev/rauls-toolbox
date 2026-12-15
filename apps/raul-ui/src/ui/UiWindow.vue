<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The desktop window: its title bar (icon, title, minimise, maximise, close), then the app inside (#default). inline: in the page flow, at the width of its box (the gallery). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ title?: string | undefined; inline?: boolean | undefined }>(), { title: "Raul's Toolbox" })
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <div class="ui-win" :class="{ 'ui-win-inline': inline }">
    <div class="ui-win-bar">
      <span class="ui-win-i"><UiIcon name="app" :size="14" /></span><span class="ui-win-t">{{ title }}</span><span class="ui-win-sp" />
      <span class="ui-win-b" aria-hidden="true">–</span><span class="ui-win-b" aria-hidden="true">□</span>
      <button type="button" class="ui-win-b ui-win-x" aria-label="Close" @click="emit('close')">×</button>
    </div>
    <slot />
  </div>
</template>

<style>
.ui-win {
  position: absolute;
  top: 50%;
  left: 50%;
  display: flex;
  flex-direction: column;
  width: 1280px;
  height: 720px;
  overflow: hidden;
  border-radius: var(--ui-r-win);
  background: var(--bg);
  box-shadow: var(--ui-shadow-win);
  transform: translate(-50%, -50%) scale(var(--ws, 1));
  transform-origin: center;

  /* the window drawn inside a page instead of centred on the desk */
  &.ui-win-inline {
    position: relative;
    top: auto;
    left: auto;
    width: 100%;
    height: auto;
    transform: none;
  }
}

.ui-win-bar {
  display: flex;
  flex: none;
  gap: var(--ui-gap-m);
  align-items: center;
  height: 34px;
  padding: 0 4px 0 var(--ui-gap-l);
  background: var(--ui-win-bar);
  color: var(--muted);
  font-size: 0.84rem;
  font-weight: 600;
  user-select: none;
}

.ui-win-i {
  display: inline-flex;
  color: var(--brand);
}

.ui-win-sp {
  flex: 1;
}

.ui-win-b {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 28px;
  border-radius: var(--ui-r-wbtn);
  color: var(--muted);

  &:hover {
    background: var(--raise2);
    color: var(--text);
  }

  &.ui-win-x:hover {
    background: var(--ui-win-close);
    color: var(--ui-on-danger);
  }
}
</style>
