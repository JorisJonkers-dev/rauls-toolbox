// SPDX-License-Identifier: GPL-3.0-only
/* How the window looks: less motion, high contrast, larger text. It is about this window and not about the game, so the window
   keeps it itself. The document carries it as attributes, which the styles read. */
import { reactive, watchEffect } from 'vue'

const KEY = 'raul.looks'
function kept(): string[] {
  try {
    return (localStorage.getItem(KEY) ?? '').split(' ')
  } catch {
    return []
  }
}
const before = kept()
export const looks = reactive({
  still: before.includes('still'),
  contrast: before.includes('contrast'),
  large: before.includes('large'),
})

/* shows the looks and keeps them. Call once, when the page starts. */
export function wearLooks(): void {
  watchEffect(() => {
    const { dataset } = document.documentElement
    dataset.hc = looks.contrast
      ? '1'
      : '0'
    dataset.motion = looks.still
      ? '0'
      : '1'
    dataset.fs = looks.large
      ? 'l'
      : 'm'
    try {
      localStorage.setItem(KEY, Object.entries(looks).filter(([, on]) => on).map(([name]) => name).join(' '))
    } catch {
      /* a window without storage forgets them */
    }
  })
}
