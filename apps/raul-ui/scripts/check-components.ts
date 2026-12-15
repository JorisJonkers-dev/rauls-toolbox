// SPDX-License-Identifier: GPL-3.0-only
/* Checks that need no browser, run by `pnpm check`:
   1. every shared component (src/ui/Ui*.vue) is exported from src/ui/index.ts and shown in the gallery, so a component
      cannot exist that nobody can look at;
   2. a component the app does not use yet is on the WAITING list (built ahead of the page that will use it); the list
      only shrinks: an entry that is used, or gone, must be taken off;
   3. a component's classes are its own: in src/ui every class a template sets starts with `ui-`, except the bare hooks
      the legacy JS still selects (HOOKS) and the debts on PENDING_BARE (the list only shrinks);
   4. a component's <style> selects only its own `ui-` classes: a class another component's template sets is that
      component's, to be changed through a prop or a place (context.ts), not by a selector. */
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { basename, join } from 'node:path'
import process from 'node:process'

const ROOT = new URL('..', import.meta.url).pathname
/* built ahead of the legacy page that will use them: take a name off when a page uses it */
const WAITING = new Set([
  'UiWindow', // the desktop window frame, built ahead of the app that will use it
])

/* bare classes the legacy JS (../demo/src) or the bridge selects in the Vue app's own DOM, so they stay on the element;
   each names the file and the call. Checked at run time by logging every selector the legacy script runs: the others
   (the group header's click, the footer's foot, a page's pg, the tip's svgtip) matched nothing the script uses any more. */
const HOOKS = new Set([
  'abar', // core.js placeBars: the floating action bar is placed
  'btn', // actions.js: the buttons of a dialog (.dlg .cca .btn), set on UiButton in the dialog place only
  'cca', // actions.js: the dialog's button row, to find the default button
  'danger', // actions.js: the default button of a dialog (.btn.danger)
  'dlg', // actions.js: the open dialog
  'main', // core.js placeBars: the page area is measured
  'mrow', // actions.js: a dragged mod or plugin row (.mrow[data-mod], .mrow[data-plugin])
  'mscroll', // actions.js (drag scrolls it), core.js, bridge.ts: the scrolling page
  'primary', // actions.js: the default button of a dialog (.btn.primary)
  'rows', // actions.js: the body of a group a mod is dragged into (a group card without it is folded)
  'toast', // core.js: a toast (.toast[data-key]), its hover pause
  'toasts', // core.js placeBars: the toast stack moves up above a bar
  'vbar', // core.js placeBars: the changes bar
  'wiz', // core.js, bridge.ts: the Setup area, scrolled to the top
])
/* component: bare classes it still sets for its own style (rename each to `ui-...`, then take it off) */
const PENDING_BARE: Record<string, string[]> = {}
function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n)
    return statSync(p).isDirectory()
      ? walk(p)
      : [p]
  })
}
const read = (p: string): string => readFileSync(p, 'utf8')
const src = walk(join(ROOT, 'src')).filter((p) => /\.(?:vue|ts)$/.test(p))
const ui = src.filter((p) => /\/src\/ui\/[A-Z]\w+\.vue$/.test(p)).map((p) => basename(p, '.vue'))
const index = read(join(ROOT, 'src/ui/index.ts'))
const gallery = src.filter((p) => p.includes('/src/gallery/')).map(read).join('\n')
const app = src.filter((p) => !p.includes('/src/gallery/') && !p.includes('/src/ui/index.ts'))
const uses = (name: string, text: string): boolean => new RegExp(`\\b${name}\\b`).test(text)

const errors: string[] = []
for (const name of ui) {
  if (!uses(name, index)) errors.push(`${name}: not exported from src/ui/index.ts`)
  const shown = uses(name, gallery)
  if (!shown) errors.push(`${name}: not shown in the gallery (src/gallery)`)
  const used = app.some((p) => !p.endsWith(`/${name}.vue`) && uses(name, read(p)))
  if (!used && !WAITING.has(name)) errors.push(`${name}: used nowhere in the app; use it, remove it, or list it as WAITING`)
  if (used && WAITING.has(name)) errors.push(`${name}: is used now, take it off WAITING`)
}
for (const name of WAITING) {
  if (!ui.includes(name)) errors.push(`${name}: listed in this check but there is no such component`)
}
/* the part of a .vue file outside its <style> block, and the <style> block */
function parts(text: string): { code: string; css: string } {
  const i = text.indexOf('<style>')
  return i < 0
    ? { code: text, css: '' }
    : {
        code: text.slice(0, i),
        css: text.slice(i).replace(/\/\*[\s\S]*?\*\//g, ''),
      }
}
const uiFiles = src.filter((p) => /\/src\/ui\/[A-Z]\w+\.vue$/.test(p))
/* classes a template sets: static class="...", and in :class the quoted strings and the keys of an object */
function setClasses(code: string): Set<string> {
  const out = new Set<string>()
  const tpl = code.slice(code.indexOf('<template>'))
  for (const m of tpl.matchAll(/(?<![:\w@-])class="([^"]*)"/g)) {
    for (const c of (m[1] ?? '').split(/\s+/)) {
      if (c && !c.includes('{')) out.add(c)
    }
  }
  for (const m of tpl.matchAll(/:class="([^"]*)"/g)) {
    /* a string compared with, or looked up in a list, is a value, not a class */
    const v = (m[1] ?? '').replace(/\[[^\]]*\]\.includes/g, '')
    for (const q of v.matchAll(/(?<![=!]==? )'([\w -]+)'/g)) {
      for (const c of (q[1] ?? '').split(/\s+/)) {
        if (c) out.add(c)
      }
    }
    /* a class built from a template literal: its fixed front must be a ui- class too */
    for (const q of v.matchAll(/`([a-z][\w-]*)\$\{/g)) {
      if (q[1]) out.add(q[1])
    }
    for (const o of v.matchAll(/(?<!\$)\{([^{}]*)\}/g)) {
      for (const e of (o[1] ?? '').split(',')) {
        const k = /^\s*([a-z][\w-]*)\s*(?::|$)/.exec(e)
        if (k?.[1]) out.add(k[1])
      }
    }
  }
  return out
}
/* the prefixes of classes built with ${...}: `ui-row-in-${where}` */
function dynamic(code: string): string[] {
  return [
    ...code.matchAll(/(ui-[\w-]*)\$\{/g),
  ].map((m) => m[1] ?? '')
}
const owned = new Map<string, Set<string>>()
const prefixes = new Map<string, string[]>()
for (const p of uiFiles) {
  const name = basename(p, '.vue')
  const { code } = parts(read(p))
  owned.set(name, setClasses(code))
  prefixes.set(name, dynamic(code))
}
for (const p of uiFiles) {
  const name = basename(p, '.vue')
  const { css } = parts(read(p))
  const bare = [
    ...(owned.get(name) ?? []),
  ].filter((c) => !c.startsWith('ui-') && !HOOKS.has(c))
  const pendBare = PENDING_BARE[name] ?? []
  for (const c of bare) {
    if (!pendBare.includes(c)) errors.push(`${name}: sets the bare class "${c}"; name it ui-... (or it is a legacy hook: add it to HOOKS)`)
  }
  for (const c of pendBare) {
    if (!bare.includes(c)) errors.push(`${name}: "${c}" is gone, take it off PENDING_BARE`)
  }
  const mine = (c: string): boolean => (owned.get(name)?.has(c) ?? false)
    || (prefixes.get(name) ?? []).some((q) => c.startsWith(q))
    || c === `ui-${name.slice(2).toLowerCase()}`
    || c.startsWith(`ui-${name.slice(2).toLowerCase()}-`)
  const foreign = new Set<string>()
  for (const m of css.matchAll(/\.(ui-[\w-]+)/g)) {
    const c = m[1] ?? ''
    if (mine(c)) continue
    const other = [
      ...owned.entries(),
    ].some(([n, set]) => n !== name && (set.has(c) || (prefixes.get(n) ?? []).some((q) => c.startsWith(q))))
    if (other) foreign.add(c)
  }
  for (const c of foreign) {
    errors.push(`${name}: its style selects .${c}, which another component sets; use a prop or a place`)
  }
}

if (errors.length) {
  console.error(errors.join('\n'))
  console.error(`\n${errors.length} problem(s)`)
  process.exit(1)
}
process.stdout.write(`components: ${ui.length} shared, all exported, shown and used\n`)
