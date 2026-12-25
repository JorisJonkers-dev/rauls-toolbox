# Engine feature map, second level: actors, animation and gameplay

Date: 2026-12-24. Status: research note for issue #71. It says what an engine for Fallout: New
Vegas must be able to do for its people, their movement and the rules of the game, as features that
a test can show. The first level is
[engine-feature-map-2026-12-15.md](engine-feature-map-2026-12-15.md); for the three capabilities
below, this note goes before its tables. The other half, from menus to co-op, is a note of its own
(issue #72).

The features are items in `catalogue/nvengine/`: one group file for each feature set below. There
they have their status and, later, their tests. This note holds what is known about each of them.
Where the two differ, the catalogue is right about ids and status, and this note about facts.

| Capability | Feature sets | Features | First version | Later |
| --- | --- | --- | --- | --- |
| Actors and AI (`actors_ai`) | 8 | 72 | 50 | 22 |
| Animation (`animation`) | 6 | 42 | 26 | 16 |
| Gameplay systems (`gameplay`) | 16 | 134 | 92 | 42 |
| Together | 30 | 248 | 168 | 80 |

## How to read it

- **A feature** is something that a player or a mod author notices, or that a test can show. Its id
  stays, also when its title changes.
- **First version** is the smallest part of a feature set that is of use by itself. **Later** is what
  the unmodified game needs beyond that. Both speak about one feature set and not about the order
  in which the sets are built; the order has a section of its own. A later feature can be built
  already.
- **documented** means that a source says so. The last column names it. What a page about a mod says
  the original does is counted as documented too: it is what its author wrote down, and an
  observation can still correct it.
- **hypothesis** means that no source was found. The last column then says which observation would
  settle it. Such a row must not become code before that.
- Where a row names a decision of this repository, it says what the engine will do, and nothing about
  the original.
- "Which is a fault" marks a known fault of the original; there are 48 such rows here. The
  engine does not copy it, unless scripts or mods depend on it. The spec of the rule decides that.

The first level had one item for each large part. Those items are retired, with the names of the
sets that replace them: work is counted on the features below, and counting both would count it
twice. For gameplay, menus, sound and scripts this follows in a change of its own, because other work
changed those files at the same time.

Single script functions are not features here. The function table counts them (issue #21).

## What is built

None of these features on 25 December 2026. A feature counts as built when a test shows it. The clock and
the inventories are being built in #440, and skins and skeletons in #456.

## Sources

A feature can have more than one statement in the tables: 265 are documented and 49 are hypotheses. Nothing was observed for this note.

| Short name in the tables | What it is |
| --- | --- |
| wiki, *title* | A page of the GECK wiki, read in the saved copy that [source-archive.md](../source-archive.md) describes. The 18 pages are listed at the end. |
| manual, *page* | The official manual of the PC version, 24 printed pages, [as Steam serves it](https://store.steampowered.com/manual/22380), read 2026-12-24 |
| `folder/file` C*n* | Claim *n* of that page in [specs/](../../specs/README.md), which names the public page behind it |
| layout `kind` | The names of fields in `crates/nvdata-records/layouts/fnv/`, which come from published format descriptions |
| PLAN, ADR, design pages, decision D*n* or P*n* | This repository: [PLAN.md](../PLAN.md), [adr/](../adr/), the pages of [design/](../design/README.md) and the decisions listed there |

- Facts are in own words. Nothing was copied from a page, and no text of the game stands here.
- Some wiki pages were written for Fallout 3. They carry a mark, and that New Vegas does the same is
  taken over from them and still to be observed.
- Not read: the code of any other project, and any public documentation of other open engines. The
  saved copy of the wiki has no page on the kinds of task or on conditions, so the rows on tasks
  stand on the field names and on the tutorials.

## Order

A proposal for the order in which the sets are of use. The issues of epic #203 decide.

| Step | What works at its end | Feature sets of this note |
| --- | --- | --- |
| 1. One person in one room | Load a room from plugins, walk through it, pick something up, see and hear it. | `gameplay.time`, `actors_ai.character`, `animation.bodies`, `animation.playback`, `gameplay.inventory` |
| 2. People who talk, and a first quest | The people of a room follow their day, talk, and a quest goes from its first to its last stage. | `actors_ai.navigation`, `actors_ai.routines`, `animation.speech`, `gameplay.quests`, `gameplay.dialogue`, `gameplay.levels` |
| 3. A fight | Weapons, wounds and death, and people who notice, attack and flee. | `animation.marks`, `animation.reactions`, `gameplay.weapons`, `gameplay.damage`, `gameplay.effects`, `actors_ai.factions`, `actors_ai.detection`, `actors_ai.combat_ai` |
| 4. A town, and coming back to it | Buy, sell, open, travel, save, load, and play with a controller and with menus of any size. | `gameplay.trade`, `gameplay.locks`, `gameplay.travel`, `actors_ai.spawning` |
| 5. The whole game, mods and company | Everything else that the unmodified game has, then what mods and several players need. | `gameplay.vats`, `gameplay.reputation`, `gameplay.hardcore`, `gameplay.crafting`, `gameplay.gambling`, `actors_ai.companions`, `animation.mod_animations` |

## Testing without game files

Three things carry all tests below, and none needs the game.

- **Made-up data.** The testkits write plugins, meshes and animations from code. A test never holds a
  record of the game.
- **A simulation without a window.** Commands go in, events and state come out, and the same commands
  give the same hash. So most rules are tables of inputs and results.
- **Recording stand-ins** for picture and sound, which list what was asked of them.

A comparison with the original is a separate step on the owner's machine
([research-method.md](../research-method.md), rung 3). It turns a hypothesis into a fact and is never
part of a check here.

## Actors and AI

### actors_ai.character: What a character is

- **First version:** attributes, skills, health and the values worked out from them, for people and creatures, also when a template fills them in.
- **Later:** fatigue, values that only scripts use, races that scripts change.
- **Needs:** the record tables of `nvdata` and the domain of actors in the simulation.
- **How to test it without game files:** records of made-up characters from the testkit; each rule gets a table of inputs and results, and a test changes one attribute and looks at the values that follow.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `attributes`: Give every character seven attributes | First | Strength, Perception, Endurance, Charisma, Intelligence, Agility and Luck, each a number from 0 to 10. | documented | wiki, Stats List; layout `npc_` DATA |
| `skills`: Give every character skills from 0 to 100 | First | The record of a person holds a value and an offset for 14 skills; one of the 14 is left over from Fallout 3 and unused, though the program still reads it. | documented | wiki, Stats List; layout `npc_` DNAM |
| `derived_values`: Work out health, action points and carry weight | First | Settings hold a base and a factor for each: health follows level and Endurance, action points and carry weight have settings of their own. | documented | wiki, Settings; wiki, Stats List |
|  |  | The exact sums, and where they round. | hypothesis | Change one attribute at a time and read the values on the status page, for five values each. |
| `value_changes`: Keep the base of a value apart from what changes it | First | A value that is derived has a base, and what the author enters is added to it. | documented | wiki, Stats List |
|  |  | Lasting changes, effects that end and damage are three separate layers. | hypothesis | Give an effect that ends, a lasting change and damage to one value in every order, and read it after each step. |
| `templates`: Build a character from a template, part by part | First | Ten parts can come from the template one by one, among them traits, stats, factions, packages, model, inventory and script. | documented | layout `npc_` ACBS, TPLT |
| `races`: Give people a race with its own looks, voice and skill bonus | First | A race holds up to seven skill bonuses, height and weight per sex, voices, hair and eyes, and whether it is playable or a child. | documented | layout `race` DATA, VTCK, HNAM, ENAM |
| `creatures`: Put creatures in the world next to people | First | Creatures have a record kind of their own; their speed value scales the animation and not the walking speed as it does for people. | documented | layout `crea`; wiki, Stats List |
| `fatigue`: Knock a character out when its fatigue runs out | Later | Some weapons do fatigue damage, which heals by 1 a second; it is used to knock characters unconscious. | documented | wiki, Stats List |
| `essential`: Keep a character that a quest needs from dying | First | A flag marks such characters; they are knocked out instead of killed. A companion wakes up after a time from a game setting. | documented | layout `npc_` ACBS; `tweaks/settings-world-2` C23; `original-faults/engine-bugs-jip-jg-ttw` C18 |

### actors_ai.factions: Sides, friends and crimes

- **First version:** membership, relations, and hostility after theft, assault and murder that somebody saw.
- **Later:** warnings before an attack, disguises, giving up a fight.
- **Needs:** actors_ai.character, actors_ai.detection.
- **How to test it without game files:** two made-up factions and four characters; a table of relation, aggression and deed gives who turns hostile.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `membership`: Let characters belong to factions with ranks | First | A character lists its factions with a rank in each; a faction names its ranks for both sexes. | documented | layout `npc_` SNAM; layout `fact` RNAM, MNAM, FNAM |
| `relations`: Let relations between factions decide who fights whom | First | A relation is neutral, enemy, ally or friend. Races hold relations of the same kind. | documented | layout `fact` XNAM; layout `race` XNAM |
| `aggression`: Let aggression decide whom a character attacks on sight | First | Aggression has four steps, from never to everybody. | documented | layout `npc_` AIDT |
|  |  | The step decides at which relation an attack starts. | hypothesis | Place one character per step next to one of each relation and note who attacks. |
| `assistance`: Let friends and allies join a fight | First | A character helps nobody, only allies, or friends and allies. | documented | layout `npc_` AIDT |
| `warnings`: Warn someone who comes too near before attacking | Later | A character can have a radius in which it reacts, and settings hold the number of warnings and the time for trespassing. | documented | layout `npc_` AIDT; wiki, Settings; `original-faults/engine-bugs-open` C16 |
| `theft`: Make the owner react when somebody takes what is not theirs | First | Theft and trespass are minor crimes: only the owner reacts, asks the thing back or runs for help, and attacks when the thief goes on. | documented | manual 18 |
|  |  | Prompts for owned things are red. | documented | manual 20 |
| `trespass`: Treat opening a locked place that somebody owns as a crime | First | An owner who sees a locked door, container or computer opened attacks at once. | documented | manual 18 |
| `assault`: Turn the victim's friends hostile after an attack or a murder | First | Attacking without cause, fighting back as a thief and murder make the victim and its friends hostile, for murder when a witness cares. | documented | manual 18 |
| `yielding`: Let the player end a fight by putting the weapon away | Later | It may work, depending on what the attacker thinks of the player. | documented | manual 18 |
|  |  | Which value decides. | hypothesis | Yield to characters with different relation and aggression, ten times each. |
| `disguises`: Let clothes of a faction change how people react | Later | Wearing the uniform of a faction can make its enemies shoot. | documented | manual 17 |
|  |  | The wearer counts as a member for the time the clothes are on, and some characters see through it. | hypothesis | Wear one uniform in front of members, enemies and officers of that faction. |

### actors_ai.spawning: Who appears, and how strong

- **First version:** lists by level, zones and the return of enemies after some days.
- **Later:** boss and easy marks, and limits to what a zone may reset.
- **Needs:** actors_ai.character, world_streaming, gameplay.time.
- **How to test it without game files:** a made-up list and zone with a fixed seed; the test asks which entry is chosen at which level and that a second visit gives the same level.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `leveled_enemies`: Pick enemies from a list by level | First | A list holds characters with a level and a count, a chance to give nothing, and flags for picking from all levels below and for each one apart. | documented | layout `lvln` LVLD, LVLF, LVLO; wiki, Bethsoft Tutorial NPC population (Fallout 3) |
|  |  | An entry that is itself a template is chosen nearly every time, which is a fault. | documented | `original-faults/engine-bugs-open` C15 |
| `zone_level`: Keep the level that a place had on the first visit | First | The first visit fixes the level of an encounter zone; a zone has a lowest level. | documented | `tweaks/settings-world-2` C9; layout `eczn` DATA; wiki, Bethsoft Tutorial NPC population (Fallout 3) |
| `difficulty_marks`: Place easy, hard and boss enemies from one list | Later | A placed list has a modifier: none, easy, medium, hard or boss, relative to the zone. | documented | wiki, Bethsoft Tutorial NPC population (Fallout 3) |
|  |  | The factor of each modifier. | hypothesis | Read which entry of a list with ten levels appears for each modifier. |
| `enemies_return`: Bring enemies back after some days | First | A cell resets when the player last entered it three days before; a zone can forbid it, and a character has a flag for it. | documented | wiki, OnReset; layout `eczn` DATA; layout `npc_` ACBS |
| `every_visit`: Show every placed character on every visit | First | In the original, characters that are not persistent are missing on every second load of their cell, which is a fault. | documented | `original-faults/unofficial-patch-nvse` C1, C2 |
| `script_placed`: Let a script put a character into the world | Later | Such a character stays until a script or a reset removes it. | hypothesis | Place one by script, leave the cell for four days, and look. |
| `remains`: Leave bodies behind and clear them after a time | First | The number of bodies kept and the time follow settings, and a body with a quest item stays. | hypothesis | Kill thirty characters in one cell and count what is left after one hour, one day and four days. |
|  |  | Ash piles stay for ever in a zone that never resets, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C15 |

### actors_ai.routines: Daily life

- **First version:** a list of tasks with conditions and hours: travel, wander, use the place, patrol, follow, sit and sleep.
- **Later:** ambush, life in cells without a player, tasks that a mod adds while the game runs.
- **Needs:** actors_ai.navigation, gameplay.time, animation.playback.
- **How to test it without game files:** a made-up village of one cell with markers and chairs; the clock runs for a day in a few seconds and the test reads which task each character has at which hour.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `task_list`: Let a character do the first task on its list that fits | First | Tasks are packages with conditions and a schedule; an author can insert one at any place of the list. | documented | layout `pack` PKDT, PSDT; wiki, AddPackageAt |
|  |  | The list is read from the top, and the first task whose conditions and hours fit is done. | hypothesis | Give one character three tasks that all fit and change their order. |
| `schedule`: Start and end a task by hour, weekday and date | First | A schedule holds month, weekday or group of weekdays, date, start and length in hours. | documented | layout `pack` PSDT |
|  |  | A mark lets a task run once a day; for talks it does not work reliably, which is a fault. | documented | layout `pack` PKDT; `original-faults/engine-bugs-open` C13 |
| `use_the_place`: Let characters use the chairs, beds and corners around them | First | Such a task makes a character walk an area and use fitting things within 512 units. | documented | wiki, Bethsoft Tutorial NPC population (Fallout 3) |
|  |  | Settings hold the hours for meals and sleep and the time before the same thing is done again. | documented | wiki, Settings |
| `patrol`: Walk a patrol along linked points | First | A line of points is walked forth and back, a ring in one direction; each point can hold a pause and an animation. | documented | wiki, Bethsoft Tutorial NPC population (Fallout 3); layout `pack` PKPT |
| `travel`: Go to a place and stay near it | First | Kinds of tasks for this are find, travel, wander and guard, with a place given by reference, cell, start position or link, and a radius. | documented | layout `pack` PKDT, PLDT, PTDT |
| `follow`: Follow, accompany or lead another character | First | Follow, escort and accompany are kinds of tasks with a distance at which they begin and to which the leader waits. | documented | layout `pack` PKDT, PKFD, PKE2 |
| `eat_and_sleep`: Eat and sleep at set hours | First | Both are kinds of tasks. They often fail when the player is not in the cell, which is a fault. | documented | layout `pack` PKDT, PKED; `original-faults/engine-bugs-open` C11 |
| `furniture`: Sit, lean and lie at the right spot of a piece of furniture | First | Furniture has points at which a character enters it. | documented | wiki, Bethsoft Tutorial NPC population (Fallout 3) |
| `ambush`: Wait hidden until somebody comes near | Later | Ambush is a kind of task of its own. | documented | layout `pack` PKDT, PKAM |
| `task_scripts`: Run a mod's script when a task starts, changes or ends | Later | A script block exists for each. A change for a fight or a talk does not count, because those only interrupt a task. | documented | wiki, OnPackageStart; wiki, OnPackageDone; wiki, OnPackageChange |
| `without_player`: Keep daily life going where no player is | Later | Characters have four levels of care, from the loaded area to far away. | documented | `script/jip-actors-1` C20 |
|  |  | Tasks far from the player are often not carried out, which is a fault. | documented | `original-faults/engine-bugs-open` C11 |

### actors_ai.detection: Seeing, hearing and hiding

- **First version:** one value for how well one character notices another, from sight, light, sound and skill, and the three states the player sees.
- **Later:** searching for a lost target, bystanders that comment on what the player does.
- **Needs:** actors_ai.character, physics for lines of sight, world_streaming for light.
- **How to test it without game files:** characters on a flat floor with given light, distance and noise; a table of inputs gives the value and the state, and moving one input moves the value the right way.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `sight`: Notice someone by sight, light and distance | First | Somebody out of sight or in the dark is harder to notice. The light on a character is worked out every 3 seconds. | documented | manual 17; `tweaks/settings-world-2` C5 |
|  |  | How distance, angle and light add up. | hypothesis | Read the detection value while one of them changes in ten steps. |
| `hearing`: Notice someone by the noise of steps, armour and weapons | First | Heavy clothes, running and loud weapons are heard; weapons, explosions and projectiles have a sound level of loud, normal or silent. | documented | manual 17; layout `weap` VNAM; layout `proj` VNAM; layout `expl` DATA |
| `skill`: Let the sneak skill work against the other's perception | First | The skill counts only while crouching, and standing still is best. | documented | manual 17 |
|  |  | The bonus for level works the wrong way when the sneaker has the higher level, which is a fault. A sleeping target has a setting of its own. | documented | `original-faults/engine-bugs-open` C10; wiki, Settings |
| `sneak_state`: Show whether the player is hidden, looked for or seen | First | Hidden: nobody notices. Caution: somebody searches. Danger: an enemy has seen the player. | documented | manual 17 |
| `search`: Let a character look where it last noticed somebody | Later | Caution can stay on after every enemy is dead, which is a fault. | documented | `original-faults/engine-bugs-open` C8 |
|  |  | The search goes to the last known place and ends after a set time. | hypothesis | Be seen once, leave, and note where the searcher goes and for how long. |
| `bystanders`: Let bystanders react to weapons and odd behaviour | Later | Characters remark on a drawn weapon, a thrown grenade, a mine and carried objects, and judge the threat of a drawn weapon. | documented | `tweaks/settings-world-2` C12; `original-faults/engine-bugs-tweaks-gameplay` C30 |
| `disabled_marks`: Ignore markers that are switched off | First | In the original, characters still see markers that are disabled, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C19 |

### actors_ai.combat_ai: How characters fight

- **First version:** choose a target and a weapon, move, shoot or strike, flee, and stop.
- **Later:** cover, grenades, group behaviour and healing in a fight.
- **Needs:** actors_ai.navigation, gameplay.weapons, gameplay.damage.
- **How to test it without game files:** two characters on a flat floor and a fixed seed; the test reads the chain of decisions, such as attack, block and flee, and how often each comes in a thousand fights against the chance in the data.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `fighting_style`: Fight by the style that the data gives | First | A style holds chances and times for dodging, blocking, attacking, power attacks and waiting, and a radius for the fight. | documented | layout `csty` CSTD, CSAD, CSSD |
| `target_choice`: Choose whom to attack | First | The original does not make attackers prefer the player over companions; a mod adds it. | documented | `tweaks/settings-combat-3` C29 |
|  |  | Distance, threat and who hit last decide. | hypothesis | Let three targets at different distances hit a character in turn, and note its target. |
| `weapon_choice`: Draw a weapon that suits the distance | First | A style can limit a character to melee or to ranged weapons and scales the range. | documented | layout `csty` CSSD |
|  |  | Among the rest the weapon with the most damage at that distance wins. | hypothesis | Give a character three weapons and change the distance. |
| `flee`: Run away when courage or health runs out | First | Confidence has five steps from cowardly to foolhardy, settings scale it, and a style can add flight for survival. | documented | layout `npc_` AIDT; layout `csty` CSTD; wiki, Settings |
| `cover`: Take cover and shoot from it | Later | A style holds a radius to look for cover and the chance to use it, with waiting times. | documented | layout `csty` CSSD |
| `grenades`: Throw grenades in a fight | Later | Characters always use one throwing animation whatever the weapon names, which is a fault; a mod makes them drop it live when they die in the middle of a throw. | documented | `original-faults/engine-bugs-tweaks-gameplay` C13; `tweaks/settings-combat-2` C45 |
| `allies`: Know who fights on which side | First | In a fight a character has a list of allies and one of targets. | documented | `script/jip-actors-2` C12 |
| `facing`: Shoot only at what is in front | First | A style has a widest angle to a target. Creatures sometimes shoot the player while facing away, which is a fault. | documented | layout `csty` CSSD; `original-faults/engine-bugs-jip-jg-ttw` C38 |
| `fight_end`: Stop fighting when no enemy is left | First | The state of combat can stay on after a change of cell, which is a fault. | documented | `original-faults/engine-bugs-open` C8 |
| `healing`: Use healing items in a fight | Later | Companions use the healing items they carry when health is low. | documented | manual 15 |
|  |  | Other characters do the same. | hypothesis | Give an enemy healing items and hurt it slowly. |

### actors_ai.companions: Companions

- **First version:** take someone along, give the orders, trade with them, and see them get up after a fight.
- **Later:** how they fight, bonuses, healing.
- **Needs:** actors_ai.routines, ui_menus.item_menus, gameplay.dialogue.
- **How to test it without game files:** a recruit and a player in two made-up cells; commands give the orders and the test reads the task and the place of the companion after each.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `recruit`: Take someone along and send them away | First | At most one person and one creature or robot travel along at once. | documented | manual 15 |
|  |  | The limit sits in the quests and scripts of the game and not in the program, so mods can raise it. | hypothesis | Look which data holds the count, with the record view. |
| `orders`: Tell a companion to wait, follow, keep distance or step back | First | The wheel offers wait or follow, near or far, back up, talk and open the inventory. | documented | manual 15 |
| `stance`: Choose whether a companion attacks first and with what | Later | Aggressive or passive, and ranged or melee. | documented | manual 15 |
| `trade`: Swap items with a companion | First | The companion wears and uses better gear it gets. | documented | manual 15 |
| `heal_companion`: Heal a companion with an item of the player | Later | The wheel shows the health and the number of healing items left. | documented | manual 15 |
| `bonus`: Give the player a bonus while a companion is near | Later | Each companion has a bonus that ends when it leaves. | documented | manual 15 |
| `unconscious`: Let a companion fall down instead of dying | First | Outside hardcore mode companions are essential and wake up after a time. | documented | `tweaks/settings-misc` C2; `tweaks/settings-world-2` C23 |
| `travel_along`: Bring companions along through doors and fast travel | First | Those who follow arrive next to the player, those who wait stay. | hypothesis | Travel with one of each. |
| `credit`: Count a companion's kills for the player | Later | The damage of companions counts as the player's for experience. | documented | `tweaks/settings-misc` C12 |

### actors_ai.navigation: Finding the way

- **First version:** walk on the surfaces that the data marks, on every floor and round other characters.
- **Later:** doors that are locked on the way, travel through cells that are not loaded, swimming and dropping down, surfaces that scripts switch.
- **Needs:** navigation data in `nvdata`, physics for movement.
- **How to test it without game files:** made-up surfaces of a few triangles with doors and floors above each other; tests ask for the path, its length and that no step leaves the surface.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `walkable_ground`: Walk only where the data allows it | First | A mesh of polygons tells characters where they can walk. | documented | wiki, Bethsoft Tutorial Navmesh (Fallout 3); layout `navm` |
| `paths`: Find a way between two places, also through doors | First | Meshes link to each other and to doors. | documented | layout `navm`; layout `navi` |
| `floors`: Tell floors above each other apart | First | In the original, checks of height for markers and for meshes at doors do not work, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C27 |
| `avoidance`: Walk round others and things that moved | First | Characters step aside for each other and for loose objects, and push small ones. | hypothesis | Let two characters meet in a narrow hall, and put a crate in the way. |
| `blocked`: Go on with the next task when the way is blocked | First | A task can end because no path was found, unless a flag says that the place must be reached. | documented | wiki, OnPackageDone; layout `pack` PKDT |
| `doors`: Open, lock and unlock doors on the way | Later | Tasks can lock and unlock doors; the owner is not checked, which is a fault. | documented | layout `pack` PKDT; `original-faults/engine-bugs-open` C12 |
| `water_and_drops`: Swim or drop down where the task allows it | Later | Two flags of a task allow swimming and falls. | documented | layout `pack` PKDT |
| `far_travel`: Travel through places that are not loaded | Later | A traveller far from the player moves along links between cells by its speed and is where it should be when the player arrives. | hypothesis | Send a character across the map and look for it after half the time. |
| `changing_ground`: Switch walkable ground on and off while playing | Later | Scripts can switch a mesh off and on. | documented | `script/jip-miscellaneous-1` C26 |

## Animation

### animation.bodies: Bodies, clothes and faces

- **First version:** skinned bodies with clothes and a weapon in hand, and faces shaped by the data.
- **Later:** lost limbs, weapon parts on the model, scripts that change looks.
- **Needs:** meshes and textures in `nvdata`, rendering.
- **How to test it without game files:** a generated skeleton of a few bones and a skinned box; tests compare the place of every corner in a pose, and the list of models that a set of clothes gives.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `skeleton`: Move a body with its skeleton | First | The player has one skeleton for first person and one for third person; everybody else has the second. | documented | `knvse/animation-folders` C8 |
| `clothes`: Show worn clothes and armour on the body | First | A body has 20 places, such as hair, upper body and each hand; a piece names the places it covers. | documented | layout `armo` BMDT; layout `arma` BMDT |
|  |  | The places in a list of extra models are ignored, which is a fault. | documented | `original-faults/engine-bugs-open` C36 |
| `weapon_in_hand`: Show the weapon in the hand or on the back | First | Weapons can carry a part for the back; it can double or stay behind, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C1, C36, C37 |
| `faces`: Shape each face from its data | First | A person holds three sets of numbers for the shape and colour of the face, and a race sets limits. | documented | layout `npc_` FGGS, FGGA, FGTS; layout `race` PNAM, UNAM |
|  |  | The morph files of heads load only from archives in the original, which is a fault. | documented | `original-faults/engine-bugs-open` C25; wiki, TRI Files |
| `hair_and_eyes`: Give people hair, eyes and extra head parts | First | A person names hair with a colour and a length, eyes and head parts. | documented | layout `npc_` HNAM, HCLR, LNAM, ENAM, PNAM |
| `body_size`: Make bodies taller, shorter, thinner or heavier | Later | Height and weight stand in the race for each sex and in the person. | documented | layout `race` DATA; layout `npc_` NAM6, NAM7 |
|  |  | Weight changes the width of the body. | hypothesis | Show one character with three weights. |
| `lost_limbs`: Take limbs off a body | Later | Data lists the parts of a body, which can be cut off or burst, and the model for the end of the limb. | documented | layout `bptd` BPND, NAM1, NAM4; `tweaks/settings-combat-2` C20 |
| `weapon_parts`: Show attached parts on a weapon | Later | A weapon names a model for each combination of three parts; other characters show the bare weapon, which is a fault. | documented | layout `weap` MWD1, MWD7, WNM1, WNM7; `original-faults/engine-bugs-jip-jg-ttw` C4 |

### animation.playback: Moving

- **First version:** the right animation for walking, aiming, firing, reloading and standing about, with soft changes between them.
- **Later:** speeds that follow values.
- **Needs:** animation data in `nvdata`, animation.bodies.
- **How to test it without game files:** made-up animations with one bone that turns by a known angle; tests read the pose at given times and in the middle of a change.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `slots`: Play the animation that belongs to what a character does | First | The program has a fixed set of slots; a weapon and a character pick their files for each. | documented | `knvse/animation-folders` C1, C2 |
| `moving`: Walk, run, sneak, swim, turn and jump | First | Sneaking, swimming and power armour have animations of their own. | documented | `knvse/animation-folders` C34; `tweaks/settings-movement` C11, C20 |
| `weapon_handling`: Hold, aim, fire and reload each kind of weapon in its way | First | A weapon names one of 14 kinds, a grip, an attack and a reload animation. | documented | layout `weap` DNAM |
|  |  | A reload that puts in one round at a time repeats its middle part. | documented | `knvse/text-keys` C25; `tweaks/settings-combat-2` C38 |
| `first_person`: Show the player's own arms in first person | First | First person uses files of its own. | documented | `knvse/animation-folders` C7, C8 |
| `soft_changes`: Change softly from one animation into the next | First | A file can hold its own times for easing in and out. | documented | `knvse/text-keys` C14 |
|  |  | The camera jumps to the sights instead of moving there, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C1 |
| `upper_body`: Move the arms while the legs do something else | First | The lower body has animations of its own, such as landing, during which the original does not fire. | documented | `tweaks/settings-combat-2` C1 |
| `speeds`: Speed animations up and down by the character's values | Later | Agility changes the speed of reloading and drawing; the speed is wrong after loading a save, which is a fault. | documented | wiki, Stats List; `original-faults/engine-bugs-tweaks-gameplay` C2; `original-faults/unofficial-patch-nvse` C3 |
| `idles`: Play idle animations that fit the moment | First | Idle animations form a tree with conditions, loops and a delay before a repeat. | documented | layout `idle` ANAM, DATA |
|  |  | The same one is picked over and over, which is a fault. | documented | `original-faults/engine-bugs-open` C14 |
| `no_frame_link`: Play at the same speed at any frame rate | First | In the original, lips move too fast above 60 frames a second, which is a fault. | documented | `original-faults/timing-and-stutter` C2 |

### animation.marks: Moments inside an animation

- **First version:** the moment of the shot, the hit, the step and the end of a loop.
- **Later:** movement that comes from the animation.
- **Needs:** animation.playback.
- **How to test it without game files:** a made-up animation with marks at known times, played at three frame rates and speeds: each mark fires once, in order.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `shot_and_hit`: Fire or hit at the moment the animation shows it | First | Marks in the file give the moment of a hit and of the empty case; without help only one hit mark counts in one play. | documented | `knvse/text-keys` C1, C3 |
| `steps`: Play steps and gear sounds in time | First | Armour names sounds for walking, running and sneaking, with a chance for each. | documented | layout `armo` SNAM, TNAM |
|  |  | The step itself is a mark in the animation file. | hypothesis | List the marks of a walking animation with the reader of `nvdata`. |
| `loops`: Repeat the middle of an animation until it should stop | First | Attacks and reloads have a start, a loop and an end; a reload loop cannot be cancelled in the original. | documented | `knvse/text-keys` C2, C25 |
| `animation_moves`: Move a character by its animation | Later | Animations can move the player, also when no key is held. | documented | `tweaks/settings-movement` C27 |
| `furniture_marks`: Line a character up with a chair or a bed | First | The point of the furniture and the start of the animation meet at the end of the walk. | hypothesis | Sit down from four sides and film the last steps. |

### animation.reactions: Bodies that react

- **First version:** stagger, fall, lie dead, get up.
- **Later:** heads that turn, feet on slopes, pinned limbs.
- **Needs:** physics for falling bodies, animation.playback.
- **How to test it without game files:** a body of three linked boxes; tests check that a knocked-down body comes to rest, that it stands up where it lies, and that the head stays inside its limits.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `stagger`: Stagger when hit or crippled | First | Crippled limbs make the player stagger; a setting holds the health below which a hit knocks somebody down. | documented | `tweaks/settings-combat-2` C39; wiki, Settings |
|  |  | Some attacks knock down without touching, which is a fault. | documented | `original-faults/unofficial-patch-nvse` C8 |
| `falling_body`: Let a body fall freely at death or a knock-down | First | The data of a body names its loose form. | documented | layout `bptd` RAGA |
| `get_up`: Stand up again after a knock-down | First | The body picks the animation for lying on its back or its front. | hypothesis | Knock a character down ten times and film it. |
| `head_turn`: Turn the head towards what matters | Later | The data marks which part follows, a character can have it switched off, and so can a task. | documented | layout `bptd` BPND; layout `rgdl` DATA; layout `npc_` ACBS; layout `pack` PKDT |
| `aim`: Point the weapon up and down at the target | First | The upper body bends with the pitch of the view, in third person too. | hypothesis | Aim up and down and film the body from the side. |
| `feet`: Put the feet on slopes and steps | Later | The data of a loose body has switches for placing the feet, turning the head and reaching for things. | documented | layout `rgdl` DATA |
|  |  | Bodies without that data keep their feet level. | hypothesis | Stand on a slope with a person and a creature and look from the side. |
| `pinned_limbs`: Pin a limb to the wall with a bolt | Later | A projectile can have this mark; its marks for picking up and fading are then ignored, which is a fault. | documented | layout `proj` DATA; `original-faults/engine-bugs-open` C37, C38 |

### animation.speech: Faces that speak

- **First version:** lips that move with the voice, and the mood of a line.
- **Later:** gestures and blinking.
- **Needs:** audio_video.voice, animation.bodies.
- **How to test it without game files:** a generated lip track and a head with two morphs; tests read the morph weights at given times and at three frame rates.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `lips`: Move the lips with the voice | First | The movement is tied to the frame rate in the original, which is a fault. | documented | `original-faults/engine-bugs-open` C43; `original-faults/timing-and-stutter` C2 |
|  |  | A setting, 750 units by default, limits the distance at which lips move. | hypothesis | Change it and look at a speaker 900 units away. |
| `moods`: Show the mood that a line asks for | First | A line names one of eight moods and its strength. | documented | layout `info` TRDT |
| `gestures`: Play a gesture of the speaker and the listener | Later | A line can name an animation for both. | documented | layout `info` SNAM, LNAM |
| `blinking`: Blink and look around | Later | Blinking has a random pause within limits. | hypothesis | Film a face for two minutes and note the times. |

### animation.mod_animations: Animations that mods bring

- **First version:** files that replace the animation of one weapon or character, with the rule that decides who wins.
- **Later:** conditions, extra marks, reloading while the game runs.
- **Needs:** animation.playback, scripting.language for conditions, load order in `nvdata`.
- **How to test it without game files:** folders of empty made-up files in every documented form; a table of character, weapon and slot gives the file that wins.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `replace_for_one`: Replace animations for one weapon, character or race | First | Folders named by plugin and form, or a small file, say for whom a set of files counts. | documented | `knvse/animation-folders` C3, C4, C5, C6, C9, C10, C14 |
| `who_wins`: Decide which mod's animation wins | First | One form beats a whole plugin, and files right in a folder beat files deeper down. | documented | `knvse/animation-folders` C24, C29, C37, C38, C39 |
| `special_states`: Replace animations for one sex, for crippled legs or an attached part | Later | Folders with fixed names limit files to such a state. | documented | `knvse/animation-folders` C30, C31, C32, C33 |
| `conditions`: Use an animation only while a condition holds | Later | A line of script decides once, or in every frame. | documented | `knvse/animation-folders` C19, C20, C21, C23 |
| `variants`: Pick among several versions of one animation | Later | By chance, or in a given order. | documented | `knvse/animation-folders` C26, C27, C28 |
| `extra_marks`: Act on the extra marks that mods put into animations | Later | Marks for scripts, sounds, bursts, early attacks and blending. | documented | `knvse/text-keys` C2-C10, C12, C13 |
| `start_and_stop`: Play the first and last step of a walk | Later | Files with a set ending in their name are used for starting and stopping. | documented | `knvse/animation-folders` C36 |
| `in_archives`: Find such files in archives too | First | Loose files and archives both count since version 30. | documented | `knvse/animation-folders` C40, C41 |
| `reload_files`: Load changed animation files without a restart | Later | The settings page of the extender offers it. | documented | `knvse/animation-folders` C42 |

## Gameplay systems

### gameplay.time: Time, sleep and waiting

- **First version:** a clock and calendar that everything reads, waiting and sleeping.
- **Later:** slowed time for perks and cameras.
- **Needs:** the tick of the simulation.
- **How to test it without game files:** no data is needed: advance the clock by commands and compare date, weekday and hour, also over the end of a month and with a changed pace.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `clock`: Run a clock and a calendar | First | Time belongs to the simulation and moves by ticks; the player's screen shows date and time. | documented | [PLAN](../PLAN.md) 8.3; manual 10 |
| `pace`: Let game time run faster than real time | First | A global value says how many game minutes pass in one real minute; it starts at 30. | documented | wiki, List of Fallout 3 Global Variables (Fallout 3); wiki, SetGameHour |
| `wait`: Wait for some hours | First | Waiting and sleeping share one screen and pass hour by hour. | documented | wiki, MenuMode; `tweaks/settings-menus-1` C1 |
| `sleep`: Sleep in a bed to heal | First | Sleep heals health and limbs; in hardcore mode it does not restore health. | documented | manual 16; `tweaks/settings-misc` C2 |
|  |  | Beds that belong to others cannot be used. | documented | `tweaks/settings-world-1` C33 |
| `when_not`: Refuse sleeping and waiting in danger | First | It is refused in a fight, in radiation, in the air, while taking damage, under water and while trespassing. | documented | `tweaks/settings-world-1` C38 |
| `passed_time`: Bring the world up to date after hours that were skipped | First | Tasks, needs, effects and shops behave as if the hours had been played, and fights do not go on. | hypothesis | Wait eight hours next to a character with a timetable, with an effect running, and compare with playing them. |
| `slow_time`: Slow time down for a while | Later | A factor on time is used by an effect that keeps the player faster than the rest, and by kill cameras. | documented | wiki, Stats List; manual 24; `tweaks/settings-world-2` C34 |

### gameplay.inventory: Carrying and wearing

- **First version:** carry, drop, pick up, equip, containers, weight.
- **Later:** loose things in the hand, refilling shops and containers.
- **Needs:** actors_ai.character.
- **How to test it without game files:** made-up items with known weight; commands move them between a character and a box, and the sums stay the same whatever the order.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `carry`: Pick up, carry and drop items | First | Weapons, clothes, aid, ammunition and the rest are kept apart in lists. | documented | manual 9 |
| `weight`: Slow the player down when the load is too heavy | First | Whoever carries more than the limit cannot run, jump or travel fast. | documented | wiki, Stats List; `tweaks/settings-movement` C4, C7; `tweaks/settings-world-1` C22 |
| `equip`: Wear one thing at each place of the body | First | A piece names its places; the original lets two head items be worn when an extra model names them, which is a fault. | documented | layout `armo` BMDT; `original-faults/engine-bugs-open` C36 |
| `condition_stacks`: Keep items of different condition apart | First | Items of one kind and one condition form one entry. | documented | `script/jip-inventory` C18 |
| `containers`: Take from and put into containers | First | Containers are boxes, desks and dead bodies; taking from an owned one is theft. | documented | manual 20 |
| `random_contents`: Fill containers from lists by level | First | A list gives items by level with a chance for nothing, and can give all its entries. | documented | layout `lvli` LVLD, LVLF, LVLO, LVLG |
| `refill`: Refill containers after some days | Later | Some containers refill when their cell resets. The goods of a merchant are `gameplay.trade.stock`. | documented | `tweaks/settings-hud-1` C42; wiki, OnReset |
| `number_keys`: Put items on the number keys | First | Keys 1 and 3 to 8 hold an item each; key 2 changes the ammunition. | documented | manual 9 |
|  |  | The worst copy of a weapon is picked, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C2 |
| `quest_items`: Keep quest items from being lost | First | The player cannot get rid of an item that is marked for a quest. | documented | wiki, Quest and Dialogue Tutorial (Fallout 3) |
|  |  | Vendors can sell one, with odd results, which is a fault. | documented | `original-faults/unofficial-patch-nvse` C6 |
| `loose_things`: Pick up and carry things by hand | Later | A key grabs a loose thing and holds it in front of the player; a jump drops it. | documented | manual 2; `tweaks/settings-world-1` C27 |
|  |  | Its weight does not count. | documented | `tweaks/settings-movement` C22 |
| `take_away_all`: Take everything from a character and stop its effects | First | In the original, effects and unequip scripts of items taken this way are forgotten, which is a fault. | documented | `original-faults/engine-bugs-open` C2, C3 |

### gameplay.weapons: Weapons

- **First version:** fire, reload, aim, strike, throw, with wear and the needs of a weapon.
- **Later:** parts, kinds of ammunition, scopes, special moves.
- **Needs:** actors_ai.character, physics for rays and flight, animation.marks.
- **How to test it without game files:** made-up weapons with round numbers; a fixed seed and a wall at a known distance give hits, misses and spread, and a count of rounds.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `shots`: Fire shots that hit at once and ones that fly | First | A projectile is a missile, a lob, a beam, a flame or a steady beam, with speed, gravity and range, or it hits at once. | documented | layout `proj` DATA |
| `magazine`: Load, fire and reload a magazine | First | An empty magazine is reloaded by itself when there is ammunition. | documented | manual 12; `tweaks/settings-combat-1` C2 |
|  |  | Faults: more rounds than fit, and points charged for a change of weapon. | documented | `original-faults/engine-bugs-tweaks-gameplay` C4, C9 |
| `spread`: Let shots stray by weapon, skill, arms and movement | First | Settings hold a base and a factor for skill, sights, arms, running, walking, crouching and condition. | documented | wiki, Settings |
|  |  | How they are joined. | hypothesis | Fire fifty shots at a wall for each state and measure the circle. |
| `needs`: Make a weapon worse for hands that are too weak or unskilled | First | A weapon has a strength and a skill it asks for, but the original lets everybody hold it. | documented | `tweaks/settings-combat-1` C23; layout `weap` DNAM |
|  |  | Spread grows with each missing point of strength and skill. | hypothesis | Compare the spread one and three points below the need. |
| `wear`: Wear a weapon down with use | First | Above 75 percent condition a weapon does full damage; below, damage falls and it jams more often. | documented | `tweaks/settings-combat-1` C6; manual 12; `tweaks/settings-combat-3` C12 |
| `melee`: Strike, block and strike hard | First | Holding the attack does double damage; a block protects a lot. | documented | manual 12 |
| `thrown`: Throw grenades and lay mines | First | Holding a grenade longer throws it farther. A mine goes off when somebody comes within 100 units, or 160 outside. | documented | `tweaks/settings-combat-2` C7; wiki, Bethsoft Tutorial Non-NPC population (Fallout 3) |
| `ammunition`: Change the kind of ammunition | Later | Kinds change damage, threshold, resistance, spread, wear and fatigue by adding, multiplying or taking away. | documented | layout `amef` DATA; layout `ammo` RCIL; manual 9 |
| `parts`: Attach up to three parts to a weapon | Later | A part fits one weapon and cannot be taken off; it can raise damage, rounds or zoom. | documented | manual 12; layout `weap` WMI1, WMI2, WMI3 |
| `scopes`: Look through a scope or over the sights | Later | A scope zooms in at a set speed and can carry an effect such as night vision. | documented | `tweaks/settings-combat-1` C8, C18; layout `weap` DNAM, EFSD |
| `special_moves`: Use special moves with fists and blades | Later | Some come with skill, some are learned from characters. | documented | manual 12; layout `weap` VATS |
| `casings`: Give the player spent cases for reloading | Later | Firing gives cases to the player; other characters get none. | documented | `tweaks/settings-combat-1` C4; `tweaks/settings-combat-2` C28; layout `ammo` DAT2 |

### gameplay.damage: Damage and death

- **First version:** one path for every hit: body part, threshold, resistance, critical, difficulty, death.
- **Later:** disarming, ash and gore.
- **Needs:** gameplay.weapons, gameplay.effects, animation.reactions.
- **How to test it without game files:** a table of made-up hits with the damage worked out by hand, plus rules that always hold, such as that a better armour never makes a hit worse.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `body_parts`: Let the place of a hit decide the damage | First | Each part of a body has a factor and may be named as a target; the factor does not count for melee. | documented | layout `bptd` BPND; `tweaks/settings-combat-2` C21 |
| `threshold`: Let armour take a fixed amount off each hit | First | The threshold is taken off the damage, but some damage always gets through. | documented | manual 12, 13 |
|  |  | The smallest share that gets through. | hypothesis | Hit a target with thresholds from 0 to 50 with one weapon. |
| `resistances`: Take a percentage off by resistance | First | Damage, fire, poison and radiation have a resistance from 0 to 100; with a resistance to damage below 0 a hit does more. | documented | wiki, Stats List |
| `order`: Work out skill, condition, critical and armour in one fixed order | First | Which step comes first, and where it rounds. | hypothesis | Choose numbers for which each order gives a different result, and read the health lost. |
| `armour_wear`: Protect less with worn armour | First | Condition lowers threshold and resistance, for the player and everybody else. | documented | manual 13; `tweaks/settings-combat-1` C28, C29 |
| `criticals`: Score critical hits | First | A weapon has its own critical damage, a factor for the chance and an effect; the chance of automatic weapons is scaled by their rate of fire. | documented | layout `weap` CRDT; `tweaks/settings-combat-2` C37 |
| `from_hiding`: Hit harder from hiding | First | A hit by an unseen, crouching player is always critical. | documented | manual 17; `tweaks/settings-combat-1` C24, C41 |
| `explosions`: Hurt and push what is near an explosion | First | An explosion has damage, force, radius, radiation and may check for walls. | documented | layout `expl` DATA |
|  |  | Things are pushed away from whoever caused it, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C16 |
|  |  | How damage falls with distance. | hypothesis | Place targets at ten distances. |
| `falls`: Hurt whoever falls too far | First | A setting holds the height from which a fall hurts. | documented | `tweaks/settings-movement` C30 |
| `difficulty`: Change damage and experience with the difficulty | First | Steps from very easy to very hard change what the player deals, takes and earns; damage between others changes too. | documented | manual 24; `tweaks/settings-combat-2` C13 |
| `death`: Let a character die and leave its things | First | Scripts learn of a death about 2 seconds later. Taking a weapon from the dead gives some ammunition. | documented | wiki, OnDeath; `tweaks/settings-combat-2` C32 |
| `disarm`: Shoot a weapon out of a hand | Later | The player is never disarmed, companions are; a crippled arm drops the weapon too. | documented | `tweaks/settings-combat-1` C43, C46; `tweaks/settings-combat-3` C14 |
| `remains`: Burst a body or turn it to ash | Later | Critical energy hits leave ash or goo; parts can burst. | documented | `original-faults/engine-bugs-jip-jg-ttw` C35; `tweaks/settings-combat-2` C20, C31 |

### gameplay.effects: Effects, limbs and sickness

- **First version:** effects that change values for a time or run a script, broken limbs, radiation.
- **Later:** addiction, poison, hiding devices.
- **Needs:** actors_ai.character, gameplay.time.
- **How to test it without game files:** made-up effects with length and size; tests advance the clock and read the values before, during and after, also with two effects of one kind.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `timed_effects`: Change a value for a time | First | Food, chems, object effects and perks use one list of base effects, each with a kind, a value, a size and a length. | documented | layout `mgef` DATA; layout `alch` ENIT; layout `ench` ENIT |
| `worn_effects`: Give effects by what somebody wears or holds | First | Effects sit on clothes or weapons. On other characters they add up at every load, which is a fault. | documented | layout `ench` ENIT; `original-faults/engine-bugs-open` C9 |
| `broken_limbs`: Cripple single limbs | First | Head, body, arms and legs have a condition of 100 each; legs slow, arms and head spoil the aim. | documented | manual 7; wiki, Stats List; wiki, Settings |
| `healing`: Heal health and limbs with items, sleep and doctors | First | A healing item can be used on the whole body or on one limb; a doctor's bag heals several. | documented | manual 7, 16 |
| `radiation`: Grow sick from radiation in steps | First | From 200 on each step of 200 lowers attributes, and 1000 is deadly; places, food and water give it. | documented | manual 7; layout `rads` DATA |
| `addiction`: Grow addicted to a chem, and be cured | Later | Each use raises the chance for that chem, and time lowers it. The effects stop while the chem works; a doctor cures them. | documented | manual 16; layout `alch` ENIT |
| `weapon_poison`: Put poison on a weapon | Later | The game asks before a weapon is poisoned. | documented | `tweaks/settings-menus-2` C24 |
|  |  | One use lasts for one hit. | hypothesis | Poison a blade and strike three targets. |
| `hiding`: Make somebody hard to see with a device | Later | Two kinds of effect: fully unseen, and a share from 0 to 100. | documented | wiki, Stats List; layout `mgef` DATA |
| `scripted_effects`: Run a mod's script as an effect | First | Such a script has blocks for the start, each update and the end, and runs on the target. | documented | `script/language-script-types-and-blocks` C6, C19 |
| `breath`: Drown when the air runs out | Later | A meter shows the air; it is full again right after coming up. | documented | `tweaks/settings-movement` C17, C25 |

### gameplay.vats: Aimed shots in stopped time

- **First version:** stop time, choose a target and a body part, see the chance, queue shots for action points, watch them.
- **Later:** special moves, targets that fly, kill cameras.
- **Needs:** gameplay.weapons, ui_menus for the screen, a camera.
- **How to test it without game files:** targets of boxes at known places; tests compare chance, cost and the order of the shots, and that the same seed gives the same hits.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `enter`: Stop time and look over the targets in view | First | Time stands still while the player looks at targets and at the condition of their parts. | documented | manual 14 |
|  |  | The chances can take up to 2 seconds to appear, which is a fault. | documented | `original-faults/vats-lag` C1, C2 |
| `chance`: Show the chance to hit each part | First | Settings hold factors for skill, spread and distance and a highest chance. | documented | wiki, Settings; `tweaks/settings-combat-3` C11 |
|  |  | The sum. | hypothesis | Read the chance for one target while distance, skill or cover changes. |
| `queue`: Queue attacks for action points | First | Each attack costs points by the weapon; an attack can be taken back. | documented | manual 14; layout `weap` VATS |
|  |  | The cost of a reload is not shown, or charged without ammunition, which are faults. | documented | `tweaks/settings-combat-3` C10; `original-faults/engine-bugs-tweaks-gameplay` C5 |
| `playback`: Watch the queued attacks happen | First | The camera follows the shots; keys end it after the current one. | documented | `tweaks/settings-combat-1` C9 |
| `points_return`: Win action points back with time | First | A setting holds the rate; another one, for running with a weapon, can drive the points below zero, which is a fault. | documented | wiki, Settings; `tweaks/settings-combat-2` C36; `original-faults/engine-bugs-tweaks-gameplay` C3, C25 |
| `special_attacks`: Offer special melee attacks for action points | Later | A weapon can name one, with a skill, a cost and a damage factor; melee and grenades have no single parts. | documented | layout `weap` VATS; manual 14 |
| `flying_targets`: Aim at a grenade in the air | Later | It can be chosen on the PC but the chance is always 0, which is a fault. | documented | `original-faults/engine-bugs-open` C35 |
| `kill_camera`: Show the last kill of a fight in slow motion | Later | The player chooses a moving camera, the own view or none. | documented | manual 24 |

### gameplay.quests: Quests

- **First version:** stages, objectives with targets, results that run scripts, one followed quest.
- **Later:** endings that sum up what the player did.
- **Needs:** scripting.language, ui_menus.pipboy.
- **How to test it without game files:** a made-up quest of a few stages; tests set stages in every order and read objectives, targets and results.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `stages`: Move a quest forward by stages | First | A stage has a number, a script and marks that finish or fail the quest; an old stage counts again only when a mark allows it. | documented | wiki, Quest and Dialogue Tutorial (Fallout 3); layout `qust` INDX, QSDT, DATA |
| `objectives`: Show objectives and point to their targets | First | Objectives have numbers from 0 to 255 and targets in the world. | documented | wiki, Quest and Dialogue Tutorial (Fallout 3); layout `qust` QOBJ, QSTA |
| `start_and_stop`: Start and stop quests | First | A quest starts with the game, by script, or when one of its stages or objectives is set. | documented | wiki, Quest scripts; wiki, Quest and Dialogue Tutorial (Fallout 3) |
|  |  | Finishing a quest does not stop its script. One page asks authors to stop it themselves, the other one says that the mark for finishing does so. | hypothesis | Finish a made-up quest whose script counts, and look whether it goes on. |
| `quest_values`: Keep the values of a quest after it stops | First | Other scripts and conditions can still read and change them. | documented | wiki, Quest scripts; `script/language-script-types-and-blocks` C18 |
| `conditions`: Ask conditions before a quest, line or task counts | First | When two plugins add conditions to one quest or topic, only the last set counts. | documented | `original-faults/engine-bugs-open` C7 |
| `followed_quest`: Follow one quest on the compass and the map | First | A new or finished objective makes its quest the followed one when none is. | documented | `tweaks/settings-dialogue-quests` C4, C9 |
| `rewards`: Give experience, money and items for a quest | First | Scripts give experience, with a message. | documented | `tweaks/settings-hud-1` C5 |
| `endings`: Tell the end of the story by what the player did | Later | Pictures with a voice are chosen by the state of quests, and the game stops after them. | hypothesis | Finish the game with two different sets of choices and list the parts shown. |

### gameplay.dialogue: Talking

- **First version:** greeting, choices by conditions, checks of skill, results that change the game.
- **Later:** talks between characters, limits on repeated lines.
- **Needs:** gameplay.quests, audio_video.voice, ui_menus.talking.
- **How to test it without game files:** made-up topics with short texts; tests ask which line a character says and which choices stand open for a player with given values.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `greeting`: Greet the player and say goodbye | First | Greeting is a topic of its own; a line can end the talk. | documented | wiki, Quest and Dialogue Tutorial (Fallout 3); layout `info` DATA |
| `choices`: Offer what the player may say | First | A line links to the topics that follow; those whose conditions fail are left out. | documented | wiki, Quest and Dialogue Tutorial (Fallout 3); layout `info` TCLT, TCLF, NAME |
| `answers`: Pick the answer of a character by conditions | First | A topic has a priority and its lines an order. | documented | layout `dial` PNAM, INOA, INOM; layout `info` PNAM |
|  |  | The first line in order whose conditions hold is said, unless it is marked as random. | hypothesis | Give a topic four fitting lines and change their order and marks. |
| `skill_checks`: Offer lines that need a skill, a perk or a standing | First | The label shows the player's value and the needed one; a line below it is red and fails without chance, and can be tried again. | documented | manual 19 |
| `results`: Change the game with a line | First | A line can carry scripts that run when it starts and when it ends. | documented | `script/language-script-types-and-blocks` C1, C3; wiki, Quest and Dialogue Tutorial (Fallout 3) |
| `services`: Offer trade, repair, healing and lessons in a talk | First | A character has marks for what it buys, sells and does. | documented | layout `npc_` AIDT |
| `calls`: Call out in a fight, at a theft or when hit | First | Topics have kinds for combat, detection and service; hit and death lines fail or are cut off, which are faults. | documented | layout `dial` DATA; `original-faults/engine-bugs-jip-jg-ttw` C16, C17, C39 |
| `repeats`: Say a line once, once a day or by chance | Later | Marks on a line do this. | documented | layout `info` DATA |
| `among_themselves`: Let characters talk with each other | Later | Scripts lead talks between several characters line by line; a task can allow small talk. | documented | wiki, Three Way Conversation Tutorial; layout `pack` PKDT |
|  |  | The end of a line is not told when the speaker is in another cell, which is a fault. | documented | `original-faults/engine-bugs-open` C1 |
| `faces_speaker`: Turn the camera to the speaker | First | The camera moves in when a talk starts, and the player's weapon is hidden. | documented | `tweaks/settings-dialogue-quests` C11, C15 |

### gameplay.levels: Experience, skills and perks

- **First version:** make a character, earn experience, reach a level, spend points, pick perks.
- **Later:** traits, challenges, books.
- **Needs:** actors_ai.character, ui_menus.character_menus.
- **How to test it without game files:** a table of experience and levels, and made-up perks that change a number; tests check the number with and without the perk.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `new_character`: Make a character at the start of a game | First | Name, sex, face, attributes, tagged skills and traits are chosen on screens of their own. | documented | wiki, MenuMode; `tweaks/settings-misc` C20, C21; `tweaks/settings-menus-3` C37 |
| `experience`: Earn experience for kills, quests, places, locks and talks | First | Kills, places, quests, talks, locks and computers give experience and a message; the difficulty changes the amount for a kill. | documented | `tweaks/settings-hud-1` C5; `tweaks/settings-misc` C22; manual 24 |
|  |  | The amount for a kill follows the level of the one who died. | hypothesis | Kill the same creature at three levels of its own and three of the player, and note the messages. |
| `next_level`: Reach a new level outside of a fight | First | The level comes by itself and gives health and skill points. | documented | manual 11; wiki, Settings |
|  |  | The highest level rises by 5 with each add-on. | documented | `tweaks/settings-misc` C5 |
| `perks`: Pick a perk every second level | First | A perk gives a quest stage, an effect or a rule, with conditions. | documented | manual 11; layout `perk` PRKE |
|  |  | The list hides a third condition, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C14 |
| `perk_rules`: Let perks change what the rules work out | First | A perk names the place in the rules where it counts, a priority and a value. After loading a save it does not reach the weapon in hand, which is a fault. | documented | layout `perk` PRKE, EPFT; `original-faults/engine-bugs-tweaks-gameplay` C22 |
| `traits`: Pick traits that help and hurt | Later | Traits are chosen on a screen of their own. | documented | wiki, MenuMode |
|  |  | Two is the limit. | hypothesis | Try to choose a third. |
| `books`: Raise a skill with a book, or for a while with a magazine | Later | Magazines help for a time. A book is used up at 100 without a gain, which is a fault. | documented | manual 19; `original-faults/engine-bugs-tweaks-gameplay` C23 |
| `challenges`: Reward deeds that are counted | Later | 14 kinds of deed, a number to reach, a repeat and a hidden start. | documented | layout `chal` DATA |
|  |  | Several kinds count wrongly in the original, which are faults. | documented | `original-faults/engine-bugs-tweaks-gameplay` C19-C21; `original-faults/engine-bugs-jip-jg-ttw` C18, C33 |
| `statistics`: Count what the player did | Later | The status screen lists general counts beside level and karma. | documented | manual 8; `tweaks/settings-menus-2` C37 |

### gameplay.reputation: Reputation and karma

- **First version:** fame and infamy with each group, and what it does to people.
- **Later:** titles, karma, places tied to a group.
- **Needs:** actors_ai.factions, gameplay.quests.
- **How to test it without game files:** two made-up groups; commands add good and bad deeds and the test reads the standing and who greets, helps or attacks.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `standing`: Keep good and bad deeds apart for each group | First | Standing with a group has two parts, fame and infamy. | documented | `tweaks/settings-menus-3` C34; layout `repu` DATA; layout `fact` WMI1 |
| `deeds`: Change the standing by script and by crimes | First | Gains and losses show a message; losses also come without a script. | documented | `tweaks/settings-hud-1` C33 |
|  |  | Which deeds change it without a script, and by how much. | hypothesis | Steal from and hit a member of a group and read the values. |
| `reactions`: Let people greet, help or attack by standing | First | Good standing opens talks and help, very bad standing means attack on sight. | documented | manual 17 |
| `titles`: Give the standing a name | Later | The status screen shows a title for each group. | documented | manual 17 |
|  |  | The steps of both parts that lead to each title. | hypothesis | Raise one part in small steps and note where the title changes. |
| `karma`: Keep a karma for good and evil deeds | Later | It has a title and a number, and a message on each change. | documented | manual 8; `tweaks/settings-hud-1` C2; `tweaks/settings-menus-3` C38 |
| `places`: Tie places on the map to a group | Later | Places added by mods do not get this in the original, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C26; `tweaks/settings-hud-2` C1 |

### gameplay.hardcore: Hunger, thirst and sleep

- **First version:** three needs with steps, weight of ammunition, slower healing, a switch.
- **Later:** the reward for a whole game in this mode.
- **Needs:** gameplay.time, gameplay.effects.
- **How to test it without game files:** the clock runs for days in a test; the needs rise by known amounts, and food, water and sleep lower them.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `mode`: Switch the mode on and off while playing | First | The game asks after the character is made; the settings can change it. | documented | manual 11, 24 |
| `needs`: Grow hungry, thirsty and tired | First | Each need has steps with a threshold and an effect. | documented | layout `dehy` DATA; layout `hung` DATA; layout `slpd` DATA |
|  |  | The values can fall far below zero, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C20 |
| `deadly`: Let a need kill, also on the way of a fast travel | First | Fast travel is refused when the player would die on the way. | documented | manual 11 |
| `ammunition_weight`: Give ammunition a weight | First | It has a weight in the data that counts only in this mode. | documented | manual 11; layout `ammo` DAT2; `tweaks/settings-misc` C2 |
| `limb_care`: Heal broken limbs only with a bag or a doctor | First | Sleep and plain healing items do not do it. | documented | manual 11 |
| `slow_healing`: Heal over time instead of at once | First | Healing items work over some seconds and add up. | hypothesis | Use two items at once and read the health every second. |
| `mortal_companions`: Let companions die for good | First | In this mode they lose their protection. | documented | `tweaks/settings-misc` C2 |
| `whole_game`: Remember that the mode was never switched off | Later | The reward needs it on from the first question to the end. | documented | manual 11 |

### gameplay.crafting: Making and repairing things

- **First version:** recipes at benches, repair with a like item, repair for money.
- **Later:** condition of new things, taking ammunition apart.
- **Needs:** gameplay.inventory, ui_menus.item_menus.
- **How to test it without game files:** made-up recipes; tests count what goes in and what comes out, and refuse a recipe with one part missing.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `recipes`: Make things from a recipe | First | A recipe names parts, products, a skill with a level, conditions and a category. | documented | layout `rcpe` DATA, RCIL, RCQY, RCOD |
| `benches`: Use campfires, workbenches and reloading benches | First | Each kind of bench opens the same screen with its own recipes. | documented | `tweaks/settings-world-1` C37; wiki, MenuMode; `original-faults/engine-bugs-tweaks-gameplay` C35 |
|  |  | The bench names the category it shows. | hypothesis | Compare the lists of two benches. |
| `scripts_of_products`: Treat a new thing like one that was picked up | First | In the original its script starts only after it was dropped once, which is a fault. | documented | `original-faults/engine-bugs-open` C4; `original-faults/engine-bugs-jip-jg-ttw` C3 |
| `repair`: Repair a thing with another of its kind | First | The other one is used up. | documented | manual 13 |
|  |  | How far the skill lets a repair go. | hypothesis | Repair with three values of the skill and read the condition. |
| `repair_for_money`: Pay somebody to repair | First | The price goes into the pocket of the one who repairs. | documented | `tweaks/settings-world-2` C11, C25; wiki, MenuMode |
| `new_condition`: Give new things a condition | Later | They start at 80 percent. | documented | `tweaks/settings-world-1` C9 |

### gameplay.trade: Buying and selling

- **First version:** trade with prices by skill, money on both sides, services.
- **Later:** other kinds of money, limits to what a merchant buys.
- **Needs:** gameplay.inventory, gameplay.dialogue, ui_menus.item_menus.
- **How to test it without game files:** a made-up merchant with a price list worked out by hand; no trade makes or loses money or items.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `deal`: Trade things for money and things | First | Things move between two lists; the deal is refused when the player cannot pay, and allowed when the merchant cannot. | documented | manual 20 |
| `prices`: Set prices by skill and condition | First | Settings hold a base and a factor for buying and for selling, and the skill lowers the gap. | documented | manual 13, 20; wiki, Settings; `tweaks/settings-menus-1` C17 |
|  |  | The sum and where it rounds. | hypothesis | Read the price of one thing at five values of the skill and of the condition. |
| `stock`: Refill a merchant's goods and money | First | The goods lie in a container of the merchant and come back on a timer; one add-on breaks it. | documented | `tweaks/settings-world-2` C11; `original-faults/unofficial-patch-nvse` C7 |
| `services`: Pay for healing, cures and lessons | First | Doctors heal health, limbs, radiation and addiction for money. | documented | manual 16; layout `npc_` AIDT |
| `other_money`: Use the money of other groups | Later | Other kinds have a value; casinos use chips. They show up in one list only, which is a fault. | documented | layout `cmny` DATA; manual 21; `original-faults/engine-bugs-tweaks-menus` C1 |
| `what_they_buy`: Let a merchant refuse kinds of goods | Later | The marks exist but the original ignores them. | documented | `tweaks/settings-menus-1` C32; layout `npc_` AIDT |

### gameplay.locks: Locks, computers, pockets and traps

- **First version:** pick a lock, use a key, hack a computer, set off a trap.
- **Later:** force a lock, passwords, picking pockets, disarming.
- **Needs:** gameplay.levels, ui_menus.locks_and_computers.
- **How to test it without game files:** the small games run without a screen: a lock with a known angle and a word list with a fixed seed; tests play them by commands.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `pick_lock`: Pick a lock with pins | First | Five steps ask for a skill of 0, 25, 50, 75 or 100; pins wear and break. | documented | wiki, Bethsoft Tutorial Non-NPC population (Fallout 3); `tweaks/settings-world-1` C13, C34 |
|  |  | How skill and step set the width of the right angle. | hypothesis | Measure it at three skills and two steps. |
| `key`: Open a lock with its key | First | Some locks need a key. With one the lock opens at once, without experience. | documented | `tweaks/settings-world-1` C17, C26; `tweaks/settings-misc` C22 |
| `hack`: Guess the password of a computer | First | The step sits in the kind of computer and asks for a skill; too many wrong guesses lock it. | documented | wiki, Bethsoft Tutorial Non-NPC population (Fallout 3); `tweaks/settings-world-1` C15, C35, C45 |
| `computer_controls`: Open doors and switch turrets from a computer | First | A computer is linked to a door, box or turret and works it by script. | documented | wiki, Bethsoft Tutorial Non-NPC population (Fallout 3) |
| `traps`: Set off a trap by a wire, a plate or a mine | First | A trap is started by the thing linked to it. Mines ignore the group that owns them. | documented | wiki, Bethsoft Tutorial Non-NPC population (Fallout 3) |
| `disarm`: Disarm a trap or a mine | Later | A mine is disarmed without a check of skill. | documented | `tweaks/settings-world-2` C8, C15 |
|  |  | Other traps ask for a skill. | hypothesis | Try three kinds of trap with a skill of 0. |
| `force_lock`: Force a lock at a risk | Later | A failed try breaks the lock for good. | documented | `tweaks/settings-world-1` C23 |
|  |  | The keys for moving stay dead after it, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C40 |
| `passwords`: Open a computer with a password that was found | Later | A computer names the note with its password. | documented | layout `term` PNAM; `tweaks/settings-world-2` C13 |
| `pockets`: Pick a pocket, or put something in | Later | Worn things cannot be taken, and whoever noticed it once is on guard. | documented | `tweaks/settings-world-1` C28, C43; `tweaks/settings-world-2` C6 |
|  |  | A live grenade can be put in, unless ammunition is equipped, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C14 |

### gameplay.travel: Finding places and travelling

- **First version:** discover places, travel fast to them, see where to go.
- **Later:** own marks, borders. The map of the place is `ui_menus.pipboy.local_map`.
- **Needs:** world_streaming, gameplay.time, ui_menus.pipboy.
- **How to test it without game files:** three made-up places on a flat map; tests check what is known after a walk, and time and needs after a jump.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `discover`: Discover a place by coming near | First | The compass shows places near by, open when unknown and full when known. | documented | manual 5 |
|  |  | A found place gives experience and a message. | documented | `tweaks/settings-hud-1` C5, C9 |
| `fast_travel`: Travel at once to a known place | First | It is refused indoors, in the air, near enemies and with too heavy a load. | documented | manual 10; `tweaks/settings-world-1` C1, C19, C21, C22 |
| `travel_time`: Let time and needs pass on the way | First | Fast travel takes game time and raises the needs of hardcore mode. | documented | `tweaks/settings-world-1` C32 |
|  |  | The time follows the distance and the pace of the game clock. | hypothesis | Travel three distances at two paces. |
| `own_mark`: Put a mark on the map | Later | One mark, shown on the compass too. | documented | manual 5, 10 |
| `border`: Keep the player inside the edge of the world | Later | A warning shows and the player cannot go on; a line in a settings file switches it off. | documented | `tweaks/settings-world-1` C44 |

### gameplay.gambling: Casino games

- **First version:** blackjack, with the money of the casino.
- **Later:** slot machines, roulette, the card game Caravan, luck and the limits of a casino.
- **Needs:** gameplay.trade, ui_menus.
- **How to test it without game files:** each game is a set of rules without a screen; with a fixed deck or seed a test plays a whole round by commands, and no round makes money out of nothing.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `blackjack`: Play blackjack | First | Hit, stay, double, split and at some casinos give up; the payout differs per casino. | documented | manual 21; layout `csno` DATA |
| `slots`: Play a slot machine | Later | Bet, spin, and see the list of prizes. | documented | manual 21; layout `csno` DATA |
| `roulette`: Play roulette | Later | Up to ten bets on numbers, groups, colours and halves. | documented | manual 22 |
| `caravan`: Play Caravan with an own deck | Later | Two players, decks of at least 30 cards, three piles each worth 21 to 26. | documented | manual 22, 23; layout `cdck` CARD |
|  |  | A win is paid twice, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C27 |
| `luck`: Let luck change the odds | Later | 5 is neutral, more helps and less hurts. | documented | `tweaks/settings-world-1` C24 |
|  |  | What luck changes in each game. | hypothesis | Play a thousand rounds by script at luck 1, 5 and 10. |
| `house_limits`: Stop a player who won too much | Later | A casino has a limit on winnings, a kind of money and a quest that keeps count; reaching it means a ban. | documented | layout `csno` DATA; `tweaks/settings-world-1` C6, C39 |

## Open questions

- No page was found for the exact sums behind most settings, such as health, damage, spread, prices
  and detection. They have rows marked as a hypothesis. They need the most work and can be measured
  in groups, because one recording of a fight answers several.
- What a character does when its task cannot be done, and in which order tasks are looked at again.
- Which faults do mods depend on? A mod can expect a fault to be there. The spec of each rule
  has to look for that before the fault is left out.

## Pages of the GECK wiki

| Page | Address | Last edit | Saved |
| --- | --- | --- | --- |
| AddPackageAt | <https://geckwiki.com/index.php?title=AddPackageAt> | 26 May 2026, at 00:32. | 2026-11-21 |
| Bethsoft Tutorial NPC population (written for Fallout 3) | <https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population> | 10 January 2024, at 05:08. | 2026-11-21 |
| Bethsoft Tutorial Navmesh (written for Fallout 3) | <https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh> | 24 November 2025, at 19:46. | 2026-11-21 |
| Bethsoft Tutorial Non-NPC population (written for Fallout 3) | <https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Non-NPC_population> | 10 January 2024, at 05:10. | 2026-11-21 |
| List of Fallout 3 Global Variables (written for Fallout 3) | <https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables> | 10 January 2024, at 04:46. | 2026-11-21 |
| MenuMode | <https://geckwiki.com/index.php?title=MenuMode> | 9 January 2024, at 16:28. | 2026-11-21 |
| OnDeath | <https://geckwiki.com/index.php?title=OnDeath> | 30 March 2023, at 18:18. | 2026-11-21 |
| OnPackageChange | <https://geckwiki.com/index.php?title=OnPackageChange> | 30 March 2023, at 18:29. | 2026-11-21 |
| OnPackageDone | <https://geckwiki.com/index.php?title=OnPackageDone> | 30 March 2023, at 18:31. | 2026-11-21 |
| OnPackageStart | <https://geckwiki.com/index.php?title=OnPackageStart> | 30 March 2023, at 18:32. | 2026-11-21 |
| OnReset | <https://geckwiki.com/index.php?title=OnReset> | 30 March 2023, at 18:34. | 2026-11-21 |
| Quest and Dialogue Tutorial (written for Fallout 3) | <https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial> | 9 January 2024, at 17:47. | 2026-11-21 |
| Quest scripts | <https://geckwiki.com/index.php?title=Quest_scripts> | 31 May 2022, at 18:58. | 2026-11-21 |
| SetGameHour | <https://geckwiki.com/index.php?title=SetGameHour> | 3 June 2021, at 16:12. | 2026-11-21 |
| Settings | <https://geckwiki.com/index.php?title=Settings> | 9 January 2024, at 17:00. | 2026-11-21 |
| Stats List | <https://geckwiki.com/index.php?title=Stats_List> | 27 September 2024, at 15:30. | 2026-11-21 |
| TRI Files | <https://geckwiki.com/index.php?title=TRI_Files> | 28 September 2024, at 09:21. | 2026-11-21 |
| Three Way Conversation Tutorial | <https://geckwiki.com/index.php?title=Three_Way_Conversation_Tutorial> | 21 September 2024, at 09:29. | 2026-11-21 |
