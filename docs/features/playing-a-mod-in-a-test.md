# Playing a mod in a test

Summary: play your own code mod in a small made-up world, tick by tick, without the game and without a window, and say what has to come out.

A test starts a room with your mod in it, places a thing, uses it, lets ticks pass and asks what came out. Everything in the room is made up. The mod runs in the same host as in the engine, with the permissions of its manifest, so what works here works for the same reasons there.

## State

Partly built. Tests in Rust work today. These parts are missing:

- **The command `raul mod test`.** Until it is there, a test runs with `cargo test`, or from a program that calls `run_tests`.
- **Tests in Luau, Python and Ruby.** What they need from the engine is there: a test can be a program of its own, and [the functions for it](#a-test-that-is-a-program) are the same for every language. The languages themselves come first.
- **Quests, weather and time.** The room has things, lights, characters with what they hold, messages, scripts and the data of the mod.
- **The events of the game.** The room tells a mod about `activated`, `enabled`, `moved` and `placed`. The engine offers no event yet, and the names can still change.

## How to use it

The test stands beside the mod. In `Cargo.toml` it needs one line, with the path of a clone of this repository:

```toml
[dev-dependencies]
nvengine-playground = { path = "../rauls-toolbox/engine/crates/nvengine-playground" }
```

This mod makes the light of a lamp wider by half each time somebody uses the lamp, three times at most. It is written as [Writing a code mod](code-mods.md) says:

```rust
impl Mod for Lamp {
    fn on_events(engine: &mut dyn Engine, news: News) {
        let activated = engine.event_number("activated");
        for event in news.events {
            if Some(event.kind) == activated
                && let Some(lamp) = event.about
                && let Err(why) = grow(engine, lamp)
            {
                let _ = engine.log(&format!("{lamp} does not grow: {why}"));
            }
        }
    }
}

fn grow(engine: &mut dyn Engine, lamp: FormId) -> Result<(), String> {
    let steps = mod_data_int(engine, "steps", Some(lamp))?;
    if steps < 3 {
        let radius = get_radius(engine, Some(lamp))?;
        set_mod_data_int(engine, "steps", steps + 1, Some(lamp))?;
        set_radius(engine, radius * 1.5, Some(lamp))?;
    }
    Ok(())
}
```

Its test uses a lamp five times. `MANIFEST` is the text of `mod.toml`, for example with `include_str!`:

```rust
#[test]
fn the_lamp_grows_three_times() {
    let mut w = Playground::with_mod::<Lamp>(MANIFEST);
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    for _ in 0..5 {
        w.activate(lamp);
        w.tick();
    }
    w.call("GetRadius", &[lamp.into()]).equals(337.5);
    w.value("steps", Some(lamp)).equals(3);
}
```

Somebody who expects a fourth step, and writes 506.25 there, reads this, with the line of the test before it:

```text
tick 5: `GetRadius` with (lamp 1)
came out: 337.5
expected: 506.25
the mod said nothing until then
```

### What a test can say

| In Rust | What it does |
| --- | --- |
| `Playground::with_mod::<Lamp>(manifest)` | A new room with this mod, compiled into the test |
| `Playground::with_program(manifest, bytes)` | The same with the program that a player gets, in the sandbox |
| `Playground::without_mod()` | A room without a mod |
| `w.place("lamp", &[("radius", 100.0)])` | Places a thing and gives it. The words are `lamp`, `switch`, `chest`, `person`, `stone` and `coin`, and every thing can have `x`, `y` and `z` |
| `w.activate(lamp)` | The player uses the thing |
| `w.tick()` | One tick passes |
| `w.call("AddItem", &[…])` | Calls a function, of the game or of the mod (`lamp:Reset`). For one that is called on something, that is the first argument |
| `w.value("steps", Some(lamp))` | What the mod keeps under this name |
| `w.log()`, `w.messages()` | What the mod wrote into the log, and what the player was shown |
| `w.cost()` | What the mod did cost in the last tick |
| `w.form("coin")`, `w.player()` | A form for a function that takes one, and who plays |

`try_tick` and `try_call` give the reason in place of ending the test, for a test about something that has to fail. `Scene` makes a room with one plugin more, or with other limits.

### Does the mod do the same every time?

Everybody in a shared game has to get the same from a mod. `compare` plays the same twice and names the first tick in which something differs:

```rust
    let world = || Playground::with_mod::<Lamp>(MANIFEST);
    let comparison = compare(world(), world(), five_times);
    comparison.must_be_same();
```

`five_times` is a function that takes a `&mut Playground` and plays. A mod that remembers a number in a `static` fails like this:

```text
tick 2 is the first in which the two runs differ:
  the radius of lamp 1: 0.0 in the first run, 5.0 in the second
```

### Does the mod do what the old script did?

`compare_twins` plays a plugin with its scripts in the first room, and the mod that does their work in the second. It looks at what a player can see. A mod always writes for the next tick, so what comes exactly one tick later is listed as late and is no difference:

```rust
    let scripts = scene().play_without_mod();
    let a_mod = scene().without_scripts();
```

The first is the room with the scripts and the second the one for the mod, with the same plugin.

### A test that is a program

A test in another language than the mod, or in one that is not compiled with it, is a program with a manifest of its own. It asks for the permission `test.run`, and each `[[function]]` in its manifest is one test, without arguments and without a value. A test keeps no data, so the manifest has no `[data]`. `run_tests` runs it: each test gets a new room, and the result has its name, why it failed, what it wrote into the log and what it did cost.

| Function | What it does |
| --- | --- |
| `TestPlace("lamp", "radius", 100)` | As `place` |
| `TestActivate(thing)`, `TestTick()` or `TestTick(5)` | As `activate` and `tick` |
| `TestCall("GetRadius", lamp)` | As `call`, and gives what came out |
| `TestValue("steps", lamp)` | As `value`. Without a form it is a value for the game |
| `TestLog()`, `TestMessage(0)`, `TestMessage(0, 0)` | The log as one text; the first message; and the first value in its text |
| `TestForm("coin")`, `TestPlayer()` | As `form` and `player` |
| `TestEquals(came, expected)` | Ends the test when the two are not the same |
| `TestFail("why")` | Ends the test |
| `TestAt("lamp_test.luau:12")` | Says where in its source the test is, and a failure begins with that |

## What happens

- **Nothing passes by itself.** A tick is made when the test says so. In it, what the mod asked for before happens first, then the scripts of the plugins run, and then the mod is told what happened.
- **What a test does happens at once** and belongs to the next tick. The mod is told of it when that tick is made.
- **What a mod does comes one tick later.** In the first tick the lamp above is used and the mod sees it. In the second one its light is wider. A test that asks too early gets the old value.
- **A mod that fails ends the test,** with the tick, the reason, what it did cost, and its last lines in the log. One that never ends is stopped at the limits that a player has too, so no test hangs.
- **Only the program in the sandbox has steps.** A mod that is compiled into the test is counted by its calls and commands. One that goes on without an end and without a call to the engine is not stopped there, so test the program too.
- **A mod that asks for the time or for chance cannot be loaded,** because nothing in the engine gives it either. Compiled into a test it could still ask the computer, and `compare` finds that.
- **A test is never a mod.** A program that asks for `test.run` is refused by every game, whatever the player agrees to.
- **It is the same on every computer,** and needs neither the game nor a network.

## Limits and known faults

- One mod in a room, so a mod that needs another one cannot be played yet.
- A mod names the thing on which a function is called as an argument, as in `set_radius(engine, 150.0, Some(lamp))`. That is a stopgap until functions can be called on something.
- A script in a made-up plugin has to be written with the generator of this repository, `nvsim-testkit`. A plugin from a file cannot be put in yet.
- A test that is a program can make 20,000 ticks.
- A whole number equals one with a fraction of the same size, because some languages have only one kind.

## Where it lives

- [`nvengine-playground`](../../engine/crates/nvengine-playground/README.md): the room, the comparison and the tests that are programs. The examples of this page are in `tests/playing/`, and a test there compares the two.
- [`nvengine-codemod`](../../engine/crates/nvengine-codemod/README.md): the host, and the permission `test.run`.
- [The design](../design/making-mods.md), and [Writing a code mod](code-mods.md).
