<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The state of a thing at the top of a page: a big icon in the tone of the state, the state as a large title and one
     muted line under it; at the right end the next thing to do (aside and #action). tone: ok | warn | err | off. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{
  icon: string
  tone: 'ok' | 'warn' | 'err' | 'off'
  title: string
  sub?: string | undefined
  /* aside: a muted line at the right end, and the #action beside it (the next thing to do) */
  aside?: string | undefined
}>()
</script>

<template>
  <div class="ui-shero" role="status">
    <span class="ui-shi" :class="`ui-shi-${tone}`"><UiIcon :name="icon" :size="44" /></span>
    <div>
      <div class="ui-sht">{{ title }}</div>
      <div v-if="sub" class="ui-shs">{{ sub }}</div>
    </div>
    <div v-if="aside || $slots.action" class="ui-sha">
      <span v-if="aside" class="ui-sha-t">{{ aside }}</span><slot name="action" />
    </div>
  </div>
</template>

<style>
.ui-shero {
  display: flex;
  align-items: center;
  gap: 24px;
  padding: var(--ui-pad-card) var(--ui-gap-l) var(--ui-pad-card) var(--ui-pad-card);
  background: var(--raise);
  border-radius: var(--ui-r-card);

  > .ui-shi {
    display: inline-flex;

    &.ui-shi-ok {
      color: var(--ok);
    }

    &.ui-shi-warn {
      color: var(--warn);
    }

    &.ui-shi-err {
      color: var(--err);
    }

    &.ui-shi-off {
      color: var(--muted);
    }
  }

  .ui-sha-t {
    color: var(--muted);
  }

  .ui-shs {
    color: var(--muted);
  }

  > .ui-sha {
    display: flex;
    align-items: center;
    gap: var(--ui-gap-l);
    margin-left: auto;
  }

  .ui-sht {
    font-size: 1.9rem;
    font-weight: 750;
    line-height: 1.1;
  }
}
</style>
