# rauls-toolbox

One repository, two products for Fallout: New Vegas and Fallout 3:

- **Raul**: a mod manager and launcher. It finds or downloads your own game files, installs and
  sorts mods, generates LOD, builds Tale of Two Wastelands, and starts the game.
- **A new engine**, `nvengine`: a clean-room engine, being built to play both games from your own
  data files, natively on Windows, macOS and Linux. It cannot play them yet.

[<img alt="Two people stand at a fire in a barrel on the village square while the sun goes down, drawn by the engine" src="docs/pictures/walk-evening-at-the-fire.jpg" width="49%">](docs/pictures/README.md)
[<img alt="The bright middle of the Milky Way behind a dark hill, drawn by the engine" src="docs/pictures/milky-way-over-the-rocks.jpg" width="49%">](docs/pictures/README.md)
[<img alt="A thin moon and a bright planet at dusk over the roofs, drawn by the engine" src="docs/pictures/crescent-and-jupiter.jpg" width="49%">](docs/pictures/README.md)
[<img alt="Raul's window with a list of made-up mods in groups" src="docs/pictures/raul-mods.png" width="49%">](docs/pictures/README.md)

**[All pictures of what is built so far](docs/pictures/README.md)**, from worlds and mods that we made up. The moon in
them is by NASA's Scientific Visualization Studio, the Milky Way by ESO/S. Brunier
([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), [changed](docs/pictures/README.md#who-made-what-is-in-the-sky)).

Old mods keep working where they are data, scripts or documented script extender functions.
The engine loads no Windows DLL: a mod that is only a DLL plugin or a graphics injector does
not run in it. Its function has to exist as an engine setting, a natively implemented extender
function or a code mod ([ADR 0042](docs/adr/0042-no-windows-plugin-loading-in-the-engine.md)).

> **Unofficial and unaffiliated.** This project is not affiliated with, endorsed by or sponsored
> by Bethesda Softworks, ZeniMax Media, Obsidian Entertainment or Microsoft. It contains no game
> content. You need to own the game that you play, on Steam or GOG, and both games for Tale of Two
> Wastelands. See [LEGAL.md](LEGAL.md).

## Status

There is no release yet. **Raul**, the mod manager, works from the command line when you build it from
source; its window is being built. **The engine** cannot play the games yet: its parts are being built.

[Look around in the window](https://jorisjonkers-dev.github.io/rauls-toolbox/demo/) in your browser:
a preview with made-up mods that changes nothing on your computer.
[The site](https://jorisjonkers-dev.github.io/rauls-toolbox/) has the guide, and the state of every
feature of Raul, of the engine and of the foundations, the libraries that the two share.

[<picture><source media="(prefers-color-scheme: dark)" srcset="https://jorisjonkers-dev.github.io/rauls-toolbox/progress/raul-dark.svg"><img alt="Progress of Raul, the mod manager: how many of its features are proven, tested, built and still to build" src="https://jorisjonkers-dev.github.io/rauls-toolbox/progress/raul-light.svg" width="49%"></picture>](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/raul/)
[<picture><source media="(prefers-color-scheme: dark)" srcset="https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine-dark.svg"><img alt="Progress of the engine: how many of its features are proven, tested, built and still to build" src="https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine-light.svg" width="49%"></picture>](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/)
[<picture><source media="(prefers-color-scheme: dark)" srcset="https://jorisjonkers-dev.github.io/rauls-toolbox/progress/foundations-dark.svg"><img alt="Progress of the foundations, what reads the files of the games: how many of their features are proven, tested, built and still to build" src="https://jorisjonkers-dev.github.io/rauls-toolbox/progress/foundations-light.svg" width="49%"></picture>](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/foundations/)

## Where to start

| You want to | Read |
| --- | --- |
| See pictures of it | [docs/pictures/](docs/pictures/README.md) |
| See what Raul can do and how | [docs/features/INDEX.md](docs/features/INDEX.md) |
| Help out | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Know what may and may not go into this repository | [LEGAL.md](LEGAL.md) |
| Find where the old repositories' code will live | [docs/where-things-go.md](docs/where-things-go.md) |
| Understand the design and the order of work | [docs/PLAN.md](docs/PLAN.md) |
| See why something was decided | [docs/adr/](docs/adr/) |
| Look up a word | [GLOSSARY.md](GLOSSARY.md) |
| Work here as a coding agent | [AGENTS.md](AGENTS.md) |

## Licence

GPL-3.0-only. See [LICENSE](LICENSE) and [LEGAL.md](LEGAL.md).
