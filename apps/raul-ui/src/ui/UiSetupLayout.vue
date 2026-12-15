<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The layout of a Setup screen: the stepper (#stepper) under the top bar, then the step (default slot) and its Back and
     Next (#nav, for a step whose own buttons are not part of its body) in one card under the stepper. The welcome screen
     has no stepper and no card. Everything in it sits in the Setup place (context.ts): rows apart by space, not lines, and
     Back and Next a little lower. The legacy script finds the screen by wiz, and the scroll to its top. -->
<script setup lang="ts">
import PlaceScope from './internal/PlaceScope.vue'

defineProps<{ welcome?: boolean | undefined; pageKey?: string | undefined }>()
</script>

<template>
  <div class="wiz ui-setup">
    <div class="ui-setup-inner">
      <PlaceScope place="setup">
        <slot name="stepper" />
        <div :class="welcome ? undefined : 'ui-setup-card'">
          <div class="ui-setup-pg" :data-key="pageKey"><slot /></div>
          <slot name="nav" />
        </div>
      </PlaceScope>
    </div>
  </div>
</template>

<style>
.ui-setup {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  min-height: 0;
  overflow: auto;
  /* no room kept for a bottom bar, so the step has no scroll without overflow */
  padding: 22px 32px var(--ui-pad-card);
}

.ui-setup-inner {
  display: flex;
  flex: 1;
  flex-direction: column;
  width: 100%;
  max-width: 720px;
  margin: 0 auto;
}

/* a step and its Back and Next start right under the stepper: no gap that moves with the step's height, no frame */
.ui-setup-card {
  padding: 8px 0 0;
}

/* every Setup page starts at the same line: the welcome card where the stepper of the other steps is */
.ui-setup-pg {
  margin: 0;
  padding: 0;
  animation: ui-setup-in 0.22s ease-out;
}

@keyframes ui-setup-in {
  from {
    opacity: 0;
    transform: translateY(6px);
  }

  to {
    opacity: 1;
    transform: none;
  }
}
</style>
