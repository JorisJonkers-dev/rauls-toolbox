<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The actions at the right end of a page bar, the way every page shows them: the one primary button (else the first
     secondary), and every other action in the ⋮ menu (UiMore, the app's one menu); its data-k is where a menu opened from it (Profile of A…) is placed. -->
<script setup lang="ts">
import type { MenuItem } from '../ui'
import { computed } from 'vue'
import { UiButton, UiMore } from '../ui'

export interface ActBtn {
  label: string
  kind: 'primary' | 'sec' | 'ghost'
  act: string
  arg?: string | undefined
  dis?: boolean | undefined
  title?: string | undefined
  /* icon: the icon of the main button only */
  icon?: string | undefined
  /* in the ⋮ menu: its icon, and a separator above it */
  menuIcon?: string | undefined
  sep?: boolean | undefined
  /* tour: the data-tour of its menu item, or of the main button (the guided tour points at it) */
  tour?: string | undefined
}
const p = defineProps<{ buttons: ActBtn[] }>()
const v = computed(() => {
  const main = p.buttons.find((b) => b.kind === 'primary') ?? p.buttons.find((b) => b.kind === 'sec') ?? null
  const rest = p.buttons.filter((b) => b !== main)
  const items: MenuItem[] = rest.flatMap((b) => [
    ...(b.sep
      ? [
          { sep: true },
        ]
      : []),
    {
      label: b.label,
      icon: b.menuIcon,
      act: b.act,
      arg: b.arg ?? '',
      dis: !!b.dis,
      title: b.title,
      tour: b.tour,
    },
  ])
  return { main, items }
})
</script>

<template>
  <UiButton
    v-if="v.main" kind="primary" :icon="v.main.icon" :label="v.main.label" :act="v.main.act" :arg="v.main.arg"
    :dis="v.main.dis" :title="v.main.title" :data-tour="v.main.tour"
  />
  <UiMore v-if="v.items.length" :items="v.items" title="More actions" k="pmenu:x" tour="page-more" />
</template>
