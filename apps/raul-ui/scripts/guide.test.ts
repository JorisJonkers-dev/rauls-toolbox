// SPDX-License-Identifier: GPL-3.0-only
import type { Block, Inline } from '../src/site/data'
import assert from 'node:assert/strict'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { it } from 'node:test'
import { plain, textOf } from '../src/site/words'
import { guide, notes, REPOSITORY, resolver } from './guide'
import { EXAMPLE } from './site'

/* every link of a text */
function links(blocks: Block[]): string[] {
  const within = (all: Inline[]): string[] => all.flatMap((one) => {
    if (typeof one === 'string' || one.is === 'code') return []
    return one.is === 'link'
      ? [
          one.href,
          ...within(one.in),
        ]
      : within(one.in)
  })
  return blocks.flatMap((one) => {
    if (one.is === 'list') return one.items.flatMap(links)
    if (one.is === 'table') return [one.head, ...one.rows].flat().flatMap(within)
    if (one.is === 'quote') return links(one.in)
    return one.is === 'heading' || one.is === 'paragraph'
      ? within(one.in)
      : []
  })
}

it('a page has its title and its summary above its text', () => {
  const [start, rest] = guide(EXAMPLE)
  assert.deepEqual(start?.pages.map((page) => page.name), ['profiles', 'glossary'])
  assert.deepEqual(rest?.pages.map((page) => page.name), ['trash'])
  const page = start?.pages[0]
  assert.ok(page)
  assert.equal(page.title, 'Profiles')
  assert.equal(plain(page.summary), 'Keep several lists of mods side by side, and change between them with raul profile select.')
  assert.deepEqual(page.text[0], {
    is: 'paragraph',
    in: ['A page of an example. It has one of everything that a page can hold.'],
  })
  assert.match(textOf(page), /moves one to the trash; see another page/)
})

it('a summary may start with code, and a line in a block of code is none', () => {
  const folder = mkdtempSync(join(tmpdir(), 'raul-guide-'))
  try {
    mkdirSync(join(folder, 'docs/features'), { recursive: true })
    writeFileSync(join(folder, 'docs/features/one.md'), '# One\n\n```\nSummary: no\n```\n\nSummary: `one` does it,\nand more.\n')
    const [page] = guide(folder)[0]?.pages ?? []
    assert.deepEqual(page?.summary, [
      { is: 'code', text: 'one' },
      ' does it, and more.',
    ])
    assert.deepEqual(page?.text, [
      { is: 'code', text: 'Summary: no' },
    ])
  } finally {
    rmSync(folder, { recursive: true })
  }
})

it('a link leads to a page of the guide, to a file on GitHub, or nowhere', () => {
  const pages = new Map([
    ['profiles', 'docs/features/profiles.md'],
    ['glossary', 'GLOSSARY.md'],
  ])
  const resolve = resolver('docs/features/trash.md', pages)
  const to: [string, string | null][] = [
    ['profiles.md', '#/guide/profiles'],
    ['./profiles.md#how-to-use-it', '#/guide/profiles/how-to-use-it'],
    ['../../GLOSSARY.md', '#/guide/glossary'],
    ['../adr/README.md#x', `${REPOSITORY}/blob/main/docs/adr/README.md#x`],
    ['https://example.org/a#b', 'https://example.org/a#b'],
    ['javascript:alert(1)', null],
    ['JavaScript:alert(1)', null],
    ['data:text/html,x', null],
    ['//example.org', null],
    ['../../../outside.md', null],
  ]
  for (const [href, where] of to) assert.equal(resolve(href), where, href)
  assert.equal(resolver('docs/features/trash.md', new Map([
    ['trash', 'docs/features/trash.md'],
  ]))('#state'), '#/guide/trash/state')
  assert.deepEqual(links(notes('[a](docs/x.md) [b](#c)')), [`${REPOSITORY}/blob/main/docs/x.md`, `${REPOSITORY}/blob/main/#c`])
})
