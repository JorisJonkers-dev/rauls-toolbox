// SPDX-License-Identifier: GPL-3.0-only
/* Checks that need no browser, run by `pnpm check`:
   1. every shared component (src/ui/Ui*.vue) is exported from src/ui/index.ts and shown in the gallery, so a component
      cannot exist that nobody can look at;
   2. every shared component is used by the app;
   3. a component's classes are its own: in src/ui every class a template sets starts with `ui-`;
   4. a component's <style> selects only its own `ui-` classes: a class another component's template sets is that
      component's, to be changed through a prop or a place (context.ts), not by a selector. */
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { basename, join } from 'node:path'
import process from 'node:process'

const ROOT = new URL('..', import.meta.url).pathname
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
  if (!used) errors.push(`${name}: used nowhere in the app; use it or remove it`)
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
  for (const c of owned.get(name) ?? []) {
    if (!c.startsWith('ui-')) errors.push(`${name}: sets the bare class "${c}"; name it ui-...`)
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
