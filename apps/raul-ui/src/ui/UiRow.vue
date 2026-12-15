<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE list row (approved A). The grid comes from the group the row is in (UiGroup :parts), so every row of a list and its
     header line up; outside a group the row's own props make the grid. Parts left to right, each a slot or a prop:
     grip (true | 'fixed' muted | 'off' hidden), num, lead (lw), name + note + sub + extra, tags (tw), meta[] (mw[]), bar (bw), acts (aw), sw, menu,
     chev (true | 'off'). click: the row opens on a click or Enter and emits open; open shows #detail. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import { computed, inject, useSlots } from 'vue'
import { PLACE, providePlace, toValue, useArea } from './context'
import { ROW_PARTS, rowGrid } from './grid'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  /* parts: this row's own grid; it wins over the group's */
  parts?: RowParts | undefined
  grip?: boolean | 'off' | 'fixed' | undefined
  num?: number | string | undefined
  lead?: boolean | undefined
  /* leadText: the lead is a muted text (a date), written from the start of its column like its header */
  leadText?: boolean | undefined
  lw?: string | undefined
  name?: string | undefined
  note?: string | undefined
  sub?: string | undefined
  tags?: boolean | undefined
  tw?: string | undefined
  meta?: string[] | undefined
  mw?: string[] | undefined
  bar?: boolean | undefined
  bw?: string | undefined
  acts?: boolean | undefined
  aw?: string | undefined
  sw?: boolean | undefined
  menu?: boolean | undefined
  chev?: boolean | 'off' | undefined
  /* barEnd: the bar column holds buttons: they sit at its end */
  barEnd?: boolean | undefined
  click?: boolean | undefined
  open?: boolean | undefined
  dim?: boolean | undefined
  cls?: string | undefined
  /* mono: the name in the code font (a file name) */
  mono?: boolean | undefined
  /* reorder: the row can be moved by dragging its handle or with Alt+Up and Alt+Down on its name; kind and id tell the
     page what moves, k is the focus key the name gets */
  reorder?: { kind: string; id: string; k: string } | undefined
  /* icon: a small icon in front of the name (the engine, a bundle) */
  icon?: string | undefined
  /* tall: a higher row whose line under the name may wrap (an account, a key) */
  tall?: boolean | undefined
}>(), {
  lw: '24px',
  tw: '200px',
  meta: () => [],
  mw: () => [],
  bw: '220px',
  aw: 'max-content',
  grip: false,
  chev: false,
})
const emit = defineEmits<{ open: [] }>()
/* the buttons of a row are tonal; in an open row they sit on the open row's own fill */
providePlace(() => p.open ? 'row-open' : 'row')
const slots = useSlots()
const fromGroup = inject(ROW_PARTS, null)
/* the list this row is in (a group, a panel, a run) draws its rows its own way: the row turns that into a variant of its own */
const where = inject(PLACE, undefined)
/* on an app page the rows of a group are transparent over the group; in a Setup step rows sit apart by space, not lines */
const area = useArea()
type Slot = 'lead' | 'tags' | 'bar' | 'acts' | 'sw' | 'menu'
const has = (n: Slot): boolean => !!p[n] || !!slots[n]
const own = computed((): RowParts => ({
  grip: !!p.grip,
  num: p.num !== undefined,
  lead: has('lead')
    ? p.lw
    : undefined,
  tags: has('tags')
    ? p.tw
    : undefined,
  meta: p.meta.map((_, i) => p.mw[i] ?? '120px'),
  bar: has('bar')
    ? p.bw
    : undefined,
  acts: has('acts')
    ? p.aw
    : undefined,
  sw: has('sw'),
  menu: has('menu'),
  chev: !!p.chev,
}))
const grid = computed(() => rowGrid(p.parts ?? fromGroup?.() ?? own.value))
function at(c: number | undefined): { gridColumn: string } | undefined {
  return c
    ? {
        gridColumn: String(c),
      }
    : undefined
}
/* a click on a button or a field in the row does that, and does not open the row */
function press(ev: MouseEvent): void {
  if (!p.click) return
  if (ev.target instanceof Element && ev.target.closest('button, a, input, select, textarea')) return
  emit('open')
}
function key(ev: KeyboardEvent): void {
  if (p.click && (ev.key === 'Enter' || ev.key === ' ') && ev.target === ev.currentTarget) {
    ev.preventDefault()
    emit('open')
  }
}
</script>

<template>
  <div class="mrow ui-row" :class="[{ 'ui-row-open': open, 'ui-tall': tall }, cls, toValue(where) && `ui-row-in-${toValue(where)}`, area && `ui-row-on-${area}`]">
    <div
      class="ui-r" :class="{ 'ui-click': click }" :style="{ '--rc': grid.template }" :role="click ? 'button' : undefined"
      :tabindex="click ? 0 : undefined" :aria-expanded="click ? open : undefined" @click="press"
      @keydown="key"
    >
      <span
        v-if="grid.col.grip" class="ui-grip" :class="{ 'ui-fixed': grip === 'fixed', 'ui-hidden': grip !== true && grip !== 'fixed' }"
        :title="reorder ? 'Drag to move. Keyboard: Alt+Up or Alt+Down.' : grip === 'fixed' ? 'Fixed position' : undefined"
        :style="at(grid.col.grip)" :data-grip="reorder?.kind" :data-id="reorder?.id"
      >
        <UiIcon name="grip" :size="16" />
      </span>
      <span v-if="grid.col.num" class="ui-num" :style="at(grid.col.num)">{{ num }}</span>
      <span v-if="grid.col.lead" class="ui-li" :class="{ 'ui-lt': leadText }" :style="at(grid.col.lead)"><slot name="lead" /></span>
      <div class="ui-nmc" :style="at(grid.col.name)">
        <span
          class="ui-nm" :class="{ 'ui-dim': dim, 'ui-mono': mono }" :tabindex="reorder ? 0 : undefined" :data-move="reorder?.kind"
          :data-id="reorder?.id" :data-k="reorder?.k"
        >
          <UiIcon v-if="icon" :name="icon" :size="18" cls="ui-nic" /><slot name="name">{{ name }}</slot><span v-if="note" class="ui-note"> · {{ note }}</span>
        </span>
        <div v-if="sub || $slots.sub" class="ui-sub"><slot name="sub">{{ sub }}</slot></div>
        <slot name="extra" />
      </div>
      <span v-if="grid.col.tags" class="ui-tg" :style="at(grid.col.tags)"><slot name="tags" /></span>
      <span v-for="(c, i) in grid.meta" :key="c" class="ui-ver" :style="at(c)"><slot :name="`meta${i}`">{{ meta[i] }}</slot></span>
      <span v-if="grid.col.bar" class="ui-rbar" :class="{ 'ui-rbar-end': barEnd }" :style="at(grid.col.bar)"><slot name="bar" /></span>
      <span v-if="grid.col.acts" class="ui-act" :style="at(grid.col.acts)"><slot name="acts" /></span>
      <span v-if="grid.col.sw" class="ui-swc" :style="at(grid.col.sw)"><slot name="sw" /></span>
      <span v-if="grid.col.menu" class="ui-menuc" :style="at(grid.col.menu)"><slot name="menu" /></span>
      <span v-if="grid.col.chev" class="ui-chevc" :style="at(grid.col.chev)">
        <button
          v-if="chev === true" type="button" class="ui-chev" :class="{ 'ui-on': open }" tabindex="-1"
          :aria-label="`Details for ${name || 'this row'}`" @click.stop="emit('open')"
        >
          <UiIcon name="chev" :size="16" />
        </button>
      </span>
    </div>
    <slot v-if="open" name="detail" />
  </div>
</template>

<style>
/* THE list row. The row is a divided line: no fill, square, a line under it; the grid line inside it (ui-r) is the row's
   grid, one column per part. Where the row sits (a group, a panel, a download run) is a place the list provides, and
   the row turns it into a variant of its own. */
.ui-row {
  background: transparent;
  border-bottom: 1px solid var(--line);
  border-radius: 0;
  transition: background-color 0.15s;

  /* its buttons stay a step above the lit row */
  &:hover {
    --ui-btn-bg: color-mix(in srgb, var(--text) 9%, var(--hover));
    --ui-btn-bg-hover: color-mix(in srgb, var(--text) 16%, var(--hover));

    background: var(--hover);
  }

  &.ui-row-open {
    background: var(--sel);
  }

  /* a row being dragged, and a row that moved in the load order */
  &.dragsrc {
    opacity: 0.35;
  }

  &.moved {
    box-shadow: inset 3px 0 0 var(--accent);
  }

  > .ui-r {
    display: grid;
    grid-template-columns: var(--rc);
    gap: var(--ui-gap-m);
    align-items: center;
    padding: 2px var(--ui-gap-m);
    min-height: var(--h);
    border-radius: 0;
    transition: background-color 0.15s;

    /* a row with a line under its name is higher */
    &:has(.ui-sub) {
      padding-top: var(--ui-gap-m);
      padding-bottom: var(--ui-gap-m);
    }

    /* every cell of a row sits in its grid column, so a missing part leaves its column empty */
    > * {
      grid-row: 1;
    }

    &.ui-click {
      cursor: pointer;

      &:hover {
        background: var(--hover);
      }
    }

    &:focus-visible {
      outline: none;
      background: var(--sel);
    }
  }

  &.ui-row-open > .ui-r.ui-click:hover {
    background: transparent;
  }

  .ui-grip {
    display: flex;
    justify-content: center;
    width: 22px;
    color: var(--ctl);
    cursor: grab;
    touch-action: none;
    opacity: 0.5;
    transition: opacity 0.12s;

    &:hover {
      color: var(--text);
    }

    /* a row without a handle keeps its column */
    &.ui-hidden {
      visibility: hidden;
    }

    &.ui-fixed {
      opacity: 0.35;
      cursor: not-allowed;
    }
  }

  &:hover .ui-grip:not(.ui-fixed) {
    opacity: 1;
  }

  .ui-num {
    width: 26px;
    flex: none;
    color: var(--muted);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .ui-li {
    display: inline-flex;
    justify-content: center;
    align-items: center;

    /* a text lead starts where its column header starts */
    &.ui-lt {
      justify-content: flex-start;
      color: var(--muted);
    }
  }

  .ui-nmc {
    min-width: 0;
  }

  .ui-nm {
    display: block;
    max-width: 100%;
    min-width: 0;
    padding-left: var(--ui-gap-l);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;

    &.ui-dim {
      color: var(--muted);
    }

    /* the name in the code font (a file name) */
    &.ui-mono {
      font-family: var(--mono);
      font-size: 0.9em;
      cursor: text;
      user-select: text;
    }
  }

  .ui-nic {
    margin-right: var(--ui-gap-m);
    vertical-align: -4px;
  }

  .ui-note {
    color: var(--muted);
    font-weight: 400;
  }

  .ui-sub {
    max-width: 100%;
    padding-left: var(--ui-gap-l);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font-size: 0.86rem;
  }

  /* the name and the line under it start where the lead ends */
  .ui-li + .ui-nmc > .ui-nm,
  .ui-li + .ui-nmc > .ui-sub {
    padding-left: 0;
  }

  .ui-tg {
    display: flex;
    gap: 6px;
    align-items: center;
    justify-content: flex-start;
    min-width: 0;
  }

  .ui-ver {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font-size: 0.84rem;
    text-align: left;
    font-variant-numeric: tabular-nums;
  }

  .ui-rbar {
    min-width: 0;

    /* buttons in the bar column sit at the end of it */
    &.ui-rbar-end {
      display: flex;
      gap: var(--ui-gap-m);
      justify-content: flex-end;
      align-items: center;
    }
  }

  .ui-act {
    display: flex;
    gap: 6px;
    justify-content: flex-end;
    align-items: center;
  }

  .ui-swc {
    display: flex;
    justify-content: center;
    align-items: center;
    align-self: stretch;
    min-height: 44px;
  }

  /* the menu and the chevron sit centred in their column */
  .ui-menuc,
  .ui-chevc {
    display: flex;
    justify-content: center;
    align-items: center;
  }

  .ui-chev {
    display: flex;
    color: var(--muted);
    transition: transform 0.18s;

    &.ui-on {
      transform: rotate(90deg);
    }
  }
}

/* high contrast: a row is a box with a line around it */
:root[data-hc="1"] .ui-row {
  border: 1px solid var(--line);
}

/* a tall row, and the line under the name wraps */
.ui-row.ui-tall {
  > .ui-r {
    min-height: var(--ui-row-h-tall);
  }

  .ui-sub {
    white-space: normal;
    line-height: 1.35;
  }
}

/* the rows of a group: on the page background, with a divider; the last one has none. On an app page they are transparent
   over the group (a stage in the gallery is a page too) */
.ui-row.ui-row-in-grouped {
  background: var(--bg);

  &:last-child {
    border-bottom: 0;
  }

  &.ui-row-on-page {
    background: transparent;
  }

  &:hover {
    background: var(--hover);
  }
}

/* in a Setup step the rows sit apart by space, not lines */
.ui-row.ui-row-on-setup {
  border-bottom: 0;
}

/* the rows of a panel and of a download run are boxes, apart by a gap: the same box as the folder field */
.ui-row.ui-row-in-panel,
.ui-row.ui-row-in-run {
  > .ui-r {
    box-sizing: border-box;
    padding: 6px var(--ui-pad-card);
    border: 1px solid var(--line);
    border-radius: var(--ui-r-row);
    background: var(--raise2);
  }
}

/* in a run the rows are compact: the list shows whole rows */
.ui-row.ui-row-in-run > .ui-r {
  min-height: var(--ui-row-h-compact);
  padding-top: 2px;
  padding-bottom: 2px;
}

/* the rows of the job card's list: higher, and what the bar column holds sits in one line, the buttons at the end */
.ui-row.ui-row-in-jobs {
  > .ui-r {
    min-height: 44px;
  }

  &.ui-jnow .ui-nm {
    color: var(--text);
  }

  .ui-rbar {
    display: flex;
    align-items: center;
  }
}
</style>
