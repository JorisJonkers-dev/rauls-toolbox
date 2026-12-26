// SPDX-License-Identifier: GPL-3.0-only
/* A browser for the flows: a Firefox that is on the machine already, without a window. It is driven through WebDriver BiDi, the
   standard that Firefox speaks itself, over the WebSocket of Node. So no package and no download is needed: GitHub's Linux
   runners have a Firefox, and so has most of the rest. FIREFOX names another one. */
import type { ChildProcess } from 'node:child_process'
import { Buffer } from 'node:buffer'
import { spawn } from 'node:child_process'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import process from 'node:process'

/* how long anything may take: a slow machine is no fault, a flow that never ends is */
const PATIENCE = 30_000

/* what Firefox sends: the answer to a command, or something that happened */
interface Answer<T> { id?: number; type: string; result: T; error?: string; message?: string }
interface Event { type: string; id?: number; method?: string; params?: { request?: { url: string }; level?: string; text?: string } }

/* what a function in the page came to */
interface Ran { type: string; result?: { value: string }; exceptionDetails?: { text: string } }

export interface Look { width?: number; height?: number; scheme?: 'light' | 'dark' }

/* what the page is asked: a function that runs in it, and what it gets */
type InPage<A extends unknown[], T> = (...args: A) => T

export class Browser {
  /* what a page complained about */
  readonly errors: string[] = []
  /* every address that a page asked for */
  readonly asked: string[] = []
  readonly #child: ChildProcess
  readonly #profile: string
  readonly #waiting = new Map<number, (text: string) => void>()
  #socket: WebSocket | undefined
  #context = ''
  #last = 0

  private constructor(child: ChildProcess, profile: string) {
    this.#child = child
    this.#profile = profile
  }

  static async open({ width = 1280, height = 800, scheme = 'dark' }: Look = {}): Promise<Browser> {
    const profile = mkdtempSync(join(tmpdir(), 'raul-flows-'))
    const settings = {
      'layout.css.prefers-color-scheme.content-override': scheme === 'dark'
        ? 0
        : 1,
      'ui.prefersReducedMotion': 1,
      /* the browser itself has nothing to ask the net either */
      'app.normandy.enabled': false,
      'browser.safebrowsing.malware.enabled': false,
      'browser.safebrowsing.phishing.enabled': false,
      'datareporting.policy.dataSubmissionEnabled': false,
      'network.captive-portal-service.enabled': false,
      'network.connectivity-service.enabled': false,
      'toolkit.telemetry.enabled': false,
    }
    writeFileSync(join(profile, 'user.js'), Object.entries(settings).map(([name, value]) => `user_pref("${name}", ${value});\n`).join(''))
    const child = spawn(process.env.FIREFOX || 'firefox', [
      '--headless',
      '--no-remote',
      '--profile',
      profile,
      '--remote-debugging-port',
      '0',
      'about:blank',
    ], {
      stdio: ['ignore', 'ignore', 'pipe'],
    })
    const browser = new Browser(child, profile)
    try {
      await browser.#connect(await browser.#address())
      await browser.#say('session.new', { capabilities: {} })
      await browser.#say('session.subscribe', {
        events: ['network.beforeRequestSent', 'log.entryAdded'],
      })
      /* a new tab has the focus, which the one of the start has not: without it Enter on a button does not press it */
      const { context } = await browser.#say<{ context: string }>('browsingContext.create', { type: 'tab' })
      browser.#context = context
      await browser.size(width, height)
      return browser
    } catch (error) {
      await browser.close()
      throw error
    }
  }

  /* gives the window another size, in points of the screen */
  async size(width: number, height: number): Promise<void> {
    await this.#say('browsingContext.setViewport', {
      context: this.#context,
      viewport: { width, height },
    })
  }

  /* Firefox says on its error stream where it listens */
  #address(): Promise<string> {
    return new Promise((done, fail) => {
      let said = ''
      const timer = setTimeout(() => fail(new Error(`Firefox does not listen after ${PATIENCE} ms: ${said}`)), PATIENCE)
      const stop = (end: () => void): void => {
        clearTimeout(timer)
        end()
      }
      this.#child.once('error', () => stop(() => fail(new Error('there is no Firefox: install one, or name it in FIREFOX'))))
      this.#child.once('exit', (code) => stop(() => fail(new Error(`Firefox ended with ${code}: ${said}`))))
      this.#child.stderr?.on('data', (text: Buffer) => {
        said += text
        const found = /WebDriver BiDi listening on (ws:\/\/\S+)/.exec(said)
        if (found) stop(() => done(`${found[1]}/session`))
      })
    })
  }

  async #connect(address: string): Promise<void> {
    const socket = new WebSocket(address)
    this.#socket = socket
    await new Promise((done, fail) => {
      socket.addEventListener('open', done, { once: true })
      socket.addEventListener('error', () => fail(new Error(`no connection to ${address}`)), { once: true })
    })
    socket.addEventListener('message', (event) => this.#hear(String(event.data)))
  }

  #hear(text: string): void {
    const { type, id, method, params }: Event = JSON.parse(text)
    if (type !== 'event') {
      if (id !== undefined) this.#waiting.get(id)?.(text)
    } else if (method === 'network.beforeRequestSent') {
      this.asked.push(params?.request?.url ?? '')
    } else if (method === 'log.entryAdded' && params?.level === 'error') {
      this.errors.push(params.text ?? '')
    }
  }

  #say<T>(method: string, params: object): Promise<T> {
    const id = ++this.#last
    return new Promise((done, fail) => {
      const timer = setTimeout(() => fail(new Error(`${method}: no answer after ${PATIENCE} ms`)), PATIENCE)
      this.#waiting.set(id, (text) => {
        clearTimeout(timer)
        this.#waiting.delete(id)
        const answer: Answer<T> = JSON.parse(text)
        if (answer.type === 'success') done(answer.result)
        else fail(new Error(`${method}: ${answer.error}: ${answer.message}`))
      })
      this.#socket?.send(JSON.stringify({ id, method, params }))
    })
  }

  /* runs a function in every page that is opened from now on, before a script of the page itself */
  async before<A extends unknown[]>(does: InPage<A, void>, ...args: A): Promise<void> {
    await this.#say('script.addPreloadScript', {
      functionDeclaration: `() => { (${does})(...${JSON.stringify(args)}) }`,
    })
  }

  async go(url: string): Promise<void> {
    await this.#say('browsingContext.navigate', { context: this.#context, url, wait: 'complete' })
  }

  /* runs a function in the page and gives what it returns. It sees nothing of the flow but its arguments. */
  async run<A extends unknown[], T>(ask: InPage<A, T>, ...args: A): Promise<Awaited<T>> {
    const answer = await this.#say<Ran>('script.evaluate', {
      expression: `Promise.resolve((${ask})(...${JSON.stringify(args)})).then((it) => JSON.stringify(it) ?? 'null')`,
      target: { context: this.#context },
      awaitPromise: true,
    })
    if (answer.type !== 'success') throw new Error(`the page: ${answer.exceptionDetails?.text}`)
    return JSON.parse(answer.result?.value ?? 'null')
  }

  /* waits until what the function gives in the page is true, gives that, and fails with `what` when it never is */
  async until<A extends unknown[], T>(what: string, ask: InPage<A, T>, ...args: A): Promise<NonNullable<Awaited<T>>> {
    const end = Date.now() + PATIENCE
    for (;;) {
      const found = await this.run(ask, ...args)
      if (found) return found
      if (Date.now() > end) throw new Error(`not after ${PATIENCE} ms: ${what}\nThe page shows:\n${await this.text()}`)
      await new Promise((done) => setTimeout(done, 50))
    }
  }

  /* the addresses since the last question that do not lie below `home`; what stands in the page itself is no request */
  askedElsewhere(home: string): string[] {
    return this.asked.splice(0).filter((url) => !url.startsWith(home) && !/^(?:data|blob|about):/.test(url))
  }

  /* what a reader sees of the page, or of a part of it */
  text(selector = 'body'): Promise<string> {
    return this.run((at) => document.querySelector<HTMLElement>(at)?.innerText ?? '', selector)
  }

  /* waits until the page, or a part of it, shows this text */
  async shows(text: string, selector = 'body'): Promise<void> {
    await this.until(`${selector} shows "${text}"`, (at, wanted) =>
      [
        ...document.querySelectorAll<HTMLElement>(at),
      ].some((one) => one.innerText.replace(/\s+/g, ' ').includes(wanted)), selector, text)
  }

  /* clicks as a person does: the mouse goes to the middle of what the selector finds, with this text on it when one is
     given, and presses there. So what lies under something else cannot be clicked. It waits until that stands still: a page
     that has just opened moves for a moment, and a press beside a button does nothing. */
  async click(selector: string, text = ''): Promise<void> {
    const find = async (at: string, wanted: string): Promise<{ x: number; y: number } | null> => {
      const words = (one: HTMLElement): string => (one.innerText || one.getAttribute('aria-label') || one.title).replace(/\s+/g, ' ').trim()
      const all = [
        ...document.querySelectorAll<HTMLElement>(at),
      ].filter((one) => one.checkVisibility())
      const one = all.find((it) => words(it) === wanted) ?? all.find((it) => words(it).includes(wanted))
      one?.scrollIntoView({ block: 'center', behavior: 'instant' })
      const middle = (): { x: number; y: number } | null => {
        const box = one?.isConnected && one.getBoundingClientRect()
        return box
          ? {
              x: Math.round(box.x + box.width / 2),
              y: Math.round(box.y + box.height / 2),
            }
          : null
      }
      const before = middle()
      await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))
      const now = middle()
      return now?.x === before?.x && now?.y === before?.y
        ? now
        : null
    }
    const place = await this.until(`there is ${selector} "${text}", and it stands still`, find, selector, text)
    await this.#say('input.performActions', {
      context: this.#context,
      actions: [
        {
          type: 'pointer',
          id: 'mouse',
          actions: [
            { type: 'pointerMove', ...place },
            { type: 'pointerDown', button: 0 },
            { type: 'pointerUp', button: 0 },
          ],
        },
      ],
    })
  }

  /* presses the keys one after the other in whatever has the focus */
  async type(keys: string): Promise<void> {
    await this.#say('input.performActions', {
      context: this.#context,
      actions: [
        {
          type: 'key',
          id: 'keyboard',
          actions: [...keys].flatMap((value) => [
            { type: 'keyDown', value },
            { type: 'keyUp', value },
          ]),
        },
      ],
    })
  }

  /* keeps a picture of the whole page as `<name>.png` in the folder FLOWS_PICTURES, when it names one: to look at, and for the
     documents. The pages show made-up data only. */
  async keep(name: string): Promise<void> {
    const folder = process.env.FLOWS_PICTURES
    if (folder) writeFileSync(join(folder, `${name}.png`), await this.picture(true))
  }

  /* a picture of the window, or of the whole page */
  async picture(whole = false): Promise<Buffer> {
    /* before the next frame a picture can still have a part of the page as it was */
    await this.run(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true)))))
    const { data } = await this.#say<{ data: string }>('browsingContext.captureScreenshot', {
      context: this.#context,
      origin: whole ? 'document' : 'viewport',
    })
    return Buffer.from(data, 'base64')
  }

  async close(): Promise<void> {
    if (this.#child.exitCode === null && this.#child.pid !== undefined) {
      const gone = new Promise((done) => this.#child.once('exit', done))
      this.#child.kill()
      await gone
    }
    this.#socket?.close()
    rmSync(this.#profile, { recursive: true, force: true, maxRetries: 5 })
  }
}

/* the keys that have no letter */
export const TAB = '\uE004'
export const ENTER = '\uE006'
