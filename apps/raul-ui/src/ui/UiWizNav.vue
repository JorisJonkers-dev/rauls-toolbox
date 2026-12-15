<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Setup wizard's Back and Next: right under the step, at the step's width, not in a bar at the bottom of the
     window. #back sits on the left, #default (Next, its main button 42px tall) on the right, with #extra before it. -->
<script setup lang="ts">
import { inject } from 'vue'
import { PLACE, providePlace, toValue } from './context'

/* where the nav sits: a dialog's actions (it fills the row) or a Setup step (a little lower) */
const where = toValue(inject(PLACE, undefined))
providePlace('wiznav')
</script>

<template>
  <nav class="ui-wiznav" :class="where && `ui-wiznav-in-${where}`" aria-label="Setup actions">
    <template v-if="$slots.back"><slot name="back" /><span class="ui-wiznav-sp" /></template>
    <slot name="extra" /><slot />
  </nav>
</template>

<style>
/* the Back and Next of a step: Back at the left, the rest at the right, the last one (Next) a little larger */
.ui-wiznav {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: var(--pad);

  /* under a Setup step, a little lower */
  &.ui-wiznav-in-setup {
    margin-top: 28px;
  }

  /* in the actions of a dialog it fills the row */
  &.ui-wiznav-in-dialog {
    flex: 1;
    margin-top: 0;
  }
}

.ui-wiznav-sp {
  flex: 1;
}
</style>
