---
topic: xnvse-actors
system: script
status: draft
---

# xNVSE script functions: actor appearance, body values, packages and animation lists

## Scope

The functions of the script extender that read and change what an actor's base form holds: race, class, eyes, hair, height and weight, the list of AI packages and the fields of a package, and the list of animations. Actor flags are in xnvse-bits; faction membership is in xnvse-factions-perks-quests.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetRace | https://geckwiki.com/index.php?title=GetRace | 2026-11-21 |
| GECK Wiki, GetClass | https://geckwiki.com/index.php?title=GetClass | 2026-11-21 |
| GECK Wiki, GetAgeClass | https://geckwiki.com/index.php?title=GetAgeClass | 2026-11-21 |
| GECK Wiki, GetNPCHeight | https://geckwiki.com/index.php?title=GetNPCHeight | 2026-11-21 |
| GECK Wiki, SetNPCHeight | https://geckwiki.com/index.php?title=SetNPCHeight | 2026-11-21 |
| GECK Wiki, GetNPCWeight | https://geckwiki.com/index.php?title=GetNPCWeight | 2026-11-21 |
| GECK Wiki, SetNPCWeight | https://geckwiki.com/index.php?title=SetNPCWeight | 2026-11-21 |
| GECK Wiki, IsPlayerSwimming | https://geckwiki.com/index.php?title=IsPlayerSwimming | 2026-11-21 |
| GECK Wiki, GetEyes | https://geckwiki.com/index.php?title=GetEyes | 2026-11-21 |
| GECK Wiki, GetHair | https://geckwiki.com/index.php?title=GetHair | 2026-11-21 |
| GECK Wiki, SetEyes | https://geckwiki.com/index.php?title=SetEyes | 2026-11-21 |
| GECK Wiki, SetHair | https://geckwiki.com/index.php?title=SetHair | 2026-11-21 |
| GECK Wiki, GetHairLength | https://geckwiki.com/index.php?title=GetHairLength | 2026-11-21 |
| GECK Wiki, SetHairLength | https://geckwiki.com/index.php?title=SetHairLength | 2026-11-21 |
| GECK Wiki, GetHairColor | https://geckwiki.com/index.php?title=GetHairColor | 2026-11-21 |
| GECK Wiki, SetHairColor | https://geckwiki.com/index.php?title=SetHairColor | 2026-11-21 |
| GECK Wiki, Update3D | https://geckwiki.com/index.php?title=Update3D | 2026-11-21 |
| GECK Wiki, GetPackageCount | https://geckwiki.com/index.php?title=GetPackageCount | 2026-11-21 |
| GECK Wiki, GetNthPackage | https://geckwiki.com/index.php?title=GetNthPackage | 2026-11-21 |
| GECK Wiki, SetNthPackage | https://geckwiki.com/index.php?title=SetNthPackage | 2026-11-21 |
| GECK Wiki, AddPackageAt | https://geckwiki.com/index.php?title=AddPackageAt | 2026-11-21 |
| GECK Wiki, RemovePackageAt | https://geckwiki.com/index.php?title=RemovePackageAt | 2026-11-21 |
| GECK Wiki, RemoveAllPackages | https://geckwiki.com/index.php?title=RemoveAllPackages | 2026-11-21 |
| GECK Wiki, GetCurrentPackage | https://geckwiki.com/index.php?title=GetCurrentPackage | 2026-11-21 |
| GECK Wiki, GetPackageLocation | https://geckwiki.com/index.php?title=GetPackageLocation | 2026-11-21 |
| GECK Wiki, SetPackageLocationReference | https://geckwiki.com/index.php?title=SetPackageLocationReference | 2026-11-21 |
| GECK Wiki, GetPackageLocationRadius | https://geckwiki.com/index.php?title=GetPackageLocationRadius | 2026-11-21 |
| GECK Wiki, SetPackageLocationRadius | https://geckwiki.com/index.php?title=SetPackageLocationRadius | 2026-11-21 |
| GECK Wiki, GetPackageTargetDistance | https://geckwiki.com/index.php?title=GetPackageTargetDistance | 2026-11-21 |
| GECK Wiki, SetPackageTargetDistance | https://geckwiki.com/index.php?title=SetPackageTargetDistance | 2026-11-21 |
| GECK Wiki, SetPackageTargetReference | https://geckwiki.com/index.php?title=SetPackageTargetReference | 2026-11-21 |
| GECK Wiki, GetDialogueTarget | https://geckwiki.com/index.php?title=GetDialogueTarget | 2026-11-21 |
| GECK Wiki, GetDialogueSpeaker | https://geckwiki.com/index.php?title=GetDialogueSpeaker | 2026-11-21 |
| GECK Wiki, GetDialogueSubject | https://geckwiki.com/index.php?title=GetDialogueSubject | 2026-11-21 |
| GECK Wiki, AddAnimation | https://geckwiki.com/index.php?title=AddAnimation | 2026-11-21 |
| GECK Wiki, DelAnimation | https://geckwiki.com/index.php?title=DelAnimation | 2026-11-21 |
| GECK Wiki, DelAnimations | https://geckwiki.com/index.php?title=DelAnimations | 2026-11-21 |
| GECK Wiki, GetNthAnimation | https://geckwiki.com/index.php?title=GetNthAnimation | 2026-11-21 |

## Claims

**Race, class, age and body**

### C1

- claim: `GetRace` takes an optional character form and may be called on an actor. It returns the actor's race as a form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRace
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a reference and the call with that reference's base form return different races.

### C2

- claim: `GetClass` takes an optional character form and may be called on an actor. It returns the actor's class as a form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetClass
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the race.

### C3

- claim: `GetAgeClass` takes an optional actor reference and may be called on a reference. It returns an integer for the character's age group: -1 undefined, 0 child, 1 the default, 2 old, 3 the oldest group. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAgeClass
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a child character returns a number other than 0.

### C4

- claim: `GetNPCHeight` returns the height value of a character as a float; `SetNPCHeight` takes NewHeight (float) and sets it. Both take an optional character form as last argument and may be called on an actor instead. The setter's page gives a float as result without saying what it holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNPCHeight
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNPCHeight (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetNPCHeight 1.1` the getter returns another number.

### C5

- claim: `GetNPCWeight` returns the weight value of a character as a float; `SetNPCWeight` takes NewWeight (float) and sets it, returning nothing. Both take an optional character form and may be called on an actor. The pages doubt that the base game uses this value at all.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNPCWeight
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNPCWeight (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetNPCWeight 50` the getter returns another number.

### C6

- claim: `IsPlayerSwimming` takes nothing and returns 1 while the player swims, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPlayerSwimming
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 0 while the player is under water and moving.

**Eyes and hair**

### C7

- claim: `GetEyes` returns the eyes form of a character and `GetHair` the hair form. Both come from the Fallout 3 script extender, where they were called on a character reference; under the New Vegas extender they also accept a character base form as argument, with no calling reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEyes
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHair (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a base form as argument fails to compile under the New Vegas extender.

### C8

- claim: `GetEyes` returns only the eyes that the character's own record names. When the record names none and the game falls back on the race's default eyes, the function does not return those.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEyes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a character whose record names no eyes the call returns the race's default eyes.

### C9

- claim: `SetEyes` takes Eyes (base form), is called on a character reference or given a base form, and returns 1 on success and 0 otherwise. Set on a reference, the change lands on the base form and so on every reference of it. It shows only after the actor's 3D is rebuilt.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEyes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second reference of the same base form keeps its old eyes after its 3D is rebuilt.

### C10

- claim: `SetHair` takes NewHair (form) and an optional character base form, and may be called on a character. It sets the hair style and returns 1 on success, 0 otherwise. The change shows after the actor's 3D is rebuilt. By a note carried over from the Oblivion extender, the change is made to the base actor and is not saved, except for the player, where it may not show until a load.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetHair
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 and the hair is unchanged after the 3D is rebuilt.

### C11

- claim: `GetHairLength` returns the hair length value of a character as a float. `SetHairLength` takes HairLength (float) and an optional character base form, and returns nothing. A reference passed to either stands for its base form. The page of the setter says the base game seems not to use the value. Both come from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHairLength
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetHairLength (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetHairLength 0.5` the getter returns another number.

### C12

- claim: `GetHairColor` takes ColorCode (integer) and an optional character form, and may be called on an actor. With code 1, 2 or 3 it returns the red, green or blue part of the hair colour, each 0 to 255. With code 0 it returns all three packed in one number: blue in the highest byte, green in the middle, red in the lowest, so the number is blue times 65536 plus green times 256 plus red.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHairColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For hair of pure red, code 0 returns 16711680 instead of 255.

### C13

- claim: `SetHairColor` takes NewRGB (integer) and an optional character form, and may be called on an actor. The number is packed as `GetHairColor` with code 0 returns it, blue highest. It returns nothing, and the change shows after the actor's 3D is rebuilt.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetHairColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call with 255 the red part reads 0.

### C14

- claim: `Update3D` is called on a reference, takes nothing and rebuilds what the reference looks like, so that changes to its models and textures show. It does not work on the player. On a character it also makes the actor go through its inventory again. The page marks it as outdated in favour of a function of another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=Update3D
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a hair change and the call, a character in view still shows the old hair.

### C15

- claim: Called over and over, for example every frame from an object script, `Update3D` can leave the object invisible in the original.
- tag: documented
- source: https://geckwiki.com/index.php?title=Update3D
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object on which the function runs every frame for ten seconds stays visible in the original.
- engine: do not reproduce: the fixed behaviour is the target

**The package list of an actor**

### C16

- claim: `GetPackageCount` is called on an actor and returns how many AI packages the actor's base form lists. Its page shows no arguments. Before version 6.2.5 the number echoed in the console was always 0 while the value returned to a script was right.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPackageCount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script reads 0 for an actor with three packages.

### C17

- claim: `GetNthPackage` returns the package at a given place of the base form's package list; `SetNthPackage` puts a package at a place and returns it. Their pages show the name only, on an actor reference, and no argument list: order and types of the arguments are not documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthPackage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNthPackage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference page or a compiled script gives the argument lists.

### C18

- claim: `AddPackageAt` is called on an actor and takes package (base form), index (integer) and an optional actor. It inserts the package at that place of the package list and returns the place. Index -1 means the end of the list. Nothing is overwritten: the package that was at the place and all after it move up by one. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddPackageAt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After adding at place 0, the package that was first is gone.

### C19

- claim: `RemovePackageAt` is called on an actor and takes index (integer) and an optional actor. It removes the package at that place; index -1 means the last. The packages after it move down, and the function returns the package that now stands at the place.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemovePackageAt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns the package it removed.

### C20

- claim: `RemoveAllPackages` is called on an actor and removes every package from its list. The actor's packages can be brought back by making the game evaluate or reset the actor's AI.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveAllPackages
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The count is above 0 right after the call.

### C21

- claim: `GetCurrentPackage` takes an optional actor reference and may be called on an actor. It returns the package the actor is running now.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentPackage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the first package of the list while the actor runs another.

**Fields of a package**

### C22

- claim: `GetPackageLocation`, also `GetPackageLocationReference`, takes a package and returns the reference of the package's start location.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPackageLocation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Both names do not compile to the same function.

### C23

- claim: `SetPackageLocationReference` takes package (form) and target (reference) and sets the reference of the package's location. Its syntax line shows a calling reference without saying what it is for.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPackageLocationReference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetPackageLocation` returns another reference.

### C24

- claim: `GetPackageLocationRadius` takes a package and returns the radius of its start location as a float. `SetPackageLocationRadius` takes package and radius (float), in that order, and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPackageLocationRadius
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPackageLocationRadius (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting 512 the getter returns another number.

### C25

- claim: `GetPackageTargetDistance`, also `GetPackageTargetCount`, takes a package and returns an integer that is a distance or a count, by the kind of target the package has. `SetPackageTargetDistance`, also `SetPackageTargetCount`, takes package and value (integer) and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPackageTargetDistance
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPackageTargetDistance (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting 3 the getter returns another number.

### C26

- claim: `SetPackageTargetReference` takes package (form) and an optional target (reference) and makes that reference the package's target. Without the target the reference the call is made on becomes the target.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPackageTargetReference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a reference with no target argument, the package's target is unchanged.

### C27

- claim: `GetDialogueTarget`, short form `GDT`, is called on an actor and returns the character the actor is talking to, which is the target of the actor's dialogue package.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDialogueTarget
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: During a conversation with the player the call on the other party returns 0.

### C28

- claim: `GetDialogueSpeaker`, short form `GDK`, is called on an actor and returns the character who is speaking at the moment in the actor's conversation. `GetDialogueSubject`, short form `GDS`, returns the character who began that conversation. Both list one argument, an actor reference, that the functions ignore. Both are filed as condition functions, where a returned form is of little use.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDialogueSpeaker
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDialogueSubject (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The speaker returned while the other party talks is the calling actor.

**The animation list of a base actor**

### C29

- claim: A base form of a character or creature has a list of animations by name. `AddAnimation` takes animName (string) and an optional base actor and adds a name. `DelAnimation` takes the same and removes one name. `DelAnimations` takes only the optional base actor and empties the list. `GetNthAnimation` takes index (integer) and the optional base actor and returns the name at that place as a string. The last three may be called on an actor reference. The reference marks all four pages as incomplete.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddAnimation
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DelAnimation (saved 2026-11-21), https://geckwiki.com/index.php?title=DelAnimations (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthAnimation (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After adding a name to an empty list, `GetNthAnimation 0` returns another string.

### C30

- claim: `AddAnimation` works in scripts only, not as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddAnimation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The editor offers it in a condition list.

## Open questions

- The argument lists of `GetNthPackage` and `SetNthPackage`.
- Whether package list changes are stored in the save, and whether they act on the base form for all references.
- Whether changing a package's fields changes the package form for every actor that uses it.
- What the animation names of the animation list are relative to, and when a changed list takes effect.
- Whether a call of `SetEyes` on the player is saved.
- The opcodes of these functions. The reference pages state none.
