---
topic: option-traits
system: mcm
status: draft
---

# Option kinds, option traits, lists and scales of the Mod Configuration Menu

## Scope

The data model of one MCM page as a menu script sees it: the option tiles and their traits, the ten option kinds, the list for choice options, and the scale for number options. Registration and the signal traits are in menu-protocol.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| MCM Guide v6, the modder's guide shipped as a file | https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 | 2026-12-14 |
| Nexus, The Mod Configuration Menu, changelog | https://www.nexusmods.com/newvegas/mods/42507?tab=logs | 2026-11-21 |

## Claims

**The options panel**

### C1

- claim: The options of a page are the children of MCM_Options, named Option followed by a number. The guide's numbering runs from Option1 to Option50.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A page can show an Option51.

### C2

- claim: Option number N can be addressed as child N of MCM_Options, so StartMenu/MCM/*:1/*:2 is Option2.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The positional path and the path by name reach different tiles.

### C3

- claim: The trait _columns on MCM_Options is 1 or 2. With 1, options are stacked in one list over the whole width, lowest number on top. With 2, odd-numbered options fill the left half and even-numbered options the right half.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With _columns at 2, Option2 is drawn below Option1 instead of beside it.

### C4

- claim: A script writes all option traits again each time _Reset is raised; the order in which it writes the traits of one option does not matter.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Writing _type after _value gives a different display than the other order.

### C5

- claim: Option traits fall back to their defaults between redraws, so an option that the script does not enable again is hidden.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An option enabled on one page is still visible on the next page that does not mention it.

**Traits of one option**

### C6

- claim: _enable is 0 for hidden, 1 for shown and usable, 2 for shown but not usable. Its default is 0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An option with _enable 2 reacts to a click.

### C7

- claim: _title is the option's name as shown.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to _title does not show as the option's label.

### C8

- claim: _type selects the option kind. Its values are 0, 1, 2, 2.5, 3, 4, 5, 6, 7, 8 and 9.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another _type value produces a further kind of option.

### C9

- claim: _value is the option's current number. It is not used by kinds 2.5 and 3, whose display is written as text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 4 option shows On although _value is 0.

### C10

- claim: The text shown as an option's value is the trait string of the first child of the option's child named value; that child is named text. Kinds 1, 2.5, 3, 7 and 8 are shown by writing this text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to Option1/value/text/string does not show beside Option1.

### C11

- claim: _prefix is a text placed in front of the value. Its default is empty.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A _prefix text shows behind the value.

### C12

- claim: _suffix is 0 or 1 and switches a text behind the value on; _suffixText is that text. _suffix defaults to 0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: _suffixText shows while _suffix is 0.

### C13

- claim: Prefix and suffix work with every option kind.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A suffix on a type 5 option is ignored.

### C14

- claim: _textOn and _textOff are the two texts of a type 6 option, shown for the values 1 and 0. Both have to be set.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 6 option with only _textOn set shows a sensible text for 0.

### C15

- claim: _indent moves the option's name to the right by the given amount, which may have a fraction. Its default is 0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: _indent 1.5 leaves the name where it was.

### C16

- claim: _highlight is 1 for a glowing background under the pointer and 0 for none. Its default is 1.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An option with _highlight 0 still glows under the pointer.

### C17

- claim: _altFont picks a font by number from 1 to 8 for the option in place of the usual one. Its default is 0, meaning the usual font.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: _altFont 6 does not change the option's font.

### C18

- claim: _brightness is 0 to 255 and dims the option's text. Its default is 255.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: _brightness 100 leaves the text as bright as 255.

### C19

- claim: _RGB is the option's colour when the pointer is elsewhere, written as one number of nine decimal digits: three each for red, green and blue, each 0 to 255 with leading zeros. Its default is 255182066.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value 060150225 does not give red 60, green 150, blue 225.

### C20

- claim: _RGBAlt is the colour under the pointer in the same nine-digit form. Its default is 255255255.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value 255000000 does not turn the hovered option red.

**The option kinds**

### C21

- claim: Kind 0 shows only the name; it has no value.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 0 option shows a value.

### C22

- claim: Kind 1 is a choice. Its value shows as text. Picking it opens the list, and the player picks one entry. Its values are the whole numbers 1 to 10.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 1 option returns 0 or 11 in _Value.

### C23

- claim: A variable with another range than 1 to 10 is mapped by the script: it adds an offset before writing _Value for the list and removes it from the _Value that comes back.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: MCM offers a trait that shifts the list's numbering.

### C24

- claim: Kind 2 is a whole number. Picking it opens the scale; the result lies between the scale's least and greatest value.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 2 option opens no scale.

### C25

- claim: Kind 2.5 is a number with a fraction, edited with the same scale. The script writes its display text itself, with as many decimals as it wants.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 2.5 option shows the content of _value.

### C26

- claim: Kind 3 is a key or mouse button. Picking it makes MCM ask for a press; the result in _Value is the DirectX scan code of the control. The script writes the display text from the code with the key-name format specifier.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 3 option returns something other than a DirectX scan code.

### C27

- claim: Kind 4 is a switch shown as the words for on and off. Its value is 0 or 1 and picking it flips the value.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Picking a type 4 option opens a window instead of flipping.

### C28

- claim: Kind 5 is the same switch drawn as a small box with a tick. It differs from kind 4 only in looks.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 5 option behaves differently from type 4 apart from its drawing.

### C29

- claim: Kind 6 is the same switch drawn with the script's own two texts.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 6 option shows the standard words.

### C30

- claim: Kind 7 is a fixed text that the player cannot change.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Picking a type 7 option raises a signal.

### C31

- claim: Kind 8 holds two or three numbers, shown as one text that the script writes, and edited with a scale window that has one scale per number.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 8 option opens the single scale.

### C32

- claim: Kind 9 is a colour: three numbers for red, green and blue from 0 to 255, shown as a filled rectangle of that colour and edited with three scales.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 9 option lets a channel go above 255.

### C33

- claim: A kind 9 option gets its three numbers in the option traits _value1, _value2 and _value3.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Writing the three traits does not change the rectangle's colour.

**The list of a choice option**

### C34

- claim: The list is the child MCM_List. Its trait _title is the heading shown above the entries.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to MCM_List/_title does not show above the list.

### C35

- claim: The entries are children named Item followed by a number, 1 to 10. An entry shows only when its _enable is 1; the default is 0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Item with _enable 0 shows.

### C36

- claim: An entry's label is the trait string of its child text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to Item2/text/string does not show as the second entry.

### C37

- claim: Before the list shows, the script writes the option's current choice, 1 to 10, to _Value on the MCM tile so that the list can mark it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The list ignores _Value when it opens.

### C38

- claim: The width of lists is computed from their content; since version 1.5 a setting caps the width of the list of mods and names that are too long wrap.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A long mod name is cut off instead of wrapped in version 1.5.

**The scale**

### C39

- claim: The scale window is the child MCM_Scale. Its trait _title is the heading and its optional trait _suffixText a unit shown behind the number.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to MCM_Scale/_title does not show on the scale window.

### C40

- claim: The numbers of a single scale are traits of the MCM tile itself: _Value (the current number), _ValueMin, _ValueMax, _ValueIncrement and _ValueDecimal.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A scale set up through these five traits ignores one of them.

### C41

- claim: _ValueMin and _ValueMax bound what the scale can return. Both may have a fraction.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player can move a scale past _ValueMax.

### C42

- claim: _ValueIncrement is the step: the scale only returns multiples of it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an increment of 5 the scale returns 12.

### C43

- claim: _ValueDecimal is a whole number: how many digits after the decimal point the scale shows.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With _ValueDecimal 1 the scale shows two decimals.

### C44

- claim: A scale with several numbers uses the same five traits per number with the number's index after the word Value: _Value1, _Value1Min, _Value1Max, _Value1Increment and _Value1Decimal, and likewise for 2 and 3.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 8 scale ignores _Value2Max.

### C45

- claim: The trait _scales on MCM_Scale is 2 or 3 and says how many scales the window shows.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: _scales 3 shows two scales.

### C46

- claim: The traits _setting1, _setting2 and _setting3 on MCM_Scale are the labels of the scales. A colour option (kind 9) does not use them.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to _setting2 does not label the second scale.

### C47

- claim: For a colour option the script writes only the three current numbers and the heading; the bounds 0 to 255 are fixed by MCM.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type 9 scale needs _Value1Max to be set before it works.

## Open questions

- The guide lists the scale's numbers under MCM_Scale in its prose and writes them to the MCM tile in every example. The examples are taken as right; reading MCM's XML (rung 2) settles it.
- How the scale rounds when the least value is not a multiple of the increment.
- Whether the limits of 50 options, 10 list entries and 10 sub-menus are still those of version 1.5. The guide was written for an earlier version and its author offers to raise them.
- The trait names of the parts of MCM that mods do not address (buttons, the key prompt, the scroll bar). A rebuild that loads the player's own MCM XML does not need them.
