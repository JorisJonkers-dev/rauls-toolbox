---
topic: commands-overrides-and-queries
system: knvse
status: draft
---

# kNVSE commands that set overrides, query animations, edit text keys and drive attacks and idles

## Scope

The other seventeen documented commands: SetActorAnimationPath, SetWeaponAnimationPath, CopyAnimationsToForm, GetAnimationsByAnimGroup, GetAnimationAttributes, GetPlayingAnimBySequenceType, GetPlayingAnimSequencePaths, GetActiveAnims, IsAnimPlayingAlt, IsAnimSequencePlaying, AddAnimTextKey, SetAnimTextKeys, AllowAttack, CanFireWeapon, ForceFireWeapon, ForcePlayIdle and ForceStopIdle. Sequence playback commands are in commands-sequences.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, SetActorAnimationPath | https://geckwiki.com/index.php?title=SetActorAnimationPath | 2026-11-21 |
| GECK Wiki, SetWeaponAnimationPath | https://geckwiki.com/index.php?title=SetWeaponAnimationPath | 2026-11-21 |
| GECK Wiki, CopyAnimationsToForm | https://geckwiki.com/index.php?title=CopyAnimationsToForm | 2026-11-21 |
| GECK Wiki, GetAnimationsByAnimGroup | https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup | 2026-11-21 |
| GECK Wiki, GetAnimationAttributes | https://geckwiki.com/index.php?title=GetAnimationAttributes | 2026-11-21 |
| GECK Wiki, GetPlayingAnimBySequenceType | https://geckwiki.com/index.php?title=GetPlayingAnimBySequenceType | 2026-11-21 |
| GECK Wiki, GetPlayingAnimSequencePaths | https://geckwiki.com/index.php?title=GetPlayingAnimSequencePaths | 2026-11-21 |
| GECK Wiki, GetActiveAnims | https://geckwiki.com/index.php?title=GetActiveAnims | 2026-11-21 |
| GECK Wiki, IsAnimPlayingAlt | https://geckwiki.com/index.php?title=IsAnimPlayingAlt | 2026-11-21 |
| GECK Wiki, IsAnimSequencePlaying | https://geckwiki.com/index.php?title=IsAnimSequencePlaying | 2026-11-21 |
| GECK Wiki, AddAnimTextKey | https://geckwiki.com/index.php?title=AddAnimTextKey | 2026-11-21 |
| GECK Wiki, SetAnimTextKeys | https://geckwiki.com/index.php?title=SetAnimTextKeys | 2026-11-21 |
| GECK Wiki, AllowAttack | https://geckwiki.com/index.php?title=AllowAttack | 2026-11-21 |
| GECK Wiki, CanFireWeapon | https://geckwiki.com/index.php?title=CanFireWeapon | 2026-11-21 |
| GECK Wiki, ForceFireWeapon | https://geckwiki.com/index.php?title=ForceFireWeapon | 2026-11-21 |
| GECK Wiki, ForcePlayIdle | https://geckwiki.com/index.php?title=ForcePlayIdle | 2026-11-21 |
| GECK Wiki, ForceStopIdle | https://geckwiki.com/index.php?title=ForceStopIdle | 2026-11-21 |
| Nexus, kNVSE Animation Plugin, documentation tab (carries the changelog) | https://www.nexusmods.com/newvegas/mods/71336?tab=docs | 2026-12-14 |

## Claims

**Overrides set by script**

### C1

- claim: SetActorAnimationPath takes, in order: a first-person flag (0 or 1), an enable flag (0 or 1), a path (string), then optionally a poll flag (0 or 1) and a condition (a user-defined function or an inline function). It returns 1 on success and 0 on failure.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with these five arguments in this order fails to compile.

### C2

- claim: Called on an actor reference, it makes that actor play the file at the path in place of the anim group that the file itself belongs to. With the enable flag 0 it takes that override away again.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After an enabling call the actor still plays the unmodified animation for the file's anim group.

### C3

- claim: The page's examples also call it without a reference, together with a condition that tests the acting actor; the override then applies to all actors that pass the condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without a calling reference fails or affects nobody.

### C4

- claim: The path may name one animation file or a folder that holds animation files; a folder overrides every anim group its files belong to.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A folder path is rejected.

### C5

- claim: The condition is called when the anim group is about to play and the override is used only when it returns true. Inside it the acting actor is the calling reference. With the poll flag 1 it is also called every frame during play, and the override starts or stops in mid-animation when its result changes.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the poll flag 1 an override keeps playing after its condition became false.

### C6

- claim: An inline function given as the condition keeps the values of the variables it captured; version 17 fixed a case where it did not.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/71336?tab=docs (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 17 or later a captured variable reads as 0 inside the condition.

### C7

- claim: Overrides of the same anim group on the same actor stack. When the latest is disabled, the one set before it is in force again.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Disabling the second of two overrides leaves the actor with the unmodified animation.

### C8

- claim: Since version 2.0 an extra argument makes the animation switch at once when it is already playing; no saved page says where that argument stands.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog of version 2.0 mentions no such argument.

### C9

- claim: SetWeaponAnimationPath takes, in order: a weapon base form, a first-person flag (0 or 1), an enable flag (0 or 1) and a path (string). It is not called on a reference. It returns 1 on success and 0 on failure.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with these four arguments in this order fails to compile.

### C10

- claim: It makes every actor that uses that weapon play the file in place of the file's own anim group, and with the enable flag 0 takes that away. Overrides of one anim group on one weapon stack like those on an actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After an enabling call the weapon's anim group plays unmodified.

### C11

- claim: CopyAnimationsToForm takes a source form and a destination form, both of any kind, and copies all of the source's overrides to the destination together with their conditions and other attributes.
- tag: documented
- source: https://geckwiki.com/index.php?title=CopyAnimationsToForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the destination form plays unmodified animations for a group the source overrides.

**Queries**

### C12

- claim: GetAnimationsByAnimGroup is called on an actor reference with one anim group and returns an array of file paths: every file, variants included and overrides taken into account, that could play if that anim group played on the actor now. Paths of higher precedence come first.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For an actor with an override for the group the array lacks the override's path, or lists it after the unmodified file.

### C13

- claim: GetAnimationAttributes has the short form GetAnimAttrs. It takes a sequence path (string) and returns a map from text keys to values.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The two names compile to different opcodes, or the result is not a string-keyed map.

### C14

- claim: Without regard to an actor the map has these keys: accumRootName, animGroupId, sequenceType, keyType, animGroupName, sequenceName, seqWeight, cycleType, frequency, beginKeyTime, endKeyTime, textKeyTimes and textKeyValues.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The map for a valid file lacks one of these keys or spells one differently.

### C15

- claim: Called on an actor that has played the sequence, the map also has: lastTime, weightedLastTime, lastScaledTime, state, offset, startTime, endTime, calculatedTime and multiplier.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The map from a call on such an actor lacks one of these keys.

### C16

- claim: The value of state is 0 for inactive, 1 for playing at full strength, 2 for easing in, 3 for easing out, 4 for the source of a transition, 5 for the destination of a transition, and 6 for the source of a morph.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence that is easing in reports a state other than 2.

### C17

- claim: The value of sequenceType is -1 for none, 0 idle, 1 movement, 2 left arm, 3 left hand, 4 weapon, 5 weapon up, 6 weapon down, 7 special idle.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A movement animation reports a sequenceType other than 1.

### C18

- claim: The value of cycleType is 0 for looping, 1 for reversing, 2 for clamped (plays once and holds).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A looping file reports a cycleType other than 0.

### C19

- claim: The value of keyType is 0 clamped sequence, 1 looping sequence or aim, 2 special idle, 3 equip, 4 unequip, 5 attack, 6 power attack or Pip-Boy, 7 thrown attack, 8 placing a mine, 9 spin attack, 10 looping reload.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An equip animation reports a keyType other than 3.

### C20

- claim: textKeyTimes and textKeyValues hold the sequence's text keys as two lists of equal length, times and names.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationAttributes
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAnimTextKeys (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The two lists differ in length for some file.

### C21

- claim: GetPlayingAnimBySequenceType has the short form GetAnimByType. Called on an actor with a sequence type number from 0 to 7, it returns the same kind of map as GetAnimationAttributes for the sequence playing in that slot, or an empty (null) array when nothing plays there.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayingAnimBySequenceType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a movement animation playing, type 1 returns an empty result.

### C22

- claim: GetPlayingAnimSequencePaths has the short form GetAnimsByType. Called on an actor without arguments, it returns an array of paths indexed by sequence type 0 to 7; a slot where nothing plays holds an empty string.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayingAnimSequencePaths
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array has fewer than eight entries, or skips empty slots.

### C23

- claim: GetActiveAnims is called on an actor with the optional first-person flag and returns an array of the paths of all sequences active on that skeleton; the array is empty when none is.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveAnims
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence started with ActivateAnim is missing from the array while active.

### C24

- claim: IsAnimPlayingAlt is called on an actor with one anim group and returns 1 when exactly that anim group is playing, else 0. The game's own IsAnimPlaying answers yes for any animation in the same sequence-type slot. The command exists since version 24.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsAnimPlayingAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: While a different anim group of the same slot plays, IsAnimPlayingAlt returns 1.

### C25

- claim: IsAnimSequencePlaying is called on an actor with a sequence path and returns whether that sequence is playing there. It equals asking GetAnimationAttributes on the actor and testing that state is not 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsAnimSequencePlaying
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result is 1 while state is 0, or 0 while state is 2.

**Text keys by script**

### C26

- claim: AddAnimTextKey takes a sequence path (string), a time (float) and a key text (string) and adds that text key at that time of the animation. The page gives its result as a float. It exists since version 30 and works only in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddAnimTextKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call GetAnimationAttributes for the path does not list the key at that time.

### C27

- claim: SetAnimTextKeys takes a sequence path (string), an array of times and an array of key texts, and replaces the sequence's text keys with those pairs.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimTextKeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the sequence still has a key that is not in the given arrays.

### C28

- claim: Called before any game is loaded, from the main menu, it changes the animation for every actor that will use it. Once a game has been loaded it needs a calling reference and changes the keys for that actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimTextKeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without a reference after a game was loaded changes the keys for all actors.

### C29

- claim: It does nothing when the calling actor is playing the sequence at that moment.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimTextKeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Keys change in the middle of play.

**Attacks and idles**

### C30

- claim: AllowAttack is called on an actor without arguments and sets that actor's current animation action to none (0), so that an attack, or another action such as a reload, can start although an action animation is still running.
- tag: documented
- source: https://geckwiki.com/index.php?title=AllowAttack
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call GetAnimAction on the actor still reports the running action.

### C31

- claim: CanFireWeapon is called on an actor without arguments and returns 1 when the game would start an attack for that actor if attack were pressed at that instant, else 0. It applies the game's own checks, so it turns to 1 on the frame an allowAttack text key passes in a reload. It works only in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=CanFireWeapon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: During a reload without an allowAttack key the function returns 1.

### C32

- claim: For an NPC it also returns 0 while the NPC's aim animation does not fit its stance, standing against sneaking. It honours the plugin's allowAttack and interruptLoop keys.
- tag: documented
- source: https://geckwiki.com/index.php?title=CanFireWeapon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An NPC with a standing aim animation while sneaking gets 1.

### C33

- claim: With the setting bFireWhileAiming of lStewieAl's Tweaks on, the player may fire while the aim animation is still blending in, except in V.A.T.S. and with two-handed weapons that use the grenade-launcher reload animation; the function returns 1 in those allowed cases as well.
- tag: documented
- source: https://geckwiki.com/index.php?title=CanFireWeapon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that setting on, the function returns 0 for the player while the aim animation blends in with a one-handed pistol.

### C34

- claim: ForceFireWeapon is called on an actor without arguments and makes the actor fire the weapon it has equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceFireWeapon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on an armed actor fires nothing.

### C35

- claim: ForcePlayIdle is called on an actor with an idle animation form and an optional view number, 1 for third person and 2 for first person. It plays the idle at once.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForcePlayIdle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The idle starts only after the actor's current idle ends.

### C36

- claim: Unlike the game's PlayIdle and the extender's PlayIdleEx, it works the same from every kind of script and from the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForcePlayIdle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call from a quest script or the console does nothing.

### C37

- claim: ForceStopIdle is called on an actor with the same optional view number and stops the idle that actor is playing. It too works from every kind of script and from the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceStopIdle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The idle plays on after the call.

### C38

- claim: Since version 42 animations played as idles by other mods' quick-throw features work correctly again with these commands.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog of version 42 names no idle fix.

**Compatibility notes**

### C39

- claim: SetWeaponAnimationPath, CopyAnimationsToForm and ForcePlayIdle take forms as arguments. In this engine a form id is 64 bits wide and a load order may hold more than 255 plugins (ADR 0049); the commands take whatever form the script names and never cut its id.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAnimationPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CopyAnimationsToForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon from a plugin at load-order place 300 cannot be given an override by script.

## Open questions

- The opcode of each command. No saved page states one per command.
- Where the instant-switch argument of SetActorAnimationPath (version 2.0) stands and whether SetWeaponAnimationPath has one.
- Whether SetWeaponAnimationPath accepts a condition like the actor command. Its page shows none.
- What ForceFireWeapon, AllowAttack, ForcePlayIdle and ForceStopIdle return.
- The value types under each key of the attribute map (number, text, or list), beyond what the names imply.
- What GetAnimationAttributes returns for a path that does not exist.
- The commands the changelog names without a reference page: SetFormAnimationPath, GetkNVSESetting, SetkNVSESetting, and the console command kNVSEReset.
