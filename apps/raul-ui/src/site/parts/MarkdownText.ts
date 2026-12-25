// SPDX-License-Identifier: GPL-3.0-only
/* Draws the text that scripts/markdown.ts made. Every word goes in as text, so nothing in it can become HTML. */
import type { FunctionalComponent, VNodeChild } from 'vue'
import type { Block, Inline } from '../data'
import { h } from 'vue'

/* the id of a heading: no word of a page can be the id of something else on the site */
export const headingId = (id: string): string => `t-${id}`

function words(all: Inline[]): VNodeChild[] {
  return all.flatMap((one) => {
    if (typeof one === 'string') return one
    if (one.is === 'code') return h('code', one.text)
    if (one.is === 'link') return h('a', { href: one.href }, words(one.in))
    return one.is === 'plain'
      ? words(one.in)
      : h(one.is, words(one.in))
  })
}

function blocks(all: Block[], shift: number): VNodeChild[] {
  return all.map((one) => block(one, shift))
}

function block(one: Block, shift: number): VNodeChild {
  switch (one.is) {
    case 'heading':
      return h(`h${Math.min(6, one.level + shift)}`, shift
        ? {}
        : {
            id: headingId(one.id),
          }, words(one.in))
    case 'paragraph':
      return h('p', words(one.in))
    case 'code':
      return h('pre', { tabindex: 0 }, h('code', one.text))
    case 'list':
      return h(one.from === null
        ? 'ul'
        : 'ol', one.from === null || one.from === 1
        ? {}
        : { start: one.from }, one.items.map((item) => h('li', blocks(item, shift))))
    case 'table':
      return h('div', { class: 's-scroll' }, h('table', { class: 's-table' }, [
        h('thead', h('tr', one.head.map((cell) => h('th', { scope: 'col' }, words(cell))))),
        h('tbody', one.rows.map((row) => h('tr', row.map((cell) => h('td', words(cell)))))),
      ]))
    case 'quote':
      return h('blockquote', blocks(one.in, shift))
    case 'line':
      return h('hr')
  }
}

/* shift: how many levels the headings go down, for a text inside a part of a page; they are no targets of a link then */
export const MarkdownText: FunctionalComponent<{ text: Block[]; shift?: number }> = ({ text, shift = 0 }) => blocks(text, shift)
MarkdownText.props = ['text', 'shift']

export const InlineText: FunctionalComponent<{ text: Inline[] }> = ({ text }) => words(text)
InlineText.props = ['text']
