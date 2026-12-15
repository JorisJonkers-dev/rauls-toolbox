---
topic: animation-folders
system: knvse
status: draft
---

# The animation override folders and JSON files of kNVSE

## Scope

How animation files on disk replace the animation an anim group would play, per weapon, actor, race, creature or form list: the folder layout, the JSON files, conditions, variants, the context folders, precedence, and archives. Text keys are in text-keys; the script commands that set overrides at run time are in commands-overrides-and-queries.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, kNVSE Animation Plugin, documentation tab (carries the description and the changelog) | https://www.nexusmods.com/newvegas/mods/71336?tab=docs | 2026-12-14 |
| GECK Wiki, Packing Assets in BSA Tutorial | https://geckwiki.com/index.php?title=Packing_Assets_in_BSA_Tutorial | 2026-12-14 |
| GECK Wiki, GetAnimationsByAnimGroup | https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup | 2026-11-21 |

## Claims

**What an override is**

### C1

- claim: In the original game every weapon and actor picks its animations from a fixed set of slots called anim groups, and a mod cannot add a slot. kNVSE lets a file replace what one anim group plays for one weapon or one actor without changing it for others.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With kNVSE and an override for one weapon, another weapon that shares the anim group plays the replacement too.

### C2

- claim: Which anim group a file replaces is decided by the animation file itself, the same way the game decides it for its own files; the file's place in the override folders only decides for whom.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Moving an override file to another folder changes which anim group it replaces.

### C3

- claim: Overrides can be given in three ways that end in the same model: folders named after plugin and form, JSON files, and script commands.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of the three ways produces overrides that the other two cannot express for a single form without a condition.

**The folder layout**

### C4

- claim: The root of all file-based overrides is the folder AnimGroupOverride inside the Meshes folder of the game's data.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Animation files placed by the rules below under another root are picked up.

### C5

- claim: A folder directly under the root that is named exactly like a plugin file, with its extension (for example a name ending in .esp or .esm), holds overrides for forms of that plugin.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A folder named after a plugin without the extension works the same.

### C6

- claim: Inside a plugin folder, a folder named with a form's id in hexadecimal, without the load-order byte and without leading zeros in the documented examples, holds the overrides for that one form.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Files under a form folder named 8ED0B inside the folder of the game's master file do not change the animations of the form with local id 0x08ED0B.

### C7

- claim: Inside a form folder the animation files (extension .kf) sit in a folder for third person and a folder for first person. The saved page names them with a leading underscore in its prose (the male folder and the first-person folder of the game's own animation tree) and without it in its examples; the prose form is taken as right, because the conversion of the saved page drops such underscores.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Overrides load from folders named without the leading underscore and not from those with it.

### C8

- claim: First-person files only apply to the player's first-person skeleton; third-person files apply to actors and to the player in third person.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file in the first-person folder changes what an NPC plays.

### C9

- claim: A third-person or first-person folder placed directly in a plugin folder, without a form folder in between, applies to every weapon and actor form of that plugin, except forms that have a form folder of their own.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with its own form folder still plays the plugin-wide file for an anim group that its form folder does not cover.

### C10

- claim: The form named by a form folder may be a weapon, an actor (the page speaks of a single actor reference as well as of actor forms), a race, a creature, or a form list.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form folder named after a race form has no effect on actors of that race.

### C11

- claim: A form folder named after a form list applies its files to every weapon or actor form in that list.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Only the first entry of the list gets the override.

### C12

- claim: The player is addressed as form 14 of the game's master file.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Files under the form folder 14 of the master file's folder do not change the player's third-person animations.

### C13

- claim: Since version 5.0 an override also reaches references that are members of a form list.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference inside a named form list keeps the unmodified animation in version 5.0 or later.

**JSON files**

### C14

- claim: A file with the extension .json placed directly in the root folder assigns a folder of animations to forms without the folder being named after them. The file's own name is free but has to be unique.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A JSON file in a sub-folder of the root is read, or two files of the same name in two mods both apply.

### C15

- claim: The file holds an array of objects. Each object has the text fields mod (a plugin file name), form (a hexadecimal form id without the load-order byte) and folder (the name of a folder under the root that holds the first-person and third-person folders).
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object with these three fields does not make the named form use the named folder.

### C16

- claim: The form field may be one text or an array of texts, to name several forms of the same plugin at once.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array in the form field is rejected or only its first entry is used.

### C17

- claim: An object that leaves out both mod and form applies its folder to every form in the game.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object with only a folder field has no effect.

### C18

- claim: Since version 2.0 the JSON form may name any of the form kinds that folders support, not only weapons and actors.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A JSON object naming a race form is ignored in version 2.0 or later.

### C19

- claim: An optional field condition holds one line of script that is evaluated as true or false. The override is used only when it is true.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An override whose condition evaluates to 0 still plays.

### C20

- claim: The condition runs with the actor that is about to play the animation as its calling reference, so actor functions without an explicit reference ask about that actor.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A condition that asks for an actor value without naming a reference reads the player's value while an NPC plays the animation.

### C21

- claim: By default a condition is evaluated once, at the moment the anim group is about to play. With the optional field pollCondition set to true it is evaluated every frame while the override plays, and the override stops as soon as it becomes false.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With pollCondition true, the override keeps playing to its end after the condition turned false.

### C22

- claim: Because a polled condition runs every frame, a condition may have side effects on purpose; the documented example drains an actor value while a key is held.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Side effects of a polled condition happen only once per play.

### C23

- claim: Since version 12, when several conditional overrides exist for the same anim group they are tried as a stack and the first whose condition holds is used; before that only the first was tried.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With two conditional overrides of which only the second is true, version 12 or later plays the unmodified animation.

### C24

- claim: Since version 12 a JSON override and a folder override for the same form and anim group replace one another by precedence; before that the JSON one was wrongly added as a variant.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 12 or later the two alternate at random.

### C25

- claim: Since version 40 a polled condition no longer restarts the animation every frame and no longer replays attacks and reloads.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 40 or later an attack with a polled true condition fires more than once per press.

**Variants**

### C26

- claim: Several files for the same anim group in the same folder are variants. They are told apart by an underscore and extra letters added to the file name after the anim group's usual name.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two such files in one folder make only one of them ever play.

### C27

- claim: By default one variant is picked at random each time the anim group plays.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Variants play in a fixed order without the order suffix.

### C28

- claim: Variants whose file names end in an underscore, the word order, an underscore and a number play in ascending number order instead of at random. This exists since version 2.0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Files ending in the order suffix are picked at random.

### C29

- claim: The set of files that could play for an anim group on an actor is ordered by precedence, and a condition may skip an entry of higher precedence in favour of a lower one.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The first path GetAnimationsByAnimGroup returns always plays, whatever the conditions.

**Context folders**

### C30

- claim: Inside a weapon's first-person or third-person folder, files in a folder named Mod1, Mod2 or Mod3 apply only while the weapon has the weapon mod of that slot attached.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Files in the Mod1 folder play for a weapon without that mod.

### C31

- claim: Inside an actor's folder, files in a folder named Male or Female apply only to actors of that sex.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Files in the Female folder play for a male actor.

### C32

- claim: Inside an actor's folder, files in a folder named Hurt apply only while the actor's legs are crippled.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Files in the Hurt folder play for an actor with healthy legs.

### C33

- claim: Files in a folder named Human apply only to human actors, not to creatures.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature plays a file from a Human folder.

### C34

- claim: Since version 2.0 the game's own special-state animations of actors (sneaking, swimming, power armour and the like) can be overridden per actor too.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sneak-forward override for one actor is ignored in version 2.0 or later.

### C35

- claim: Since version 4.0 race folders work as documented; since version 12 an override may also target animations the original game did not ship, such as hand-grip-specific ones.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file for a hand-grip-specific anim group that the game has no file for is ignored in version 12 or later.

### C36

- claim: Since version 40 optional start and stop animations for walking, running and aiming down sights are taken from files whose names end in an underscore and the word start or stop.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Such files are treated as ordinary variants in version 40 or later.

**Precedence**

### C37

- claim: A form folder wins over the plugin-wide folders of its plugin.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With both present for the same anim group, the plugin-wide file plays for that form.

### C38

- claim: Since version 40, files that lie directly in a folder under the root win over files in that folder's sub-folders.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 40 or later a file in a sub-folder plays although a file for the same anim group lies directly in the parent.

### C39

- claim: An override set for a reference or a weapon by script stacks on what was there: when it is switched off, the override below it is in force again.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Switching a script override off leaves the form with the game's unmodified animation although a folder override exists.

**Loading**

### C40

- claim: Since version 30 override files are also found inside the game's packed archives, not only as loose files.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 30 or later an override file that exists only inside an archive is never used.

### C41

- claim: A community packing guide still tells authors to keep animation files of kNVSE mods out of archives. It does not name a version; it is read here as advice from before version 30 or as caution about older installs.
- tag: documented
- source: https://geckwiki.com/index.php?title=Packing_Assets_in_BSA_Tutorial
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With version 30 or later, override files packed in an archive fail in a way loose files do not.

### C42

- claim: The plugin has, since version 40, an in-game settings page from which the player can reload the override files and choose which animation mods apply to each weapon and actor; a console command named kNVSEReset reloads the files too.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Neither the menu entry nor the command causes changed files on disk to take effect without a restart.

## Open questions

- The exact names of the two view folders (with or without the leading underscore). The plugin's own documentation site settles it; see the wanted list of the rebuild file.
- Whether form ids in folder names and JSON may carry leading zeros or lower-case digits, and whether plugin folder names are matched without regard to case.
- The order of precedence between a JSON override, a form folder, a plugin-wide folder, a race folder, a form-list folder and a global JSON entry when several match one actor and anim group.
- How an override for a weapon and an override for the actor holding it combine for a weapon anim group.
- What the condition line may hold: the docs show plain script expressions with the extender's operators. Whether it is compiled once or per evaluation does not matter to mods.
- Which further JSON fields the newer versions accept. The changelog of version 40 points to a documentation site that is not in the archive.
