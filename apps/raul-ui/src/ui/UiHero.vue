<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup's welcome card: the mark (#mark) over the title, the lead and a muted line, then its one big button (#action), all centred. -->
<script setup lang="ts">
import { useArea } from './context'

defineProps<{ title: string; lead: string; note?: string | undefined }>()
/* in a Setup step the title and the lead are the step's own size */
const inSetup = useArea() === 'setup'
</script>

<template>
  <div class="ui-hero" :class="{ 'ui-hero-setup': inSetup }">
    <slot name="mark" />
    <div><h1>{{ title }}</h1><p class="ui-hero-lead">{{ lead }}</p><p v-if="note" class="ui-hero-note">{{ note }}</p></div>
    <div v-if="$slots.action" class="ui-hero-act"><slot name="action" /></div>
  </div>
</template>

<style>
/* the Setup welcome card, the same wherever it is drawn */
.ui-hero {
  display: flex;
  flex-flow: column nowrap;
  gap: 28px;
  align-items: center;
  justify-content: center;
  padding: 28px 28px 44px;
  border-radius: var(--ui-r-hero);
  background: var(--raise);
  text-align: center;

  &.ui-hero-setup h1 {
    margin: 0 0 var(--ui-gap-m);
    font-size: 1.9rem;
    letter-spacing: -0.01em;
  }
}

.ui-hero-lead {
  margin-right: auto;
  margin-left: auto;

  .ui-hero-setup & {
    max-width: 520px;
    margin-top: 0;
    margin-bottom: 10px;
    color: var(--muted);
    font-size: 1.05rem;
  }
}

.ui-hero-note {
  margin: 0;
  color: var(--muted);
}

.ui-hero-act {
  margin-top: 6px;
}
</style>
