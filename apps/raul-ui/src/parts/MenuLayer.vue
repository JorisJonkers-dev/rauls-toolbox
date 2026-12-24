<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The menu the legacy state has open (the profile menu, the ⋮ menus, a version's menu, the picture pickers): UiMenu next
     to the button that opened it. The items are the legacy data and carry their own actions; Escape and a press outside
     close it, and Escape puts the focus back on the button. -->
<script setup lang="ts">
import type { MenuItem } from '../ui'
import { computed, ref, watchPostEffect } from 'vue'
import { G, tick } from '../made-up'
import { UiMenu } from '../ui'

const m = computed(() => {
  tick()
  return G.U.menu
    ? G.menuModel()
    : null
})
/* the items of these menus carry a data-tour, for the guided tour (site/tour.js) */
function tourOf(act?: string): string | undefined {
  if (act === 'profSwitch') return 'profile-pick'
  if (act === 'picSet') return 'pic-pick'
  return undefined
}
const items = computed((): MenuItem[] => (m.value?.items ?? []).map((it) => ({
  head: it.head,
  sep: !!it.sep,
  label: it.label,
  icon: it.icon,
  act: it.act,
  arg: it.arg,
  dis: !!it.dis,
  cur: it.cur,
  danger: !!it.danger,
  note: it.note,
  title: it.title,
  tour: tourOf(it.act),
})))
/* the trigger exists once the page has been drawn; a menu opened from a menu item (Profile of A…) has none on the page
   and goes where the page's ⋮ menu was */
const anchor = ref<HTMLElement | null>(null)
watchPostEffect(() => {
  tick()
  const k = G.U.menu?.anchor
  const at = (key: string): HTMLElement | null => document.querySelector<HTMLElement>(`[data-k="${CSS.escape(key)}"]`)
  anchor.value = k
    ? at(k) ?? at('pmenu:x')
    : null
})
function close(why: string): void {
  const k = G.U.menu?.anchor
  G.U.menu = null
  if (why === 'escape' && k) G.U.focus = k
  G.render()
}
</script>

<template>
  <UiMenu
    v-if="m && anchor" :key="m.anchor" :label="m.label" :items="items" :anchor="anchor"
    :align="m.alignLeft ? 'left' : 'right'" @close="close"
  />
</template>
