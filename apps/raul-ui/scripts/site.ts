// SPDX-License-Identifier: GPL-3.0-only
/* Puts the data of the site into its page: a plugin for `vite build --mode site` and `--mode site-example`.

   `site` is the real one. It reads the folder in SITE_DATA, which `cargo xtask tally site` and `cargo xtask site-data` wrote,
   and stops without it, so made-up numbers are never published. Its guide is the Markdown of this repository. `site-example`
   takes the made-up data and the made-up guide of this package. Both take the demo that `--mode demo` built before. */
import type { Plugin } from 'vite'
import type { Progress, Release, Roadmap, SiteData } from '../src/site/data'
import type { Picture } from '../src/site/pictures'
import { cpSync, existsSync, globSync, readFileSync, statSync } from 'node:fs'
import { join, resolve } from 'node:path'
import process from 'node:process'
import { DATA_ID } from '../src/site/data.ts'
import { COMPARES, file, HERO, ROWS, widths } from '../src/site/pictures.ts'
import { guide, notes } from './guide.ts'

const ROOT = new URL('..', import.meta.url).pathname
/* the made-up data, in the same places as the real one */
export const EXAMPLE = join(ROOT, 'src/site/example')
const REPOSITORY = join(ROOT, '../..')
/* the demo, one file with everything in it */
const DEMO = join(ROOT, 'dist/index.html')

/* The rule that a visitor's browser asks no other host, said to the browser itself. A style may stand in the page, because Vue
   sets the width of a bar there; a script may not. */
export const POLICY = [
  "default-src 'none'",
  "script-src 'self'",
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "frame-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
].join('; ')

/* a document of the folder; null when nobody wrote it, or when it is empty */
function read(folder: string, name: string): unknown {
  const path = join(folder, name)
  const text = existsSync(path)
    ? readFileSync(path, 'utf8').trim()
    : ''
  if (!text) return null
  try {
    return JSON.parse(text)
  } catch (error) {
    throw new Error(`${path} is no JSON document`, { cause: error })
  }
}

/* a document has to have the form that the pages were written for */
function inForm<T extends { schema: string }>(document: unknown, schema: string): T | null {
  const found: T | null = JSON.parse(JSON.stringify(document))
  if (found && found.schema !== schema) throw new Error(`the site reads \`${schema}\`, and this is \`${found.schema}\``)
  return found
}

/* everything the pages show: the data of a folder, and the guide of a repository */
export function collect(folder: string, repository: string, madeUp: boolean): SiteData {
  if (!existsSync(folder) || !statSync(folder).isDirectory()) throw new Error(`there is no folder ${folder}`)
  const releases: (Omit<Release, 'notes'> & { notes: string })[] | null = JSON.parse(JSON.stringify(read(folder, 'releases.json')))
  if (releases && !Array.isArray(releases)) throw new Error('the releases are no list')
  return {
    madeUp,
    progress: inForm<Progress>(read(folder, 'progress/progress.json'), 'tally-progress.v1'),
    roadmap: inForm<Roadmap>(read(folder, 'roadmap.json'), 'site-roadmap.v1'),
    releases: (releases ?? []).map((release) => ({
      ...release,
      notes: notes(release.notes),
    })),
    guide: guide(repository),
    files: globSync('progress/**/*.{html,svg}', { cwd: folder }).map((path) => path.replaceAll('\\', '/')).sort(),
  }
}

/* JSON that cannot end the element it stands in */
export function inPage(value: unknown): string {
  return JSON.stringify(value).replaceAll('<', '\\u003c')
}

const inHtml = (text: string): string => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;')

function image(picture: Picture): string {
  const set = widths(picture).map((width) => `${file(picture.name, width)} ${width}w`).join(', ')
  return `<img src="${file(picture.name, picture.width)}" srcset="${set}" sizes="(max-width: 1120px) 100vw, 1080px" `
    + `width="${picture.width}" height="${picture.height}" alt="${inHtml(picture.alt)}" loading="lazy">`
}

const figure = (images: string, says: string): string => `<figure>${images}<figcaption>${inHtml(says)}</figcaption></figure>`

/* the pictures of the engine for a visitor without scripts: the two states of an option one above the other */
export function plainPictures(): string {
  return [
    '<div class="s-plain">',
    '<h2>Pictures of the engine</h2>',
    '<p>The engine of this project draws them today, from worlds that code makes up. Nothing of a game is in them. '
    + 'Who made the moon, the stars and the photographs in them: see notices/ in the project.</p>',
    figure(image(HERO), HERO.says),
    ...COMPARES.map((one) => figure(image(one.off) + image(one.on), `${one.title}: first ${one.off.label}, then ${one.on.label}. ${one.says}`)),
    ...ROWS.flatMap((row) => [
      `<h2>${inHtml(row.title)}</h2>`,
      ...row.shots.map((shot) => figure(image(shot), shot.says)),
    ]),
    '</div>',
  ].join('\n')
}

export function site(mode: string): Plugin[] {
  if (mode !== 'site' && mode !== 'site-example') return []
  const real = mode === 'site'
  if (real && !process.env.SITE_DATA) {
    throw new Error('name the folder with the data in SITE_DATA; `--mode site-example` takes made-up data')
  }
  const folder = real
    ? resolve(ROOT, process.env.SITE_DATA ?? '')
    : EXAMPLE
  let out = ''
  let build = false
  return [
    {
      name: 'raul-site',
      enforce: 'post',
      configResolved(config) {
        out = resolve(config.root, config.build.outDir)
        build = config.command === 'build'
      },
      transformIndexHtml() {
        const data = inPage(collect(folder, real ? REPOSITORY : EXAMPLE, !real))
        return [
          /* the server of `pnpm dev:site` puts scripts of its own into the page */
          ...(build
            ? [
                {
                  tag: 'meta',
                  attrs: { 'http-equiv': 'Content-Security-Policy', 'content': POLICY },
                  injectTo: 'head-prepend' as const,
                },
              ]
            : []),
          {
            tag: 'script',
            attrs: { type: 'application/json', id: DATA_ID },
            children: data,
            injectTo: 'body-prepend' as const,
          },
          {
            tag: 'noscript',
            children: plainPictures(),
            injectTo: 'body' as const,
          },
        ]
      },
      generateBundle(_, bundle) {
        const page = bundle['site.html']
        if (page?.type !== 'asset') throw new Error('the build has no page')
        this.emitFile({ type: 'asset', fileName: 'index.html', source: page.source })
        delete bundle['site.html']
      },
      /* the pages and pictures of tally keep their addresses next to the page, and the data can be read by others */
      writeBundle() {
        if (!existsSync(DEMO)) throw new Error('the site shows the demo: run `vite build --mode demo` first')
        cpSync(DEMO, join(out, 'demo/index.html'))
        for (const name of ['progress', 'roadmap.json', 'releases.json']) {
          if (existsSync(join(folder, name))) cpSync(join(folder, name), join(out, name), { recursive: true })
        }
      },
    },
  ]
}
