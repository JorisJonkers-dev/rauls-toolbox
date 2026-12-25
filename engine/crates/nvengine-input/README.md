# nvengine-input

What a player presses becomes an action. The rest of the engine knows actions and no keys.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#input).

| Item | Is |
| --- | --- |
| `RawInput` | What a device tells: a button goes down or up, a stick stands somewhere else, the mouse moved, or the device is gone |
| `Control`, `Binding` | A key, a button or an axis, and what of it does an action |
| `ActionDef` | An action, as the crate that needs it declares it: its name, when it can be done, whether it is pressed or moved, its words for the player, and its default keys |
| `InputContext` | What the player is doing: playing, in a menu, in a field that takes text, or in the console. A key can do another action in each. |
| `InputMap` | Which key does which action, made from the declarations and the settings of the player |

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

Who comes later and finds a key taken goes without it. `InputMap::conflicts` names the action, the key and who has it, so the settings page can show it. A mod with such a default loads all the same.

`InputMap::bind` refuses a key that another action has, with the name of that action.

## The keys are settings

Every action has a setting of the player, `input.bind.` and the name of the action, with the keys and spaces between them. The map follows from the settings and is never saved itself. An action whose setting is an empty text has no key.
