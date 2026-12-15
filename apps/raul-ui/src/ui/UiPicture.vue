<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A location picture (16:9): the drawn scene for a kind of place, shaped by the profile's look, its trees and the LOD
     quality; the caption under it. No game art. -->
<script setup lang="ts">
import type { SceneOpts } from './art'
import { computed, ref } from 'vue'
import { scene } from './art'
import PlaceScope from './internal/PlaceScope.vue'

const p = defineProps<SceneOpts & {
  caption?: string | undefined
  /* blank: no drawing; the default slot sits in the empty frame (no picture taken yet) */
  blank?: boolean | undefined
  /* zoom and pan: the drawing scaled from the top left corner and moved (pan in fractions of the frame, 0 to -(zoom-1)) */
  zoom?: number | undefined
  pan?: { x: number; y: number } | undefined
}>()

const emit = defineEmits<{
  /* zoom: the wheel turned over the picture, by this factor, at this point of the frame (fractions, 0 to 1) */
  zoom: [by: number, x: number, y: number]
  /* pan: the zoomed picture was dragged, by these fractions of the frame */
  pan: [dx: number, dy: number]
}>()
const svg = computed(() => p.blank
  ? ''
  : scene(p))
const move = computed(() => p.zoom && p.zoom !== 1
  ? { transform: `translate(${((p.pan?.x ?? 0) * 100).toFixed(3)}%,${((p.pan?.y ?? 0) * 100).toFixed(3)}%) scale(${p.zoom.toFixed(3)})` }
  : undefined)
function wheel(ev: WheelEvent): void {
  if (p.blank || !(ev.currentTarget instanceof HTMLElement)) return
  ev.preventDefault()
  const r = ev.currentTarget.getBoundingClientRect()
  /* as far as the wheel turned: a notch is a small step, a touchpad glides (a line or page of delta counts as pixels) */
  const px = ev.deltaY * (ev.deltaMode === 1
    ? 16
    : ev.deltaMode === 2
      ? 400
      : 1)
  emit('zoom', Math.exp(-Math.max(-200, Math.min(200, px)) * 0.0012), (ev.clientX - r.left) / r.width, (ev.clientY - r.top) / r.height)
}
let last: { x: number; y: number } | null = null
const held = ref(false)
function down(ev: PointerEvent): void {
  if (p.blank || (p.zoom ?? 1) <= 1 || !(ev.currentTarget instanceof HTMLElement)) return
  last = { x: ev.clientX, y: ev.clientY }
  held.value = true
  ev.currentTarget.setPointerCapture(ev.pointerId)
}
function drag(ev: PointerEvent): void {
  if (!last || !(ev.currentTarget instanceof HTMLElement)) return
  const r = ev.currentTarget.getBoundingClientRect()
  emit('pan', (ev.clientX - last.x) / r.width, (ev.clientY - last.y) / r.height)
  last = { x: ev.clientX, y: ev.clientY }
}
function up(): void {
  last = null
  held.value = false
}
</script>

<template>
  <figure class="ui-pic">
    <div v-if="$slots.head" class="ui-pic-head"><slot name="head" /></div>
    <div class="ui-pic-art" :class="{ 'ui-blank': blank, 'ui-grab': !blank && (zoom ?? 1) > 1 }" @wheel="wheel" @pointerdown="down" @pointermove="drag" @pointerup="up" @pointercancel="up">
      <!-- eslint-disable-next-line vue/no-v-html -- the drawing is built from fixed shapes, no outside text but the escaped label -->
      <div v-if="!blank" class="ui-pic-scene" :class="{ 'ui-held': held }" :style="move" v-html="svg" />
      <div v-else class="ui-pic-empty"><PlaceScope place="empty"><slot /></PlaceScope></div>
    </div>
    <figcaption v-if="caption" class="ui-pic-cap">{{ caption }}</figcaption>
  </figure>
</template>

<style>
.ui-pic {
  margin: 0;
  display: grid;
  gap: 6px;

  .ui-pic-art {
    aspect-ratio: 16 / 9;
    border-radius: var(--ui-r-row);
    overflow: hidden;

    /* zoomed in: the picture can be dragged */
    &.ui-grab {
      cursor: grab;
      touch-action: none;
    }

    &.ui-blank {
      background: var(--sunk);
      display: flex;
    }

    > .ui-pic-scene {
      width: 100%;
      height: 100%;
      transform-origin: 0 0;

      /* a zoom step glides to its place; a drag follows the pointer at once */
      transition: transform 0.18s ease-out;
      will-change: transform;

      &.ui-held {
        transition: none;
      }

      > svg {
        width: 100%;
        height: 100%;
        display: block;
      }
    }
  }

  .ui-pic-cap {
    color: var(--muted);
  }

  /* the line above the picture: which one it is and what it shows */
  .ui-pic-head {
    display: flex;
    align-items: center;
    gap: var(--ui-gap-m);
    min-width: 0;
    font-size: .88rem;
  }

  /* the words and the action in an empty frame, centred */
  .ui-pic-empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: var(--ui-gap-m);
    text-align: center;
    color: var(--muted);
  }
}
</style>
