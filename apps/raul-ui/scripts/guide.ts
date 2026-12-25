// SPDX-License-Identifier: GPL-3.0-only
/* Makes the guide of the site from the Markdown of the repository: the feature pages and the glossary. */
import type { Block, GuideGroup, GuidePage, Inline } from '../src/site/data'
import type { Resolve } from './markdown.ts'
import { existsSync, globSync, readFileSync } from 'node:fs'
import { join, posix } from 'node:path'
import { GROUPS, REST } from '../src/site/guide.ts'
import { to } from '../src/site/route.ts'
import { plain } from '../src/site/words.ts'
import { markdown } from './markdown.ts'

export const REPOSITORY = 'https://github.com/JorisJonkers-dev/rauls-toolbox'
const PAGES = 'docs/features'
/* the pages that tell how to write pages, and the list that the site makes itself */
const NO_PAGE = new Set(['README', 'INDEX'])

/* the files of the guide by the name of their page */
function sources(repository: string): Map<string, string> {
  const files = globSync(`${PAGES}/*.md`, { cwd: repository }).map((file) => posix.basename(file.replaceAll('\\', '/'), '.md'))
  const found = new Map(files.filter((name) => !NO_PAGE.has(name)).sort().map((name) => [name, `${PAGES}/${name}.md`]))
  if (existsSync(join(repository, 'GLOSSARY.md'))) found.set('glossary', 'GLOSSARY.md')
  return found
}

/* A link of a page: to another page of the guide, to a file of the repository on GitHub, or to where it says. Any other scheme
   than these is no link. */
export function resolver(file: string, pages: Map<string, string>): Resolve {
  const names = new Map([...pages].map(([name, path]) => [path, name]))
  return (href) => {
    if (/^(?:https?:\/\/|mailto:)/i.test(href)) return href
    if (/^(?:[a-z][a-z+.-]*:|\/)/i.test(href)) return null
    const [path = '', section] = href.split('#')
    const target = path
      ? posix.join(posix.dirname(file), path)
      : file
    const name = names.get(target)
    if (name) {
      return to('guide', name, ...(section
        ? [section]
        : []))
    }
    if (target.startsWith('..')) return null
    return `${REPOSITORY}/blob/main/${encodeURI(target)}${section
      ? `#${section}`
      : ''}`
  }
}

/* the title, and the paragraph that starts with `Summary:`, stand above the text and not in it */
function page(name: string, source: string, resolve: Resolve): GuidePage {
  let title = name
  let summary: Inline[] = []
  const text = markdown(source, resolve).filter((one) => {
    if (one.is === 'heading' && one.level === 1 && title === name) {
      title = plain(one.in)
      return false
    }
    const [start, ...more] = one.is === 'paragraph'
      ? one.in
      : []
    const words = typeof start === 'string' && !summary.length
      ? /^Summary: (.?)(.*)$/.exec(start)
      : null
    if (!words) return true
    summary = [`${words[1]?.toUpperCase()}${words[2]}`, ...more].filter((part) => part !== '')
    return false
  })
  return { name, title, summary, text }
}

export function guide(repository: string): GuideGroup[] {
  const files = sources(repository)
  const pages = new Map([...files].map(([name, file]) =>
    [
      name,
      page(name, readFileSync(join(repository, file), 'utf8'), resolver(file, files)),
    ]))
  function take(name: string): GuidePage[] {
    const found = pages.get(name)
    pages.delete(name)
    return found
      ? [found]
      : []
  }
  const groups = GROUPS.map(([title, ...names]) => ({
    title,
    pages: names.flatMap(take),
  }))
  const rest = [
    ...pages.values(),
  ].sort((a, b) => a.title < b.title
    ? -1
    : 1)
  return [
    ...groups,
    { title: REST, pages: rest },
  ].filter((group) => group.pages.length)
}

/* the notes of a release stand on GitHub, so that is where their links start */
export function notes(source: string): Block[] {
  return markdown(source, resolver('', new Map()))
}
