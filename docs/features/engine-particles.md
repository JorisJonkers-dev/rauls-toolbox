# Fire, smoke and dust in the engine

Summary: camp fires burn, chimneys smoke and dust hangs in the light, as the files of the game or of a mod say.

A model can hold particles: flames, smoke, steam, sparks and dust. The engine reads them out of the file, moves them and draws them.
Smoke has the light of the place, everything lies in the same fog, and the wind takes it along.

[![A camp fire with sparks and smoke in the evening, with the houses of a village behind it](../pictures/camp-fire.jpg)](../pictures/camp-fire.jpg)

## State

Partly built. Every program that plays a game with the engine draws the particles of models and of addon nodes: they are in
`nvengine_app::play`. An original game cannot be played with it yet. The made-up village of the [first walk](engine-first-walk.md) has
no fire, so an example shows them.

## How to use it

In a checkout, with a graphics card, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-wgpu-particles --example camp_fire -- <folder>
```

It writes two pictures into the folder: the camp fire in the evening, and dust in the light of a window. No game is needed. Words after
the folder change what is drawn:

```sh
mise exec -- cargo run -p nvengine-wgpu-particles --example camp_fire -- pictures view=fire wind=0.6 seconds=30 graphics.particle-density=low to=windy
```

A word that it does not know shows the list of all.

In a program of the engine there are two [settings](engine-settings.md) on the page for graphics. "Particle density"
(`graphics.particle-density`) goes with the graphics preset, in both graphics styles, and a new value counts at once:

| Value | Of what the files ask for | At most in the picture |
| --- | --- | --- |
| `low` | 40 percent | 2,500 particles |
| `medium` | 70 percent | 5,000 |
| `high` | all | 10,000 |
| `ultra` | all | 20,000 |

"Soft particles" (`graphics.soft-particles`) lets smoke, mist and dust get thinner where they touch a wall or the ground. The game
has nothing like it: there they end in a hard line. So it is off in the original style and on in the enhanced one, with every preset,
and you can switch it by hand in both. It counts at once, also for the mist of the games that is a model and no particles. Fire,
signs and glass stay as they are.

### What it costs

Measured on a Radeon RX 7900 XTX with the camp fire of the example, 1600x900, while other programs kept the processor busy:

| Particle density | Particles | Graphics card | Main thread |
| --- | --- | --- | --- |
| `low` | 320 | 0.02 ms | 0.05 ms |
| `medium` | 560 | 0.02 ms | 0.07 ms |
| `high` | 790 | 0.03 ms | 0.10 ms |
| `ultra` | 790 | 0.03 ms | 0.10 ms |
| 78 camp fires at once | 10,100 | 0.57 ms | 0.73 ms |

`bench=6` after the folder measures it on your card.

## What happens

- **What the files say is what you see**: how many particles there are, how long they live, their colours, sizes and pictures, and what
  pulls and turns them. Most fires and chimneys of the games get theirs from an animation of the model, and it plays by itself. A mod with other effects needs no change.
- **The same fire on every machine.** Where each spark is hangs on the place in the world and on the time alone, so players of one game
  see the same.
- **Pausing the game holds the smoke**, and a fire that was out of sight goes on as if you had never looked away.
- **When there would be too many**, each fire has fewer, and none goes out.
- **Nothing in the game changes** with this setting.

## Limits and known faults

- How the game moves particles is not written anywhere, so some of it is a guess and can look different from the original. The guesses
  are listed in [particles.md](../../specs/nif/particles.md).
- Without "Soft particles" smoke has a hard edge where it touches a wall or the ground, as in the game. With it water still cuts it,
  because water leaves no depth behind.
- Particles that are small models of their own, such as leaves and chips, are not drawn yet.
- Explosions and what a shot throws up are not there yet, and neither is what a door or a machine throws up when it moves. Rain and snow
  are no particles of the game: [the sky](engine-sky.md#rain-snow-and-lightning) lets them fall.
