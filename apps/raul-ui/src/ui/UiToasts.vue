<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Where toasts stack: bottom of the window, announced politely. The legacy script puts its own toasts in .toasts. -->
<template>
  <div class="toasts ui-toasts" aria-live="polite"><slot /></div>
</template>

<style>
.ui-toasts {
  position: fixed;
  bottom: 40px;
  left: 50%;
  z-index: 55;
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-m);
  width: max-content;
  min-width: min(440px, calc(100vw - 32px));
  max-width: min(720px, calc(100vw - 32px));
  transform: translateX(-50%);
}
</style>
