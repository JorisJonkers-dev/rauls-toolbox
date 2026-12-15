---
topic: text-keys
system: knvse
status: draft
---

# The animation text keys kNVSE understands, and the plugin's identity and versions

## Scope

The text keys that kNVSE adds to animation files, as the public pages describe them; how a mod checks for the plugin; and which version added what. The folder model is in animation-folders.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Category:Functions (kNVSE) | https://geckwiki.com/index.php?title=Category:Functions_(kNVSE) | 2026-12-14 |
| Nexus, kNVSE Animation Plugin, documentation tab (carries the description and the changelog) | https://www.nexusmods.com/newvegas/mods/71336?tab=docs | 2026-12-14 |
| Independent Fallout Wiki, Mod:KNVSE Animation Plugin | https://fallout.wiki/wiki/Mod:KNVSE_Animation_Plugin | 2026-11-21 |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | 2026-11-21 |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |
| GECK Wiki, ActivateAnim | https://geckwiki.com/index.php?title=ActivateAnim | 2026-11-21 |
| GECK Wiki, CanFireWeapon | https://geckwiki.com/index.php?title=CanFireWeapon | 2026-11-21 |

## Claims

**Text keys**

### C1

- claim: A text key is a name placed at a time in an animation file. kNVSE reads extra keys beyond the game's own; they may be in the file or be added by the plugin's script commands.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A kNVSE key added by script has no effect where the same key in the file has one.

### C2

- claim: The key interruptLoop makes the anim group AttackLoop end the way AttackLoopIS does, cut off at its end, and lets AttackLoop and AttackLoopIS finish before the aim animations play again.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An AttackLoop file with the key behaves no differently from one without it.

### C3

- claim: The key burstFire lets more than one hit key, and optionally more than one eject key, take effect in one play of an animation.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An attack file with burstFire and three hit keys fires once.

### C4

- claim: The key respectEndKey stops a first-person animation's keys from being tied to those of the third-person animation.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A first-person file with the key still ends when the third-person file's end key passes.

### C5

- claim: The key noBlend switches blending into the animation off. It is meant for first-person files.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with noBlend is still blended into.

### C6

- claim: A key whose text is the word Script, a colon and the editor id of a script calls that script as a user-defined function when the key's time is reached.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The named script does not run when the animation passes the key.

### C7

- claim: The key blendToReloadLoop on a reload-start anim group makes it blend straight into the reload loop instead of through the aim animation first; both files must have different priorities. It exists since version 11.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reload start with the key still passes through the aim animation.

### C8

- claim: A key whose text is soundPath, a colon and a path plays that sound file at the key's time. The path is relative to the data folder and names a .wav file.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No sound plays at the key's time.

### C9

- claim: A key whose text is scriptLine, a colon and script text runs that text as a line of script at the key's time. The two characters %r stand for a line break, so several lines fit one key. It exists since version 12.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line does not run, or %r is taken literally.

### C10

- claim: The key allowAttack in a reload or equip animation lets the player attack from that time on, before the animation ends.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player cannot attack between the key and the animation's end.

### C11

- claim: The key noFix tells kNVSE not to apply its automatic repairs of presumed mistakes to that animation file when it loads.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with noFix is still altered on load.

### C12

- claim: The key allowClampInLocomotion lets an animation that does not loop be registered as a movement animation, which the original game allows only for looping ones.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A non-looping movement override with the key is refused like one without it.

### C13

- claim: Version 40 added further keys that the saved pages only name by purpose: blend curves, loading and unloading ammunition (loadAmmo and unloadAmmo), aim pitch, attaching and detaching meshes (spawn and despawn), anchoring an arm, and open-bolt automatic fire.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog of version 40 names none of these.

### C14

- claim: The keys Blend, BlendIn and BlendOut in a file give its default ease times in frames at 30 per second; the plugin's commands divide them by 30 to get seconds.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with a Blend key of 6 gets a default ease-in other than 0.2 seconds from ActivateAnim.

### C15

- claim: Keys whose text starts with the word morph mark matching points in two animations; time synchronisation between two sequences needs at least one pair of identical morph keys.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two sequences with no common morph key can be time-synchronised.

**Identity**

### C16

- claim: A mod or a player asks for the plugin with the script extender's GetPluginVersion and the name kNVSE; the answer is the plugin's version number, or -1 when it is not loaded.
- tag: documented
- source: https://fallout.wiki/wiki/Mod:KNVSE_Animation_Plugin
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: GetPluginVersion with that name returns -1 although the plugin is loaded.

### C17

- claim: The plugin's public version is a whole number; the saved changelog runs from 2.0 to 47, with early versions written with a trailing .0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A release is numbered with a minor part other than .0.

### C18

- claim: The plugin needs version 6 or later of xNVSE.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mod's page names another least version.

### C19

- claim: The plugin is an add-on to the script extender, not a replacement for it, in spite of the similar name.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin's files replace files of the script extender.

### C20

- claim: The plugin's author owns the opcode range 0x3911 to 0x3960, 80 opcodes.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Opcode_Base
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compiled call of a kNVSE command holds an opcode outside that range.

### C21

- claim: Version 30 added more than 40 script commands at once, version 34 added commands for additive animations, version 37 added event handlers for changes of movement flags, and version 40 added SetFormAnimationPath, CanFireWeapon, GetkNVSESetting and SetkNVSESetting.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog attributes these additions to other versions.

### C22

- claim: The reference page of CanFireWeapon says version 41 added it; the mod's changelog lists it under version 40.
- tag: documented
- source: https://geckwiki.com/index.php?title=CanFireWeapon
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/71336?tab=docs (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Both pages name the same version.

### C23

- claim: The plugin exposes some of its internal functions to other plugins since version 33.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No other plugin can call into it.

### C24

- claim: Version 32 and 33 keep the old, faulty animation-time behaviour for a short list of named mods (B42 Inject, B42 Interact, B42 Loot) that relied on it, and use the corrected one for everything else.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Those mods get the corrected behaviour too.

**Faults of the original program that the plugin fixes, kept apart**

### C25

- claim: In the original game a looping reload (one round at a time) cannot be cancelled.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without kNVSE, pressing attack during a looping reload of a lever-action rifle stops the reload.

### C26

- claim: In the original game, putting away a weapon that reloads one round at a time in the middle of its reload throws the player forward in the direction of movement; the same velocity fault can be triggered across saving and loading.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without kNVSE, holstering such a weapon mid-reload while moving leaves the player's speed unchanged.

### C27

- claim: In the original game a first-person animation can play twice when the speed multiplier is high enough, for example at high agility.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without kNVSE, a first-person reload at a high speed multiplier plays once.

### C28

- claim: In the original game the player cannot move diagonally while an idle animation plays.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without kNVSE, diagonal movement during an idle works.

### C29

- claim: In the original game an NPC that runs into a power attack stands still for the first part of its lunge; fast melee weapons show it most. Version 45 changes this.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without kNVSE, the NPC keeps moving through the start of the lunge.

## Open questions

- The full list of text keys with their exact spelling and arguments. The category page lists eleven; version 8.0 and version 30 each added more that no saved page spells out.
- Whether key names are matched without regard to case.
- What the automatic repairs are that noFix switches off.
- The names and payloads of the movement-flag event handlers of version 37, and the commands SetFormAnimationPath, GetkNVSESetting and SetkNVSESetting: no saved page documents them.
- The settings of the in-game page (for example Blend Smoothing) and where they are stored. No saved page names a file or keys.
- Which of the "over 40" commands of version 30 are public. The category page documents 29 commands in total.
