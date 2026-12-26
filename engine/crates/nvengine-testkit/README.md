# nvengine-testkit

What the tests of the engine share: a made-up world to walk in, a player made by code, a made-up person with a skin, and a backend that hashes what is drawn. Code makes every byte of it. Nothing here is a place, a name or a file of any game.

Role: `testkit`. **Only tests and examples use it**, under `[dev-dependencies]`. `cargo xtask deps` refuses it under `[dependencies]` of any crate but a testkit or a support crate, so nothing that ships links it.

| Item | Is |
| --- | --- |
| `MadeUpWorld` | Some places as one plugin and one archive. `plugins` gives the first and `archive` the second, and `start` a game before its first tick. `begin` does that with the permissions of the test and with the script functions of the village of [nvsim-testkit](../../../crates/nvsim-testkit), whose numbers are made up. `size` makes it larger, `and` adds a plugin of the test, and `with_files` puts more files into the archive. |
| `places` | The places, one file for each, and `ALL` of them in one list |
| `things` | The objects that several places have. Two of them are for tests: `LOST` has a model that is in no archive, and `UNSEEN` has none. |
| `ScriptedPlayer` | A list of what somebody does. It gives one `Wish` of [nvsim-actors](../../../crates/nvsim-actors) for each tick. |
| `person` | A made-up person: the file of 18 bones, bodies in clothes of any colour, the plain figure, a `Stance` that says how they stand, walk and run, and the same three as the files of `animations`. `person` puts all of it together as a `FigureState`. |
| `DigestBackend`, `Digests`, `made_up_sky` | A backend of [nvengine-render](../nvengine-render#a-test-of-what-is-drawn) that hashes a frame in the place of drawing it, and a sky to hash |

`DigestBackend` counts every part of a figure: where it stands, each part of the plain figure with its corners, and the files and the bones of the skin.

The unit tests in `src/` of [nvengine-render](../nvengine-render), [nvengine-world](../nvengine-world) and the crates below them cannot use it: this crate is built on them, so their types are other ones there. Their tests in `tests/` can.

## The places

| Place | Is | Its ids in the plugin |
| --- | --- | --- |
| `Yard` | A plate of grass in a worldspace without a land, with a red box, a blue post, a yellow board and a fence. Nothing else is there. | 0x10 to 0x2f, 0x200 and 0x201 |
| `Hills` | A worldspace with hills around a dry valley, with four textures that fade into each other, and stones | 10 to 12, 0x100 to 0x11f, 0x1110 to 0x1113, `0x1_0000` to `0x2_ffff` |
| `Street` | Houses, poles, two water towers and crates in the valley of the `Hills`, which it needs | 0x380 to 0x4ff |
| `Room` | An inner cell with a table and a window | 8, 0x300 to 0x30f |

| `Village` | A village in which somebody can play: the houses of the `Street` around a bell, a house that is open, five people who talk, a quest and things to take. It needs the `Hills`, and it is not in `ALL`. | 0x500 to 0x7ff |

The objects of `things` have the ids 1 to 7.

What is seen of the village and what is played there are in one plugin. Each model has its solid shapes in the same file, as those of a game do. `Village::names` and `Village::bodies` say what a game does not read from the records yet, and `Village::hour` makes a plugin with which a new game begins at another hour.

A `Place` says:

- **`space`**: what its positions count in. A camera, a player and a thing made in play all have to name it.
- **`stands`**: where somebody can stand, which way they look, and which blocks of one colour they have before their eyes. A test in `tests/places.rs` goes to every stand of every place and looks whether they are in the scene and in front of the camera. That they are in the picture too is what the drawing test of [nvengine-render-wgpu](../nvengine-render-wgpu) shows, for the places that it draws.
- **`records`** and **`files`**: what it adds to the plugin and to the archive.

All distances are in metres, with the axes of [nvengine-world](../nvengine-world): X to the east, Y up, Z to the south.

**The world is the same on every system**, byte by byte, and one test holds the hash of it. So machines that start from it can compare what they make of it. That is why the hills have a sine of their own: the last bit of the one in the standard library depends on the system.

### One more place

1. Write `src/places/<name>.rs` with a type that implements `Place`. Take ids that no other place has, and say in its first lines which. A worldspace takes the id after its own as well.
2. Add its `mod`, its `use` and its line in `ALL`, all in `src/places.rs`.
3. Write down the new hashes in `src/world.rs`, and add the place to the table above.

`Records` has a list for each thing that a place can add: records of any kind that lie in their own top group, worldspaces, inner cells, and what stands in the worldspace of another place. A place with something new, such as a door between two spaces, puts its records there too and needs no change of `MadeUpWorld`.

A world with one id twice, or with something that stands in a worldspace that no place has, cannot be made: the message names the id.

## The made-up person

```rust
let world = MadeUpWorld::of(&[&Hills]).with_files([skeleton(), body("red", &clothes)]);
let stance = Stance::walks(0.3).with(ARMS[1] + 1, Quat::from_rotation_x(1.2));
let state = person(feet, 0.0, &["meshes/made/red.nif"], &stance);
```

The person is 1.8 metres high and looks along -Z. `stands`, `walks` and `runs` take a part of the way, from 0 to 1. The lower foot is on the ground, and twice in a run both are in the air. `with` turns one bone, so a test can bend an arm by a known angle, and `places` says where every bone is then. The lower arms have a colour of their own, by which a test finds them in a picture. `body_with` changes a file before it is written, for a test with something wrong in it.

No name of a bone, no number and no movement here was taken from a game or measured on one.

## The scripted player

```rust
let stand = &Hills.stands()[0];
let player = ScriptedPlayer::at(stand)
    .walks_to(stand.feet + Vec3::new(10.0, 0.0, -4.0), 200)
    .jumps()
    .looks_at(Vec3::ZERO, 30)
    .waits(60);
for tick in 0..player.ticks() {
    let wish = player.wish(tick, feet);
    // Send it as the command `steer`, make a tick, and read where the feet are.
}
```

A wish follows from the list, the tick and where the feet are, and from nothing else, with the same bits on every system. So a list goes the same way in a replay and on another machine when the body does, and a test can save in the middle, load, and go on with the next tick. How the body moves is not in this crate, and no test here shows that it is the same everywhere.

- **Everything has its number of ticks**, also a walk. Who arrives early stands still until the time is over. Who is late goes on with the list. The player does not know how fast a body is, so a test that wants to know whether somebody arrived compares the place with `ScriptedPlayer::NEAR`.
- **A walk goes straight to the place** at full speed, and slower over the last half metre. A body that makes more than half a metre in one tick can run past it. Whoever is pushed aside goes there from where they are. How high the place is does not matter, and nobody looks for a way around a wall.
- **Whoever walks looks along the way**, from the last place of the list to the next one. Whoever looks at a point goes on with it until they walk again.
- **A jump takes one tick**, and begins with what comes next in the list: before a walk it is a jump that way, and otherwise on the spot.
