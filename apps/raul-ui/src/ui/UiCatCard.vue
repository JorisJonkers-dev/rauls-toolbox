<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's catalog card: icon and title, one description line, meta on the left, the action in a fixed slot. -->
<script setup lang="ts">
import { inject } from 'vue'
import { PLACE, providePlace, toValue } from './context'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ icon?: string | undefined; title: string; desc: string; meta: string }>(), { icon: 'box' })
/* in a dialog the card is lifted off the dialog's own fill; the action in its slot fills the slot */
const inDialog = toValue(inject(PLACE, undefined)) === 'dialog'
providePlace('catcard')
</script>

<template>
  <div class="ui-cat" :class="{ 'ui-cat-dlg': inDialog }">
    <span class="ui-cat-t"><span class="ui-ico"><UiIcon :name="icon" /></span>{{ title }}</span>
    <span class="ui-cat-d" :title="desc">{{ desc }}</span>
    <span class="ui-cat-f"><span class="ui-cat-m">{{ meta }}</span><span class="ui-cat-a"><slot /></span></span>
  </div>
</template>

<style>
/* a catalog card: icon and title, one description of two lines at most, meta on the left and the action in a fixed slot */
.ui-cat {
  display: flex;
  flex-direction: column;
  gap: 10px;
  align-items: stretch;
  min-height: 150px;
  padding: var(--ui-pad-card) 16px;
  border-radius: var(--ui-r-block);
  background: var(--raise);
  text-align: left;

  &.ui-cat-dlg {
    background: var(--raise2);
  }
}

.ui-ico {
  display: inline-flex;
  color: var(--muted);
}

.ui-cat-t {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 1.05rem;
  font-weight: 700;
}

.ui-cat-d {
  display: -webkit-box;
  overflow: hidden;
  color: var(--muted);
  font-size: 0.9rem;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
}

.ui-cat-f {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--ui-gap-l);
  min-height: var(--h);
  margin-top: auto;
}

.ui-cat-m {
  min-width: 0;
  overflow: hidden;
  color: var(--muted);
  font-size: 0.85rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ui-cat-a {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: flex-end;
  width: 128px;
}
</style>
