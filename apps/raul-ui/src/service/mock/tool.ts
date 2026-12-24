// SPDX-License-Identifier: GPL-3.0-only
/* A job of a tool that a player added with a tool file (docs/design/raul-and-tools.md). There is no such tool: it stands for
   every job that the front end was not built with, so it has a description and no generated type. */
import type { End, Step } from './script'
import { failed, refused, stepsOf } from './script'

const param = {
  repeated: false,
  required: false,
  default: null,
  faces: ['cli', 'window'],
}
export const TOOL = {
  name: 'my_helper_clean',
  path: ['my-helper', 'clean'],
  summary: 'My helper: clean a plugin.',
  help: 'A made-up tool of this demo. It takes an .esp or .esm file, and fails on broken.esp.',
  changes: true,
  faces: ['cli', 'window'],
  params: [
    {
      ...param,
      name: 'plugin',
      long: 'plugin',
      kind: 'text',
      required: true,
      help: 'The plugin to clean.',
    },
    {
      ...param,
      name: 'passes',
      long: 'passes',
      kind: 'integer',
      default: 1,
      help: 'How often to go over it.',
    },
    {
      ...param,
      name: 'keep',
      long: 'keep',
      kind: 'text',
      repeated: true,
      default: [],
      help: 'A record to leave alone. Give as many as you need.',
    },
  ],
}

export function* clean(request: Record<string, unknown>): Generator<Step, End<unknown>, void> {
  const plugin = String(request.plugin)
  if (!/\.es[mp]$/i.test(plugin)) return refused(`\`${plugin}\` is not a plugin: the name must end in .esp or .esm`)
  yield* stepsOf(['Reading the plugin', 'Looking for records to clean'])
  if (plugin.toLowerCase() === 'broken.esp') return failed('the tool stopped with exit code 1')
  yield* stepsOf(['Cleaning', 'Writing the new file'])
  return {
    value: { cleaned: 12 },
    text: `${plugin}: 12 records cleaned`,
    exit: 0,
  }
}
