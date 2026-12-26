# Data and identity

Status: draft for the owner's review, 2026-12-23, Task #117 of epic #113. Decisions D10, D28, D30,
D34 and D35 are in the [README](README.md#decisions), and so are those that start with P. The core
types of the simulation are in [engine-extension.md](engine-extension.md#core-types). A type
marked `today` exists in the code; every other name is a proposal.

## The rules

1. **One id inside a session, one key outside it.** Code that runs uses `FormId`. What is stored or
   sent uses a key that names the plugin ([ADR
   0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md)).
2. **Plugin data is read once and never changed.** The form table is built when the game starts.
   What play changes is state beside it, not an edit of it.
3. **One place decides which plugin wins.** `nvdata-resolve` does it for the engine, Raul's
   conflict view and the checks, so they cannot disagree.
4. **A save holds differences.** What play did not change is not written.

## From a file to a form

```mermaid
flowchart LR
  VFS[nvdata-vfs: which file] --> ESM[nvdata-esm: records and subrecords as bytes]
  LO[LoadOrder] --> MM[MasterMap per plugin]
  ESM --> RT[RecordTable: every version of a record, the winner last]
  MM --> RT
  RT --> DEC[nvdata-records: typed values from a layout]
  DEC --> CONV[One converter per form kind]
  CONV --> FT[(FormTable: immutable)]
  FT --> SIM[nvsim-*: systems and scripts]
  ST[(State stores)] --> SIM
  SIM --> ST
  RT --> RAUL[Raul: conflict view]
```

## Identity

```mermaid
classDiagram
  direction LR
  class RawFormId {
    <<today, readers only>>
    32 bits, top byte counts in the masters of its file
  }
  class FormId {
    <<today, one session>>
    64 bits, plugin slot and local id
    +is_run_time() bool
  }
  class FormKey {
    <<today, lasts>>
    +plugin: PluginKey
    +local: LocalId
  }
  class StableKey {
    <<enum, lasts>>
    Plugin(FormKey)
    RunTime(LocalId)
  }
  class LoadOrder {
    <<today>>
    +to_key(id: FormId) FormKey
    +from_key(key: &FormKey) FormId
  }
  class MasterMap {
    <<today>>
    +resolve(raw: RawFormId) FormId
  }
    class SessionKeys {
    +to_stable(id: FormId) StableKey
    +from_stable(key: &StableKey) Option~FormId~
  }
  class RunTimeForms {
    +allocate(creator: Creator) Result~FormId, Exhausted~
    +creator(id: FormId) Creator
    +reclaim(used: &IdSet) at load only
  }
  MasterMap ..> RawFormId : takes
  MasterMap ..> FormId : gives
  LoadOrder ..> FormId
  LoadOrder ..> FormKey
  StableKey --> FormKey
  SessionKeys --> LoadOrder
  SessionKeys ..> StableKey
  RunTimeForms ..> FormId : place 255, which plugins skip
```

| Where | Name of a form |
| --- | --- |
| In a plugin file or an original save | `RawFormId`, turned into a `FormId` while reading |
| In the simulation, scripts, events, commands, projections, code mods, the console | `FormId` |
| In saves, over the network, in the launch plan, in logs for later | `StableKey` or `FormKey` |

A form made at run time has 24 bits for its own number, about 16.7 million. A number is never used
twice in one session, because an event, a ticket or a script may still hold it. While a save is
loaded, the numbers that nothing in it refers to become free again. A player who joins gets the
host's list of free numbers with the snapshot and frees nothing. So `StableKey::RunTime` names one
form within one save, and a tool that compares two saves or keeps a log for later adds the creator
and the time. When none is left, creating a form is refused and the mod gets that answer with its
ticket.

The places of the plugins are fixed for a session. Adding, removing or moving a plugin takes effect
at the next load, through `StableKey`.

## Forms and state

```mermaid
classDiagram
  direction LR
  class RecordTable {
    +versions(id: FormId) Vec~RecordVersion~
    +winner(id: FormId) RecordVersion
  }
  class RecordVersion {
    +plugin: PluginSlot
    +kind: RecordKind
    +body: bytes on demand
  }
  class FormTable {
    <<immutable after the start>>
    +get~F: Form~(id: FormId) Option~&F~
    +kind(id: FormId) Option~FormKind~
    +ids_of(kind: FormKind) Iter~FormId~
  }
  class Form {
    <<trait>>
    +KIND: FormKind
    +from_record(r: &RecordVersion, layout: &Schema, map: &MasterMap) Result~Self, FormProblem~
  }
  class ActorForm
  class ItemForm
  class QuestForm
  class RunTimeFormTable {
    +create(def: FormDef, creator: Creator) FormId
    +get~F: Form~(id: FormId) Option~&F~
  }
  class FormDef {
    <<enum, D34, joined in nvsim-game>>
    Item(ItemDef)
    Effect(EffectDef)
    Spell(SpellDef)
    Perk(PerkDef)
    Message(MessageDef)
    List(ListDef)
  }
  class Forms {
    +get~F: Form~(id: FormId) Option~&F~
  }
  class Store~T~ {
    +get(id: FormId) Option~&T~
    +get_mut(id: FormId, origin: Origin) Option~&mut T~
    +changed_since(tick: Tick) Iter~FormId~
  }
  RecordTable o-- RecordVersion
  FormTable ..> RecordTable : built from the winners
  FormTable o-- Form
  Form <|.. ActorForm
  Form <|.. ItemForm
  Form <|.. QuestForm
  RunTimeFormTable --> FormDef
  Forms --> FormTable
  Forms --> RunTimeFormTable
  Forms --> Overrides : first
```

- **A form kind is one file** in the crate of its domain: the struct, its converter and its tests.
  The build finds the files, as for the function table, so nobody keeps a list.
- A record that cannot be converted is a `FormProblem` with the plugin and the subrecord. The game
  goes on without that form, and Raul's check shows the problem before the start (P6).
- `Forms` looks in both tables. Systems and scripts do not know whether a form came from a plugin.
- `FormDef` and the command `CreateForm` are drawn as one type each, but their variants belong to
  domains: an item to one crate, a message to another. They are joined like commands, one file per
  domain, in `nvsim-game` (S11).
- A `Store` holds the state of one domain, such as health or the contents of a container. It knows
  what changed, and projections, hashes and saves all use that one mark.
- Changing a property of a base form during play, as some script functions do, is an entry in an
  `Overrides` store in `nvsim-core` that `Forms` reads first. It has a section of its own in the
  save, always holds whole values, and keeps the entries of a form whose plugin is missing. The
  table itself stays as it was. The entry holds the new value itself, not a difference, and the
  plugin's value at that time. When an update of the plugin changes that value, the entry stays in
  force and the load report says so, once for every update. A kind of form says that it can change
  (`ChangeableForm`), because it then needs an own version and own steps in the save. The section
  `overrides` can start empty: every form is then as its plugin has it. A save without a change has
  no such section, and an entry of a kind that this program cannot change is kept as it is.

## Extending the data

| To add | Do this | Who |
| --- | --- | --- |
| A form kind | One file with a `Form` in the crate of its domain, a layout in `nvdata-records`, tests on synthetic data | A contributor |
| A property that a code mod needs on forms | Declare a `DataSchema`; the engine stores, saves and repairs it (D10) | A mod author |
| A new form in the world | A plugin, or `CreateForm` for the kinds of `FormDef` (D34) | A mod author |
| A kind that mods may create | A variant of `FormDef` with its limits, its save layout and its removal rule | A contributor |

## Saves

```mermaid
classDiagram
  direction LR
  class SaveFile {
    +header: SaveHeader
    +sections: Vec~Section~
  }
  class SaveHeader {
    +magic and container version
    +card: Option~SaveCard~
    +plugins: Vec~PluginKey~
    +tick: Tick
    +session: Option~SessionId~
  }
  class SaveCard {
    <<what a player knows a save by>>
    +characters: Vec~SavedCharacter~, whose save it is first
    +kind: by hand, quick, by itself
    +title, place, clock, level, played, saved, game
  }
  class Section {
    +owner: SectionId
    +version: u32
    +digest: Digest
    +body: bytes
  }
  class SaveSection {
    <<trait, one per domain>>
    +ID: SectionId
    +VERSION: u32
    +UPGRADES: one step per version after the first
    +CAN_START_EMPTY: bool
    +write(view: &SaveView, w: &mut SectionWriter)
    +read(r: &mut SectionReader, keys: &SessionKeys) Result~State, SaveError~
  }
  class SaveView {
    <<unchanging copy of one tick>>
  }
  class SectionWriter {
    +form(key: StableKey)
    +value(v: Scalar)
    +list(len) and text(t), each with its length first
  }
  class LoadReport {
    <<today, one per load, in nvsim-game>>
    +left_out: Vec~SectionId~
    +missing: Map~PluginKey, number of forms that sleep~
    +unknown: Vec~SectionId~
    +outdated: Vec~FormKey~
    +unread: Set~FormKind~
    +brought_up: Map~SectionId, version it had~
  }
  class SaveStore {
    <<trait, seam of nvsim-save>>
    +write(name, bytes) atomic
    +read(name) bytes
  }
  SaveFile *-- SaveHeader
  SaveHeader *-- SaveCard
  SaveFile *-- Section
  SaveSection ..> Section : makes and reads
  SaveSection ..> SaveView
  SaveSection ..> SectionWriter
  LoadReport ..> SaveFile : what of it did not fit
```

- `nvsim-save` is a domain crate over bytes: it turns state into the bytes of a save and back, and
  opens no file. `SaveStore` is a seam, and the engine implements it on `nvbase-files` (S4). So a
  domain crate may depend on `nvsim-save`, which it could not if that crate wrote files itself.
- A section `core` belongs to `nvsim-core`. It holds the tick rate, the tick, the inbox and the
  number of the next event (S5). The rate is there because it belongs to the save
  ([engine-side.md](engine-side.md#settings)), and the number because the event log goes on from it
  after a load.
- The bytes of a section are little-endian values, with a length before every list and every text.
  `SectionWriter` writes them, and no new dependency is needed for it (S8). The hash of the state
  is fed in the same way.
- Every domain crate owns one section and its version (D35). Every version since 1.0 is accepted:
  each step from one version to the next is a function of its own (`Upgrade`), from the bytes of the
  one to the bytes of the other, and they run one after another on a copy. `read` knows the present
  version only. The stores change only when the whole chain has succeeded, and a chain that fails is
  damage like any other, with the bytes of the old version kept. The data of mods
  migrates after that, on its own ([code-mods.md](code-mods.md#data-that-lasts-d10-d28-d30)).
- The writer takes a `StableKey` for a form and has no way to write a `FormId`, so a section cannot
  store an id that means something else after the load order changed.
- The head names the plugins in their order, and that is all a load needs: which game it was, whose forms
  sleep now, and what a peer compares when it gets a copy of the state. Version 1 of the file had the digest
  of the launch plan beside them. That covers the folders of one computer, so it cannot say whether a save
  fits, and version 2 has none. The digest of what is played
  ([co-op.md](co-op.md#what-is-compared-before-anybody-plays)) does not belong in the head either: a save
  goes on with other versions of its plugins, and the load report says what changed.
- A test save of every version is generated from code by the testkit and kept as a small file of
  synthetic data, so that an old version stays readable.
- A section whose owner is unknown is carried along byte for byte. That is how a save survives an
  engine without a certain mod or part (D30).
- A section with a wrong digest, or one that its domain cannot read, is refused by name. The player
  may then load the save without it when that domain says it can start empty (`CAN_START_EMPTY`,
  which every section states); the state of quests cannot, and then the save is refused (P7) and its
  file stays as it is, for an older save or a later repair. The section `core` can never be left out.
- When the save was loaded without the section, the damaged bytes are carried along in a section
  `damaged` until the player cleans up, so nothing is lost by saving again. The section of the domain
  itself holds what was played since. A damaged section of a domain that this program does not have
  can be left out too; the program that has the domain then asks again.
- Forms of a plugin that is missing are treated like those of a missing mod: asleep, counted on the
  load screen under the name of the plugin, and back when the plugin is.
- A load answers with one `LoadReport`. The engine writes it to the run log, and a load screen shows
  it.
- A save is written to a new file and then renamed, so a crash or a full disk leaves the old one
  whole. An autosave copies the state at the end of a tick, and `Saves` of `nvengine-loop` turns the
  copy into a file on another thread while the game goes on. One save is written at a time, and a
  load and the end of the program wait for it. The app says when the game
  saves by itself, and a setting says how many of those saves a character keeps.
- **A character has a number, and its name is only shown.** The number is random and has 64 bits. The app makes
  it once, when the player begins a new game, and it enters the simulation in the command `Join` like
  everything else that comes from outside. From then on it is in the state. No system ever makes one, so two
  machines that get the same commands have the same state.
- The head has a card with that number, so a list of saves reads the start of each file and no state. The saves
  of a character have a folder with its number as the name, and each character has its own turns of quicksaves
  and autosaves. The state and the card can only differ after a load of a save without a card: then the app
  makes a number, and the command `Renumber` puts it into the state before the next save.
- The name of a character, the title of a save, and the picture beside it are for the player alone. No system
  reads them, so they are not in the state.
- Original saves are read only by `nvdata-fos`, on explicit import, into the same stores.

## Tests

- A round trip through a save gives the same hash of the state, for generated worlds.
- A plugin removed, a save made, the plugin added again: the state of its forms is back.
- Load orders of 300, 1,000 and 5,000 plugins build the tables within a budget.
- Two plugins that change one record: the engine and the conflict view name the same winner.
- A damaged section that may be empty is refused by name and the rest loads; a damaged quest
  section refuses the save. Either way its bytes are still there after saving again.
- A save loads with its plugins in another order, and every reference names the same form.
- A migration that fails in its last step leaves nothing changed.

## Open questions

None that blocks.
