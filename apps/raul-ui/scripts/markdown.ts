// SPDX-License-Identifier: GPL-3.0-only
/* Reads the Markdown of the guide and of release notes when the site is built. What comes out is a tree of texts and never HTML:
   a tag in the source is text on the page, and only what `resolve` accepts is a link. It knows what the pages of this repository
   use: headings, paragraphs, lists, tables, code, quotes, links and emphasis. A comment is left out, and a picture is its
   description, because the site has no picture. */
import type { Block, Inline } from '../src/site/data'
import { plain } from '../src/site/words.ts'

/* where a link of the source leads on the site; null: it is no link */
export type Resolve = (href: string) => string | null

/* the text of a heading as part of an address, the way GitHub writes it, so that a link to it works in both places */
export function slug(text: string): string {
  return text.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-')
}

const isWord = (sign: string | undefined): boolean => sign !== undefined && /[\p{L}\p{N}_]/u.test(sign)
const isSpace = (sign: string | undefined): boolean => sign === undefined || !sign.trim()

/* How deep quotes, lists, links and emphasis may stand in each other; what is deeper is text. No page comes near it, and a text
   that went on for ever would stop the build and the browser. */
const DEEPEST = 20

/* how often the sign at a place stands there in a row */
function run(text: string, at: number): number {
  let end = at
  while (end < text.length && text[end] === text[at]) end++
  return end - at
}

/* the place after a stretch of code that starts here; the same place when none does */
function afterCode(text: string, at: number): number {
  const n = run(text, at)
  for (let from = text.indexOf('`', at + n); from >= 0;) {
    const m = run(text, from)
    if (m === n) return from + m
    from = text.indexOf('`', from + m)
  }
  return at
}

/* the next place where `found` says yes, without what stands in code or after a backslash; -1 when there is none */
function next(text: string, from: number, found: (at: number) => boolean): number {
  for (let at = from; at < text.length;) {
    if (text[at] === '\\') {
      at += 2
    } else if (text[at] === '`') {
      const end = afterCode(text, at)
      at = end > at
        ? end
        : at + run(text, at)
    } else if (found(at)) {
      return at
    } else {
      at++
    }
  }
  return -1
}

/* the place of each bracket that is closed, and where it is */
function pairs(text: string, open: string, close: string): Map<number, number> {
  const found = new Map<number, number>()
  const opened: number[] = []
  next(text, 0, (at) => {
    if (text[at] === open) opened.push(at)
    const from = text[at] === close
      ? opened.pop()
      : undefined
    if (from !== undefined) found.set(from, at)
    return false
  })
  return found
}

/* the end of the emphasis whose words start at `from`: the same signs, right after a word and not before one */
function emphasisEnd(text: string, from: number, sign: string): number {
  return next(text, from + 1, (i) => {
    if (!text.startsWith(sign, i) || isSpace(text[i - 1])) return false
    return sign.length === 2 || (text[i - 1] !== sign && text[i + 1] !== sign && !isWord(text[i + 1]))
  })
}

export function inline(source: string, resolve: Resolve, level = 0): Inline[] {
  const text = source.replaceAll('\n', ' ')
  if (level > DEEPEST) return [text]
  const out: Inline[] = []
  let at = 0
  /* the signs of emphasis that close nowhere in the rest of the text, so that no later one looks for its end again */
  const unclosed = new Set<string>()
  const squares = pairs(text, '[', ']')
  const rounds = pairs(text, '(', ')')
  function add(one: Inline, end: number): void {
    const last = out.at(-1)
    /* neighbouring texts are one */
    if (typeof one === 'string' && typeof last === 'string') out[out.length - 1] = last + one
    else if (one !== '') out.push(one)
    at = end
  }
  /* a link that leads nowhere keeps its words */
  function link(href: string, words: Inline[], end: number): void {
    const to = resolve(href)
    if (to === null) add({ is: 'plain', in: words }, end)
    else add({ is: 'link', href: to, in: words }, end)
  }
  function code(): boolean {
    const end = afterCode(text, at)
    const n = run(text, at)
    if (end === at) {
      add(text.slice(at, at + n), at + n)
      return true
    }
    const inside = text.slice(at + n, end - n)
    const padded = inside.startsWith(' ') && inside.endsWith(' ') && inside.trim()
    add({
      is: 'code',
      text: padded
        ? inside.slice(1, -1)
        : inside,
    }, end)
    return true
  }
  /* `[words](address "title")`, and a picture with a `!` in front, of which the words stay */
  function brackets(picture: boolean): boolean {
    const from = picture
      ? at + 1
      : at
    const middle = squares.get(from)
    if (middle === undefined) return false
    const end = rounds.get(middle + 1)
    if (end === undefined) return false
    const words = text.slice(from + 1, middle)
    const [address = ''] = text.slice(middle + 2, end).trim().split(' ')
    if (picture) add(words, end + 1)
    else link(address.replace(/^<|>$/g, ''), inline(words, () => null, level + 1), end + 1)
    return true
  }
  function address(): boolean {
    const inAngles = text[at] === '<'
    const [found = ''] = /^[^\s<>]*/.exec(text.slice(inAngles
      ? at + 1
      : at)) ?? []
    if (!/^(?:https?:\/\/|mailto:)./.test(found) || (inAngles && text[at + 1 + found.length] !== '>')) return false
    let end = found.length
    if (!inAngles) {
      while (/[.,:;!?"')\]*_]/.test(found.charAt(end - 1))) end--
    }
    link(found.slice(0, end), [
      found.slice(0, end),
    ], at + end + (inAngles ? 2 : 0))
    return true
  }
  function emphasis(): boolean {
    const one = text[at] ?? ''
    const strong = run(text, at) >= 2
    const sign = strong
      ? one + one
      : one
    if (isWord(text[at - 1]) || isSpace(text[at + sign.length]) || unclosed.has(sign)) return false
    const end = emphasisEnd(text, at + sign.length, sign)
    if (end < 0) {
      unclosed.add(sign)
      return false
    }
    add({
      is: strong ? 'strong' : 'em',
      in: inline(text.slice(at + sign.length, end), resolve, level + 1),
    }, end + sign.length)
    return true
  }
  /* whether something other than text starts here; then it is read */
  function starts(sign: string, after: string | undefined): boolean {
    switch (sign) {
      case '\\':
        if (after === undefined || isWord(after) || isSpace(after)) return false
        add(after, at + 2)
        return true
      case '`':
        return code()
      case '[':
        return brackets(false)
      case '!':
        return after === '[' && brackets(true)
      case '<':
        return address()
      case 'h':
        return !isWord(text[at - 1]) && address()
      case '*':
      case '_':
        return emphasis()
      default:
        return false
    }
  }
  while (at < text.length) {
    const sign = text[at] ?? ''
    if (starts(sign, text[at + 1])) continue
    /* signs that open no emphasis are not tried again one by one */
    const n = sign === '*' || sign === '_'
      ? run(text, at)
      : 1
    add(text.slice(at, at + n), at + n)
  }
  return out
}

/* the start of an item: how deep its words stand, and its number */
interface Item { indent: number; deep: number; number: number | null }
function itemOf(line: string): Item | null {
  const words = line.trimStart()
  const indent = line.length - words.length
  const [mark = '', number] = /^(?:[-*+]|(\d{1,9})[.)])(?=\s)/.exec(words) ?? []
  const rest = words.slice(mark.length)
  return mark && rest.trim()
    ? {
        indent,
        deep: line.length - rest.trimStart().length,
        number: number === undefined
          ? null
          : Number(number),
      }
    : null
}

/* a line of signs, such as `---` */
function isLine(line: string): boolean {
  const signs = line.replace(/\s/g, '')
  return signs.length >= 3 && ['-', '*', '_'].some((one) => signs === one.repeat(signs.length))
}

/* the marks that open code: three signs or more, and no such sign after them */
function fenceOf(line: string): string {
  const words = line.trimStart()
  const marks = /^[`~]/.test(words)
    ? words.slice(0, run(words, 0))
    : ''
  return marks.length >= 3 && !words.slice(marks.length).includes(marks.charAt(0))
    ? marks
    : ''
}

/* the cells of a row of a table; `\|` is a sign of a cell */
function cells(row: string): string[] {
  const words = row.trim()
  const inside = words.slice(words.startsWith('|')
    ? 1
    : 0, words.endsWith('|') && !words.endsWith('\\|')
    ? -1
    : undefined)
  return inside.split(/(?<!\\)\|/).map((cell) => cell.trim().replaceAll('\\|', '|'))
}
function isTable(head: string, under: string): boolean {
  return head.includes('|') && under.includes('|') && cells(under).every((cell) => /^:?-+:?$/.test(cell))
}

const isQuote = (line: string): boolean => line.trimStart().startsWith('>')
const headingOf = (line: string): string => /^#{1,6}(?=\s+\S)/.exec(line)?.[0] ?? ''
const isComment = (line: string): boolean => line.trimStart().startsWith('<!--')

export function markdown(source: string, resolve: Resolve): Block[] {
  return blocks(source.replaceAll('\r\n', '\n').split('\n'), resolve, new Map())
}

/* `ids` counts the headings with the same words, for the whole page */
function blocks(lines: string[], resolve: Resolve, ids: Map<string, number>, level = 0): Block[] {
  if (level > DEEPEST) {
    return [
      {
        is: 'paragraph',
        in: [
          lines.join(' '),
        ],
      },
    ]
  }
  const out: Block[] = []
  let at = 0
  const line = (n: number): string => lines[n] ?? ''

  /* whether something other than the rest of a paragraph starts here. A number that opens a list in the middle of a text is 1. */
  function starts(n: number): boolean {
    const item = itemOf(line(n))
    return !!fenceOf(line(n)) || !!headingOf(line(n)) || isLine(line(n)) || isQuote(line(n)) || isComment(line(n))
      || isTable(line(n), line(n + 1)) || (!!item && (item.number ?? 1) === 1)
  }
  function comment(): void {
    while (at < lines.length && !line(at).includes('-->')) at++
    at++
  }
  function code(marks: string): Block {
    const indent = line(at).length - line(at).trimStart().length
    const inside: string[] = []
    for (at++; at < lines.length; at++) {
      const words = line(at).trim()
      if (words.length >= marks.length && words === marks.charAt(0).repeat(words.length)) break
      inside.push(line(at).slice(Math.min(indent, Math.max(0, line(at).search(/\S/)))))
    }
    at++
    return {
      is: 'code',
      text: inside.join('\n'),
    }
  }
  function heading(marks: string): Block {
    const words = line(at++).slice(marks.length).trim()
    const inside = inline(words.replace(/\s#+$/, '').trimEnd(), resolve)
    const id = slug(plain(inside))
    const same = ids.get(id) ?? 0
    ids.set(id, same + 1)
    return {
      is: 'heading',
      level: marks.length,
      id: same
        ? `${id}-${same}`
        : id,
      in: inside,
    }
  }
  function quote(): Block {
    const from = at
    while (at < lines.length && isQuote(line(at))) at++
    return {
      is: 'quote',
      in: blocks(lines.slice(from, at).map((one) => one.trimStart().replace(/^> ?/, '')), resolve, ids, level + 1),
    }
  }
  function table(): Block {
    const row = (one: string): Inline[][] => cells(one).map((cell) => inline(cell, resolve))
    const head = row(line(at))
    const rows: Inline[][][] = []
    for (at += 2; line(at).includes('|'); at++) {
      const its = row(line(at))
      /* every row is as wide as the head */
      rows.push(head.map((_, n) => its[n] ?? []))
    }
    return { is: 'table', head, rows }
  }
  /* what stands as deep as the words of an item belongs to it, and so does the rest of a paragraph */
  function itemLines(deep: number): string[] {
    const its = [
      line(at).slice(deep),
    ]
    for (at++; at < lines.length; at++) {
      const indent = line(at).search(/\S/)
      if (indent >= deep) its.push(line(at).slice(deep))
      else if (indent < 0) its.push('')
      else if (!line(at - 1).trim() || starts(at) || itemOf(line(at))) break
      else its.push(line(at).trimStart())
    }
    return its
  }
  function list(first: Item): Block {
    const items: Block[][] = []
    let item: Item | null = first
    while (item && (item.number === null) === (first.number === null) && item.indent < first.deep) {
      items.push(blocks(itemLines(item.deep), resolve, ids, level + 1))
      item = itemOf(line(at))
    }
    return { is: 'list', from: first.number, items }
  }
  function paragraph(): Block {
    const from = at++
    while (at < lines.length && line(at).trim() && !starts(at)) at++
    return {
      is: 'paragraph',
      in: inline(lines.slice(from, at).map((one) => one.trim()).join('\n'), resolve),
    }
  }

  while (at < lines.length) {
    const now = line(at)
    const item = itemOf(now)
    if (!now.trim()) {
      at++
    } else if (isComment(now)) {
      comment()
    } else if (fenceOf(now)) {
      out.push(code(fenceOf(now)))
    } else if (headingOf(now)) {
      out.push(heading(headingOf(now)))
    } else if (isLine(now)) {
      out.push({ is: 'line' })
      at++
    } else if (isQuote(now)) {
      out.push(quote())
    } else if (isTable(now, line(at + 1))) {
      out.push(table())
    } else {
      out.push(item
        ? list(item)
        : paragraph())
    }
  }
  return out
}
