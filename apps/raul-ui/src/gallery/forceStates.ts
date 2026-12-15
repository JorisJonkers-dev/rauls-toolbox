// SPDX-License-Identifier: GPL-3.0-only
/* Gallery only: copies every :hover, :focus-visible and :focus-within rule of the page's style sheets so that it also
   applies inside a .jg-h (hover) or .jg-f (focus) wrapper. The states then show side by side without a second copy of
   any style. */

const STATES: [RegExp, string][] = [
  [/:hover\b/g, '.jg-hx'],
  [/:focus-visible\b/g, '.jg-fx'],
  [/:focus-within\b/g, ':has(.jg-fx)'],
]
/* the control in a wrapper: a list row, a pick row, a select, then the first field or button */
const CONTROL = [
  '.ui-r',
  '.ui-pick-row',
  '.ui-sel',
  'input',
  'button',
  '[tabindex]',
]

/** Marks the control in every .jg-h and .jg-f wrapper under root, so the copied rules find it. */
export function markStates(root: ParentNode): void {
  for (const [wrap, mark] of [
    ['.jg-h', 'jg-hx'],
    ['.jg-f', 'jg-fx'],
  ] as const) {
    for (const w of root.querySelectorAll(wrap)) {
      const el = CONTROL.map((q) => w.querySelector(q)).find(Boolean)
      el?.classList.add(mark)
    }
  }
}

/**
 * The rules of `rules` that mention a state, as CSS text with the state swapped for its forced class. A layer block
 *  keeps its layer, so a copied rule sits at the same place in the cascade as its original. A nested style rule (native
 *  CSS nesting) is resolved against its parent selector first.
 */
function copy(rules: CSSRuleList, parent?: string): string {
  let css = ''
  for (const r of [...rules]) {
    if (r instanceof CSSLayerBlockRule) {
      const inner = copy(r.cssRules, parent)
      if (inner) css += `@layer ${r.name}{${inner}}`
    } else if (r instanceof CSSMediaRule) {
      const inner = copy(r.cssRules, parent)
      if (inner) css += `@media ${r.conditionText}{${inner}}`
    } else if (r instanceof CSSStyleRule) {
      const sel = resolve(r.selectorText, parent)
      if (!sel.includes('jg-')) {
        for (const [re, to] of STATES) {
          if (re.test(sel)) css += `${sel.replace(re, to)}{${r.style.cssText}}`
          re.lastIndex = 0
        }
      }
      css += copy(r.cssRules, sel)
    }
  }
  return css
}

/** A nested selector against its parent: `&` stands for the parent, a selector without it is a descendant of it. */
function resolve(selector: string, parent?: string): string {
  if (!parent) return selector
  const up = `:is(${parent})`
  return selector.includes('&')
    ? selector.replaceAll('&', up)
    : `${up} ${selector}`
}

let done = false
export function forceStates(): void {
  if (done) return
  done = true
  let css = ''
  for (const s of [...document.styleSheets]) {
    try {
      css += copy(s.cssRules)
    } catch {
      /* a sheet from another origin cannot be read */
    }
  }
  const own = document.createElement('style')
  own.textContent = css
  document.head.append(own)
}
