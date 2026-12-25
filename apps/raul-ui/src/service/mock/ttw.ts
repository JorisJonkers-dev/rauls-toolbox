// SPDX-License-Identifier: GPL-3.0-only
/* The made-up runs about Tale of Two Wastelands: a look at a package and at the two games, and the install. */
import type { TtwVerifyOutcome } from '../jobs.gen'
import type { Changes, Scripts } from './script'
import type { World } from './world'
import { refused } from './script'
import { instanceOf, isRefusal, onInstance, profileOf } from './world'

const NAME = 'Tale of Two Wastelands'
const VERSION = '3.4'
const FALLOUT3 = '/games/Fallout 3'
const STEPS = [
  'Checking the games',
  'Making the files',
  'Building the archives',
  'Adding the Mod',
]

function isPackage(path: string): ReturnType<typeof refused> | null {
  return path.toLowerCase().endsWith('.mpi')
    ? null
    : refused(`\`${path}\` is no package: it does not end in .mpi`)
}
export function ttwReads(world: World): Scripts {
  return {
    * ttw_inspect(request) {
      yield { label: 'Reading the package', done: 0, total: 1 }
      const no = isPackage(request.package)
      if (no) return no
      return {
        value: {
          title: NAME,
          version: VERSION,
          author: 'Made up for this demo',
          files: 41_200,
          games: ['Fallout 3', 'Fallout: New Vegas'],
          locations: [],
          problems: [],
        },
        text: `title\t${NAME}\nversion\t${VERSION}`,
        exit: 0,
      }
    },
    * ttw_verify(request) {
      const at = instanceOf(world, request)
      if (isRefusal(at)) return at
      const value: TtwVerifyOutcome = {
        games: [
          { game: 'Fallout 3', folder: request.fallout3 ?? FALLOUT3, problems: [] },
          { game: 'Fallout: New Vegas', folder: '/games/New Vegas', problems: [] },
        ],
        unfinished: world.halfway
          ? {
              instance: at.name,
              files: 12_800,
              archives: 3,
              reason: ['it was stopped'],
            }
          : null,
      }
      return {
        value,
        text: 'the main files of both games are there',
        exit: value.unfinished
          ? 3
          : 0,
      }
    },
  }
}
export function ttwChanges(world: World): Changes {
  return {
    ttw_install: (request) => {
      const no = isPackage(request.package)
      if (no) return no
      if (request.resume && !world.halfway) return refused('there is no install to go on with')
      const change = onInstance(world, (at) => {
        const lists = profileOf(at, request)
        if (isRefusal(lists)) return lists
        const there = NAME in at.installed
        at.installed[NAME] = {
          files: [`${NAME}.esm`],
          plugin: `${NAME}.esm`,
          needs: [],
          categories: [],
        }
        if (!there) lists.mods.push({ name: NAME, on: true })
        if (!lists.plugins.some((one) => one.name === `${NAME}.esm`)) lists.plugins.splice(1, 0, { name: `${NAME}.esm`, on: true })
        return [
          ...(request.resume
            ? ['go on with the install that stopped']
            : []),
          `make the files of ${NAME} ${VERSION} from Fallout 3 in ${request.fallout3 ?? FALLOUT3} and Fallout: New Vegas in /games/New Vegas, which stay as they are`,
          `add them as the Mod \`${NAME}\`, enable it and its plugins in the Profile \`${lists.name}\`, and sort the Load order`,
        ]
      }, (at) => ({
        instance: at.name,
        profile: request.profile ?? at.selected,
        mod_name: NAME,
        title: NAME,
        version: VERSION,
        files: 41_200,
        plugins: [`${NAME}.esm`],
        warnings: [],
      }), { undo: false, steps: STEPS })(request)
      return isRefusal(change)
        ? change
        : {
            ...change,
            stopped: () => {
              world.halfway = true
            },
            make: () => {
              world.halfway = false
              return change.make()
            },
          }
    },
  }
}
