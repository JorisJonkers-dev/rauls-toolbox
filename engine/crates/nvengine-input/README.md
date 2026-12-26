# nvengine-input

What a player presses becomes an action, and an action becomes a command for the simulation or a step in a menu. The rest of the engine knows no keys.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#input).

| Item | Is |
| --- | --- |
| `RawInput` | What a device tells: a button goes down or up, a stick stands somewhere else, the mouse moved, or the device is gone |
| `Control`, `Binding` | A key, a button or an axis, and what of it does an action |
| `ActionDef` | An action, as the crate that needs it declares it: its name, when it can be done, whether it is pressed or moved, its words for the player, and its default keys |
| `InputContext` | What the player is doing: playing, in a menu, in a field that takes text, in the console, or in front of a film. A key can do another action in each. |
| `InputMap` | Which key does which action, made from the declarations and the settings of the player |
| `InputBridge` | The one place where actions become commands or steps in a menu. It is a plain value without a window, a device or a clock. |
| `MenuStep`, `menu_actions` | The steps that every menu needs, and the actions for them: confirm, back, the four directions, next page and previous page |
| `InputPlugins` | The one plugin group of this crate. It adds Bevy's `InputPlugin` too, so no other crate does. |
| `Acts`, `Act`, `send` | Resource: what happened in this frame to the actions that a crate reads by itself, and how that crate sends the command that it makes of them |
| `Controls` | Resource: the bridge of the app. `enter` changes the context, and `record` and `replay` are for a recording. |
| `MenuSteps` | Resource: the steps in a menu of this frame |
| `Hands`, `Typed`, `Pointed` | Resource: what was written in this frame, where the mouse points, and which device the player used |
| `declare_actions` | How a plugin declares its actions |

Which default an action has is a choice of this engine. It says nothing about the original game.

## How a binding is written

`key:Enter`, `mouse:Left` and `pad:South` press something. `pad:LeftStickY` and `mouse:X` move something. Where the two meet, the binding has a direction:

- `pad:LeftStickY+` presses something while the stick is up.
- `key:KeyW+ key:KeyS-` moves something to one end with one key and to the other end with the other.

A key has the name of its place on the keyboard, whatever is printed on it. A button of a controller has the name of its place too. The mouse cannot press something by moving, because it never comes to rest at a place.

## Who gets a key

In one context a key does one action.

1. What the player chose comes first.
2. Then come the defaults of the engine. Two of them that want the same are a fault in the code and stop the start.
3. Then come the defaults of the mods, in the order of the mods.

Who comes later and finds a key taken goes without it. `InputMap::conflicts` names the action, the key and who has it, so the settings page can show it. The run log says it too. A mod with such a default loads all the same.

`InputMap::bind` refuses a key that another action has, with the name of that action.

## The keys are settings

Every action has a setting of the player, `input.bind.` and the name of the action, with the keys and spaces between them. The map follows from the settings and is never saved itself. An action whose setting is an empty text has no key.

## From an action to a command

The crate that owns a command declares the action for it, with the way from what happens to the action to the command:

```rust
ActionDef::button(ActionId::new("example.ring"), InputContext::Play, "Ring", "Rings the bell.", "key:KeyR pad:West")
    .commands(|change| (change == ActionChange::Pressed).then(|| Ring.into()))
```

Hand it to `declare_actions` in the plugin of that crate.

The way gets nothing but the `ActionChange`: pressed, released, where an axis stands now, or how far the mouse moved it. It sees neither the world nor a clock, so the same input always gives the same commands. An action of the engine that becomes nothing is refused. An action of a mod becomes nothing yet.

## Several actions, one command

Some commands are made of several actions, and some actions have to be seen before the next tick, such as the way of the mouse that turns the view. The crate that declares such an action adds `told()` in the place of `commands`, and reads the resource `Acts` between the stages `Input` and `Step`. It holds, in the order in which it happened:

- `Act::Change`: an action was pressed or released, or the mouse moved it so far. This comes at once, also in a frame without a tick, and every way of the mouse for itself.
- `Act::Context`: the player does something else from now on, such as looking at a menu. Everything was let go right before it. What the crate keeps for the next tick, such as a jump, it forgets now.
- `Act::Tick`: a tick of this frame, with where these actions stand right before it. All that stands before it counts for this tick, and what comes after it for the next one.

`send` sends the command of a tick as the player. A replay fills `Acts` with the same for the same ticks.

## What a tick gets

The simulation gets the commands of the player per tick and not per frame, so their number does not depend on the frame rate.

- **A button** gives its changes: every press and every release since the tick before, also both in one tick.
- **A stick**, and keys that move an axis, are sampled once per tick: the tick gets where the axis stands right before it, and only when that is another place than the tick before got. What it did in between is lost.
- **The mouse** is summed up: the tick gets its whole way since the tick before, added in the order in which the device told it. A tick without a movement gets nothing.
- **The order** of the commands of one tick is that of the names of their actions, and for one action the order in which it happened. So it does not matter which device or which system told first.

A stick presses something when it is half way out, and lets go when it is back at four tenths. Nearer to the middle than a tenth it is at rest.

## A frame

One system in the stage `Input` does all of it:

1. It takes the keys from the settings when one of those changed.
2. It takes in the changes of the context since the last frame, and then what the devices told since then: the keyboard first, then the mouse, then the controllers. Bevy keeps the order within each and says nothing about the order between them.
3. For every tick that the frame will make it sends the commands with that tick. What was just heard counts for the first of them. A frame that makes no tick keeps it for the next one.

A key that repeats itself while it is down is pressed once. When another window gets the keyboard, everything on the keyboard and the mouse is let go. A controller that is gone lets go too. Two controllers count as one: what the last of them told counts.

A menu works without a game. The commands of a game that is not there go nowhere.

`Controls::record` keeps what the player holds at that moment, and then every change with its tick. `Controls::replay` hears that instead of the devices and gives the same commands in the same ticks, whatever the frame rate is, as long as the keys are the same.

No other crate of the engine reads a device, and none sends a command as the player but through `send`. A test of `nvengine-systest` looks for that in the source.

## A change of the context

When the context changes, everything that is held lets go. What was pressed is released, an axis goes back to the middle, and the way that the mouse went until then still counts. A key or a stick that is still held does nothing until it was at rest once. So the key that opens a menu does not press anything in it, and closing the menu does not make the player walk off.

The same happens when other keys are chosen while one is held.

## What is no action

A menu needs more than steps: the letters for a field, the place of the mouse with its button and its wheel, and which device the player used last. `Hands` has that for the frame, whatever the player is doing. It is written in the stage `Input`, by a system of its own.

Nothing of it becomes a command. So the way of the mouse that turns a view is an action, and its place in a menu is not. `Controls::record` does not keep it either: a replay has the steps in a menu and not the letters.

## Open

- **A direction that is held** makes one step in a menu and does not repeat it. The first menu with a long list needs that.
- **An event for a mod** whose action is pressed comes with the code mods.
- **What a command keeps going**, such as a movement until the stick is at rest, has to end by itself when a save is loaded. The first such command decides how.
