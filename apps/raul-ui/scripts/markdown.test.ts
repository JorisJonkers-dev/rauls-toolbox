// SPDX-License-Identifier: GPL-3.0-only
import type { Block } from '../src/site/data'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { plain } from '../src/site/words'
import { inline, markdown, slug } from './markdown'

const same = (href: string): string => href
const read = (source: string): Block[] => markdown(source, same)
function words(text: string): Block {
  return {
    is: 'paragraph',
    in: [text],
  }
}

it('paragraphs, headings, lines and comments', () => {
  assert.deepEqual(read('# A `b` c #\n\none\ntwo\r\n\n---\n<!-- not\nthis -->\n## A b c\nthree'), [
    {
      is: 'heading',
      level: 1,
      id: 'a-b-c',
      in: [
        'A ',
        { is: 'code', text: 'b' },
        ' c',
      ],
    },
    words('one two'),
    { is: 'line' },
    {
      is: 'heading',
      level: 2,
      id: 'a-b-c-1',
      in: ['A b c'],
    },
    words('three'),
  ])
  assert.equal(slug('What `raul` does, & how: C_d-e'), 'what-raul-does--how-c_d-e')
})

it('code keeps every character and every space', () => {
  assert.deepEqual(read('```sh\na  <b> # *c*\n\n  d\n```\nafter'), [
    { is: 'code', text: 'a  <b> # *c*\n\n  d' },
    words('after'),
  ])
  assert.deepEqual(read('````\n```\n````'), [
    { is: 'code', text: '```' },
  ])
  assert.deepEqual(read('```\nnever closed'), [
    { is: 'code', text: 'never closed' },
  ])
})

it('lists hold paragraphs, code and other lists', () => {
  assert.deepEqual(read('- one\n  goes on\nand on\n- two\n  - deep\n\n  more\n\n  ```\n  x\n  ```\n\nafter'), [
    {
      is: 'list',
      from: null,
      items: [
        [
          words('one goes on and on'),
        ],
        [
          words('two'),
          {
            is: 'list',
            from: null,
            items: [
              [
                words('deep'),
              ],
            ],
          },
          words('more'),
          { is: 'code', text: 'x' },
        ],
      ],
    },
    words('after'),
  ])
  assert.deepEqual(read('3. a\n4. b\n- c'), [
    {
      is: 'list',
      from: 3,
      items: [
        [
          words('a'),
        ],
        [
          words('b'),
        ],
      ],
    },
    {
      is: 'list',
      from: null,
      items: [
        [
          words('c'),
        ],
      ],
    },
  ])
  assert.deepEqual(read('- a\n\n- b'), [
    {
      is: 'list',
      from: null,
      items: [
        [
          words('a'),
        ],
        [
          words('b'),
        ],
      ],
    },
  ])
  assert.deepEqual(read('In\n2026. it is'), [
    words('In 2026. it is'),
  ])
})

it('a table is as wide as its head, and a bar can stand in a cell', () => {
  assert.deepEqual(read('| a | b |\n| --- | :-: |\n| `x \\| y` | 1 |\n| 2 |\nafter'), [
    {
      is: 'table',
      head: [
        ['a'],
        ['b'],
      ],
      rows: [
        [
          [
            { is: 'code', text: 'x | y' },
          ],
          ['1'],
        ],
        [
          ['2'],
          [],
        ],
      ],
    },
    words('after'),
  ])
})

it('quotes hold blocks', () => {
  assert.deepEqual(read('> one\n> two\n>\n> - a'), [
    {
      is: 'quote',
      in: [
        words('one two'),
        {
          is: 'list',
          from: null,
          items: [
            [
              words('a'),
            ],
          ],
        },
      ],
    },
  ])
})

it('emphasis, code and links in a line', () => {
  assert.deepEqual(inline('a **b `*` c** *d* _e_ `` f`g ``', same), [
    'a ',
    {
      is: 'strong',
      in: [
        'b ',
        { is: 'code', text: '*' },
        ' c',
      ],
    },
    ' ',
    {
      is: 'em',
      in: ['d'],
    },
    ' ',
    {
      is: 'em',
      in: ['e'],
    },
    ' ',
    { is: 'code', text: 'f`g' },
  ])
  assert.deepEqual(inline('[a `b`](x.md#c "t"), <https://d.org/e> and https://f.org/g.', same), [
    {
      is: 'link',
      href: 'x.md#c',
      in: [
        'a ',
        { is: 'code', text: 'b' },
      ],
    },
    ', ',
    {
      is: 'link',
      href: 'https://d.org/e',
      in: ['https://d.org/e'],
    },
    ' and ',
    {
      is: 'link',
      href: 'https://f.org/g',
      in: ['https://f.org/g'],
    },
    '.',
  ])
})

it('what only looks like emphasis is text', () => {
  for (const text of [
    '*.esp and *.esm',
    'snake_case_name',
    '2 * 3 * 4',
    'a ` b',
    '**',
    '[x] y',
    'a_b_',
  ]) {
    assert.deepEqual(inline(text, same), [text], text)
  }
  assert.deepEqual(inline('\\*a\\* \\| \\`', same), ['*a* | `'])
})

it('HTML is text, and a link that leads nowhere keeps its words', () => {
  assert.deepEqual(read('<b onclick="x">a</b>\n<script>alert(1)</script>'), [
    words('<b onclick="x">a</b> <script>alert(1)</script>'),
  ])
  const found = inline('[click **here**](javascript:alert(1)) ![a picture](x.png)', (href) => href.startsWith('javascript:')
    ? null
    : href)
  assert.equal(plain(found), 'click here a picture')
  assert.doesNotMatch(JSON.stringify(found), /javascript|"link"/)
})

it('a source that closes nothing is read to its end, however long it is', () => {
  for (const sign of [
    '*a ',
    '_a ',
    '[',
    '**a ',
    '[a](',
    '`',
    '<',
    '> ',
    '- ',
    '|-|\n',
  ]) assert.ok(read(sign.repeat(2000)).length > 0, sign)
  assert.deepEqual(inline('[a](b **c', same), ['[a](b **c'])
})

it('what stands too deep in something else is text, and none of it is lost', () => {
  for (const [sign, words] of [
    ['> ', 'a'],
    ['**a ', '**a'],
    ['[', '](b)'],
  ] as const) {
    const source = sign.repeat(400) + words.repeat(400)
    assert.ok(JSON.stringify(read(source)).length > 400, sign)
  }
  assert.deepEqual(inline('[ a [b](c) [d', same), [
    '[ a ',
    {
      is: 'link',
      href: 'c',
      in: ['b'],
    },
    ' [d',
  ])
})
