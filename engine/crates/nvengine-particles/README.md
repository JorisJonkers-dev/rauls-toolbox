<!-- SPDX-License-Identifier: GPL-3.0-only -->

# nvengine-particles

Where the particles of a model are after so many seconds: the fire, the smoke, the steam, the sparks and the dust that a file
of the games describes.

| Item | Use |
| --- | --- |
| `idle(bytes)` | The particles of a model file, with the births of the sequence that plays by itself |
| `Rule::of(&particles, number)` | One system of a file that [nvdata-nif](../../../crates/nvdata-nif/README.md) read, made ready |
| `Run::new(rule, seed)` | Its particles, for one thing of the world |
| `Run::turned(rows)`, `Run::turn(rows)` | The same in a model that is turned, so that a pull of the world pulls down |
| `Run::go(age, share)` | Goes to an age in seconds, with a share of the particles from 0 to 1 |
| `Run::particles(wind, &mut list)` | Each particle there is: place, size, colour, angle, picture and trail |
| `bounds(&particles)` | The box around them |
| `Rule::reach()` | The box in which the particles of a system are at every age and with every seed, for whoever wants to know whether it is seen |
| `Rule::carried(wind)` | How far the wind takes them out of that box at most |
| `places(&particles)` | Where each object of the file is in the space of the model |

Everything is in the space of the model, with the axes and the units of the file.

- **A function of the file, the seed and the age.** One who comes late sees the same particles as one who watched from the
  beginning, and so does every machine: the bits are equal, because only operations with one right answer are used.
- **A share.** Half of the particles are some of the whole, each at the same place, so a change of the share moves nothing.
- **A limit.** There are never more than the file allows. When its births ask for more, fewer are born, evenly.
- **No guess hides.** What a modifier has is `[documented]` in [specs/nif/particles.md](../../../specs/nif/particles.md). What
  it does to a particle is a `[hypothesis]`, and each one stands in one function of `src/forces.rs` or `src/look.rs`. Which
  sequence plays by itself is one in `src/idle.rs`.

Not done: meshes as particles are given like others, and whoever draws them has to know the mesh. What a moving thing hands on
to its particles, and fewer particles far away, are not read here.

It knows no Bevy, no clock and no card. Role: `domain`. Its test is `cargo nextest run -p nvengine-particles` in `engine/`.
