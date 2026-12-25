// SPDX-License-Identifier: GPL-3.0-only
/* The rules of check-site.ts. They read the files as text: a rule would sooner refuse something harmless than miss a request. */
import { existsSync, globSync, readFileSync, statSync } from 'node:fs'
import { dirname, join } from 'node:path'

/* what makes a browser load an address by itself; `a href` is not in it, and neither is `xmlns` */
const LOADS = /<(?!a[\s>])[a-z][\w-]*\s[^>]*?\b(src|srcset|href|data|poster|action|background)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/gi
const LINKS = /<a\s[^>]*?\bhref\s*=\s*"([^"]*)"/gi
/* a script that asks for something: none of these stands in ours or in Vue */
const ASKS = /\b(?:fetch|importScripts)\s*\(|\b(?:XMLHttpRequest|WebSocket|WebTransport|EventSource|RTCPeerConnection|sendBeacon|serviceWorker)\b|\bimport\s*\(\s*["'`](?:https?:)?\/\//
const ELSEWHERE = /^(?:[a-z][a-z+.-]*:)?\/\//i

/* the addresses in an attribute: `srcset` holds a list, each with its size */
function addresses(name: string, value: string): string[] {
  return name.toLowerCase() === 'srcset'
    ? value.split(',').map((one) => one.trim().split(/\s+/)[0] ?? '').filter(Boolean)
    : [
        value.trim(),
      ]
}

/* data that stands in a page is no script, and its text comes from strangers */
function withoutData(html: string): string {
  return html.replace(/<script type="application\/json"[^>]*>[^<]*<\/script>/g, '')
}

function ofStyle(css: string): string[] {
  const found: string[] = []
  if (/@import\b/.test(css)) found.push('a style brings in another one with @import')
  for (const [, address = ''] of css.matchAll(/\burl\(\s*["']?([^"')]*)/g)) {
    if (ELSEWHERE.test(address)) found.push(`a style loads ${address}`)
  }
  return found
}

function ofScript(js: string): string[] {
  const asks = ASKS.exec(js)
  return asks
    ? [`a script asks for something: ${js.slice(asks.index, asks.index + 60).replace(/\s+/g, ' ')}`]
    : []
}

function ofPage(html: string): { found: string[]; files: string[] } {
  const page = withoutData(html)
  const found: string[] = []
  const files: string[] = []
  /* scripts and styles have rules of their own, and what looks like a tag in them is none */
  const tags = page
    .replace(/(<script\b[^>]*>)([\s\S]*?)<\/script>/gi, (_, open: string, js: string) => {
      found.push(...ofScript(js))
      return open
    })
    .replace(/(<style\b[^>]*>)([\s\S]*?)<\/style>/gi, (_, open: string, css: string) => {
      found.push(...ofStyle(css))
      return open
    })
  if (/<base\b/i.test(tags)) found.push('the page has a <base>')
  if (/http-equiv\s*=\s*["']?refresh/i.test(tags)) found.push('the page goes elsewhere by itself')
  for (const [, name = '', double, single, bare] of tags.matchAll(LOADS)) {
    for (const address of addresses(name, double ?? single ?? bare ?? '')) {
      if (ELSEWHERE.test(address)) found.push(`the page loads ${address}`)
      else if (!address.startsWith('data:') && !address.startsWith('#')) files.push(address)
    }
  }
  for (const [, address = ''] of tags.matchAll(LINKS)) {
    if (/^javascript:/i.test(address)) found.push('a link runs a script')
    if (!/^(?:[a-z][a-z+.-]*:|#|\/\/)/i.test(address)) files.push(address)
  }
  return { found, files }
}

/* whether an address that a page names is there, as a file or as a folder with a page in it */
function isThere(folder: string, page: string, address: string): boolean {
  const path = join(folder, dirname(page), decodeURIComponent(address.replace(/[?#].*$/, '')))
  return existsSync(path) && (statSync(path).isFile() || existsSync(join(path, 'index.html')))
}

export function problems(folder: string): string[] {
  const names = globSync('**/*', { cwd: folder }).filter((name) => statSync(join(folder, name)).isFile()).sort()
  if (!names.includes('index.html')) return ['there is no index.html']
  const found = names.flatMap((name) => {
    const text = (): string => readFileSync(join(folder, name), 'utf8')
    const its = /\.(?:html|svg)$/.test(name)
      ? ofPage(text())
      : /\.m?js$/.test(name)
        ? {
            found: ofScript(text()),
            files: [],
          }
        : name.endsWith('.css')
          ? {
              found: ofStyle(text()),
              files: [],
            }
          : { found: [], files: [] }
    const gone = its.files.filter((file) => !isThere(folder, name, file)).map((file) => `it names ${file}, which is not there`)
    return [
      ...its.found,
      ...gone,
    ].map((problem) => `${name}: ${problem}`)
  })
  if (!/<meta http-equiv="Content-Security-Policy" content="default-src 'none'; /.test(readFileSync(join(folder, 'index.html'), 'utf8').replaceAll('&#39;', '\''))) {
    found.push('index.html: it does not tell the browser to ask no other host')
  }
  return found
}
