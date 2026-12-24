# The engine side

Status: draft for the owner's review, 2026-12-23, Task #119 of epic #113. Decisions D1, D15, D18,
D39 and D40 are in the [README](README.md#decisions), and so are those that start with P. A type marked
`today` exists in the code; every other name is a proposal.

The engine turns the simulation into pictures and sound and turns the player's input into commands.
It owns nothing that a save, a script or a peer can see ([the one
rule](engine-extension.md#the-one-rule)).

## Parts and their order

```mermaid
flowchart TB
  APP[nvengine-app: one line per plugin group] --> G1 & G2 & G3 & G4
  subgraph G1[Foundation]
    SET[nvengine-settings]
    AST[nvengine-assets]
    LOOP[nvengine-loop: owns SimLoop]
  end
  subgraph G2[World]
    MIR[nvengine-mirror: trait and generic plugin]
    WLD[nvengine-world, -actors, -items: one Mirror each]
  end
  subgraph G3[Presentation]
    RND[nvengine-render and its backends]
    SKY[nvengine-sky]
    AUD[nvengine-audio, -video]
    UI[nvengine-ui]
  end
  subgraph G4[Mods]
    CMH[nvengine-codemod]
    EXT[nvengine-extenders]
  end
  INP[nvengine-input] -- commands --> LOOP
  LOOP -- deltas and events --> MIR --> WLD
  WLD --> RND & AUD & UI
  AST --> RND & AUD & UI
```

- Each crate still exports one plugin group and `nvengine-app` only lists them.
- An engine crate may read components of another through a small public module. It never writes
  them and never orders its systems against those of another crate; the four stages below are the
  only order they share.
- A Bevy component or resource says what it is with the line `// state: mirror` or
  `// state: presentation` directly above the type (S9). The check of D18 reads that line.
- Each frame has four stages: `Input`, `Step`, `Mirror`, `Present`. A frame may step the simulation
  zero, one or more times. Everything that belongs to a tick happens inside `Step`, once per tick:
  apply the batch, run the systems, deliver events to mods and collect their commands for the next
  tick. So the result does not depend on how many ticks one frame holds. `Mirror` and `Present` run
  once per frame, after the deltas of every tick of that frame were applied. A stage is a Bevy
  system set, so a crate says which stage it is in and nothing more.

## Rendering

```mermaid
classDiagram
  direction LR
  class RenderBackend {
    <<trait>>
    +capabilities() RenderCaps
    +submit(frame: &SceneFrame)
    +end() FrameStats
  }
  class SceneFrame {
    <<plain data, no GPU types>>
    +alpha: place between the two ticks
    +meshes: Tracked~InstanceId, MeshState~
    +skins: Tracked~InstanceId, Pose~
    +lights: Tracked~LightId, LightState~
    +sky: SkyState
    +camera: CameraState
    +effects: Vec~EffectState~
  }
  class Tracked~K, V~ {
    +previous(k: K) Option~&V~
    +current(k: K) Option~&V~
    +changed() Iter~K~
  }
  class RenderCaps {
    +ray_tracing: bool
    +max_bones: u32
    +materials: Vec~MaterialModel~
    +effects: Vec~EffectId~
  }
  class WgpuBackend {
    <<main renderer, through Bevy>>
  }
  class RemixBackend {
    <<Windows, off by default>>
  }
  class DigestBackend {
    <<testkit: hashes what it is given>>
  }
  class SceneBuilder {
    +collect(mirror components) SceneFrame
  }
  class MaterialDef {
    <<data>>
    +model: MaterialModel
    +textures: Vec~TextureSlot~
    +values: Vec~MaterialValue~
  }
  class EffectDef {
    <<data, a mod may ship presets>>
    +effect: EffectId
    +values: Vec~EffectValue~
  }
  RenderBackend <|.. WgpuBackend
  RenderBackend <|.. RemixBackend
  RenderBackend <|.. DigestBackend
  SceneBuilder ..> SceneFrame
  SceneFrame *-- Tracked
  RenderBackend ..> SceneFrame
  RenderBackend ..> RenderCaps
  SceneFrame ..> MaterialDef
  SceneFrame ..> EffectDef
```

- `SceneFrame` is the whole contract. It is there every frame, with the state of the last two ticks
  and the place between them, so positions and skeletons move smoothly between ticks. `changed`
  lets a backend upload only what is new; for a backend that was just switched on, everything is
  new. It holds no type of a graphics library, so a backend can be swapped and a test can read it.
  `DigestBackend` hashes it: most rendering tests need no graphics card.
- `WgpuBackend` keeps Bevy's render graph inside. No other crate sees it (P11).
- A backend says in `RenderCaps` which effects and material models it has. The setting of a missing
  effect is shown as not available. A material whose model is missing is drawn with the plain one,
  and the report names it.
- **What a data mod may change (D40):** meshes, textures, `MaterialDef` and `EffectDef`. Values
  have a type, a range and a default, and a value outside its range is refused with the name of the
  file.
- **Adding an effect** is a contribution to this repository, not something a mod can bring: one
  file with its `EffectId`, its values and its pass. It starts off, like every graphics addition.
- Own shaders are not offered. When they are, it is a new capability with its own version, limits
  on time and a safe fallback.

## Assets

```mermaid
classDiagram
  direction LR
  class AssetSource {
    <<nvengine-assets on nvdata-vfs>>
    +open(path: GamePath) Result~AssetBytes, AssetError~
    +provider(path: GamePath) SourceName
  }
  class AssetLoader {
    +load(path: GamePath, kind: AssetKind) Handle
  }
  class Converter {
    <<trait, one per format>>
    +EXTENSION: str
    +Out: engine asset
    +convert(bytes, ctx: &ConvertCtx) Result~Out, AssetProblem~
  }
  class NifConverter
  class DdsConverter
  class AnimationConverter
  class SoundConverter
  class Placeholder {
    +for_kind(kind: AssetKind) Handle
  }
  class AssetReport {
    +missing: Vec~GamePath~
    +refused: Vec~AssetProblem~
  }
  AssetLoader --> AssetSource
  AssetLoader --> Converter
  AssetLoader ..> Placeholder : missing or refused
  AssetLoader ..> AssetReport : says why
  Converter <|.. NifConverter
  Converter <|.. DdsConverter
  Converter <|.. AnimationConverter
  Converter <|.. SoundConverter
```

- `nvdata-vfs` alone decides which file wins. The engine never looks for a file by itself.
- Reading a format is the work of an `nvdata` crate without Bevy; the converter only turns its
  result into an engine asset. A format added there needs one converter file here.
- `AssetLoader` always gives a handle. An asset that is missing or refused gets a visible
  placeholder and an entry in the report with the mod that provided it. The game goes on. The run
  log gets one line per file up to a limit, then a count, and Raul's check reads them there.

## Input

```mermaid
classDiagram
  direction LR
  class ActionId {
    <<generated enum, plus ids of mods>>
  }
  class ActionDef {
    +id: ActionId
    +context: InputContext
    +defaults: Vec~Binding~
    +kind: Button or Axis
  }
  class InputContext {
    <<enum>>
    Play
    Menu
    Text
    Console
  }
  class InputMap {
    +bind(action: ActionId, b: Binding) Result~(), Conflict~
    +resolve(raw: RawInput, ctx: InputContext) Vec~ActionEvent~
  }
  class InputBridge {
    +to_commands(e: ActionEvent) Vec~Command~
    +to_ui(e: ActionEvent) UiEvent
  }
  InputMap o-- ActionDef
  ActionDef --> InputContext
  InputMap ..> ActionId
  InputBridge ..> InputMap
```

- Devices give `RawInput`; the map turns it into actions; only the bridge makes commands. A test
  sends actions and needs no window.
- A code mod declares actions in its manifest with a name and a default. They show up in the same
  settings page as the engine's own, and pressing one sends the mod an event. When its default is
  taken, the action starts without a key, the settings page shows that, and the mod loads all the
  same.
- What the original gives scripts about keys and controls is answered from the actions of the tick,
  so a replay gives the same answer.

## Menus

```mermaid
classDiagram
  direction LR
  class UiModel {
    <<owned data>>
    +id: MenuId
    +owner: Engine or ModId
    +root: Node
  }
  class Node {
    +id: NodeId
    +kind: NodeKind
    +fallback: String
    +children: Vec~Node~
  }
  class NodeKind {
    <<text, image, button, list, bar, row, column, tabs, field>>
    a name and values, not a closed list on the wire
  }
  class UiAction {
    +target: declared command or row
    +args: Values
  }
  class UiRequest {
    <<enum>>
    Open(PlayerId, UiModel)
    Update(MenuId, UiPatch)
    Close(MenuId)
  }
  class UiHost {
    +handle(from: ModId, r: UiRequest) Result~(), UiProblem~
    +focus() Option~NodeId~
    +navigate(d: Direction)
    +activate()
  }
  class UiRenderer {
    <<trait>>
    +draw(tree: &UiTree, theme: &Theme)
  }
  class DataMenu {
    <<menu files of data mods>>
    +to_tree(file, values) UiTree
  }
  class Theme
  UiModel *-- Node
  Node --> NodeKind
  Node --> UiAction
  UiRequest ..> UiModel
  UiHost ..> UiRequest
  UiHost --> UiRenderer
  DataMenu ..> UiHost : the same tree
  UiRenderer --> Theme
```

- The engine's own menus, the menus of code mods (D39) and the menu files of data mods all become
  one tree of parts. So scaling, a controller, a screen reader and the theme work for all of them.
- A mod opens and changes a menu with a `UiRequest`. That is not a command: it changes nothing in
  the game, and it is neither saved nor hashed. `Open` names the player it is for. In a session a
  gameplay mod runs on every machine and makes the same request on each, and only the machine of
  that player shows it, so nothing about menus is sent. What the player presses comes back as a
  command with the mod as its source and the player beside it.
- Every tree goes through `UiHost`, also that of a data mod. It knows which part has the focus and
  moves it, and it shows a keyboard for a text field when there is only a controller. A mod gives
  every part an id and never handles a controller.
- A `UiAction` of a mod is a command with that mod as its source, or a call to one of its rows. It
  never becomes player input.
- A part that mods miss is added to `Node` with an example and a test for controller use. Old mods
  keep working, because an engine that does not know a part shows its `fallback` text with its
  children below each other, and as a button when it has an action.
- Text comes from a table per language. A mod ships its own table; the engine picks the language
  and falls back to the one the mod names as its first.

## Audio and video

`nvengine-audio` takes `SoundRequest` values from the mirror: which sound, where, how loud and in
which group. A sound that lasts, such as a radio, is state in the mirror. A single sound is an
event, and the mirror hands each event over once. It owns the voices and decides which are heard
when there are too many. The library behind it (kira, [ADR
0029](../adr/0029-kira-for-engine-audio.md)) stays inside the crate, and a recording fake takes its
place in tests. Video goes the same way.

A script that plays a sound or shows a message changes nothing that the simulation keeps. The
function puts an event in the event log, and the engine reads it there (S3). So there is no queue
between the two that breaks the marking of D18, and the bridge of `Ui` and `Sound` needs no engine
([engine-extension.md](engine-extension.md#capability-traits-d11)).

## Settings

A setting is declared where it is used: name, type, range, default, when it takes effect, and
whether it is a graphics addition, which then starts off. The settings page, the console and Raul
read the same declarations. A setting that changes the simulation, such as the tick rate, belongs
to the save and in co-op to the session.

A new game makes 60 ticks per second, and one frame makes at most 5 ticks; a machine that cannot
keep up runs behind real time instead of skipping what happens in the game (S6). A new rate counts
from the next load, never in the middle of a game. Both numbers are a choice of this engine. They
state nothing about how any game steps.

## Extending the engine side

| To add | Do this |
| --- | --- |
| Something of the simulation on screen | A `Mirror` in the crate of that kind, and components marked `mirror` |
| An effect or a material model | One file with its values and its pass, off by default |
| A graphics backend | An implementation of `RenderBackend` in a crate of its own |
| A file format | A reader in `nvdata`, a converter here |
| A part for menus | A `NodeKind` with its drawing, its controller use and an example |
| An engine crate | A plugin group and one line in `nvengine-app` |

## Open questions

None that blocks.
