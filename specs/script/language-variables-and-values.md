---
topic: language-variables-and-values
system: script
status: draft
---

# The script language: variables, their types and what counts as true

## Scope

The variable types of the script language of Fallout 3 and New Vegas, how variables are declared, named and set, how whole numbers, fractions, truth values and stored forms behave, and what a global variable is, as the pages of the editor's wiki state it. Kinds of script are in [language-script-types-and-blocks](language-script-types-and-blocks.md); operators and calls are in [language-expressions-and-calls](language-expressions-and-calls.md). The array and string variables of the script extender are only named here.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Scripting for Beginners | https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 | 2026-11-21 |
| GECK Wiki, Int | https://geckwiki.com/index.php?title=Int&oldid=35681 | 2026-11-21 |
| GECK Wiki, Float | https://geckwiki.com/index.php?title=Float&oldid=35669 | 2026-11-21 |
| GECK Wiki, Boolean | https://geckwiki.com/index.php?title=Boolean&oldid=35654 | 2026-11-21 |
| GECK Wiki, Ref Variable | https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734 | 2026-11-21 |
| GECK Wiki, Base Form | https://geckwiki.com/index.php?title=Base_Form&oldid=21483 | 2026-11-21 |
| GECK Wiki, Calling reference | https://geckwiki.com/index.php?title=Calling_reference&oldid=31460 | 2026-11-21 |
| GECK Wiki, Function syntax | https://geckwiki.com/index.php?title=Function_syntax&oldid=21547 | 2026-11-21 |
| GECK Wiki, Globals | https://geckwiki.com/index.php?title=Globals&oldid=37751 | 2026-11-21 |

## Claims

**Declaring and setting**

### C1

- claim: The unextended language has three variable types: int for whole numbers, float for numbers with a fraction, and ref for a form id. The keywords short and long declare exactly the same thing as int. The script extender adds two more types, array_var and string_var.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Int&oldid=35681 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script in which a variable declared long holds a value that the same variable declared int cannot hold.

### C2

- claim: A variable is declared by its type keyword followed by its name, before it is used. All declarations stand at the top of the script, after the script name and outside every block.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A declaration written inside a Begin block that the unextended editor compiles.

### C3

- claim: Within one script no two variables may have the same name, not even when their types differ, and a variable may not have a name that is the editor id of any form.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with an int and a float variable of one name that the editor compiles.

### C4

- claim: A declared variable starts at 0. For a ref variable that means it holds no form.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fresh int variable that reads as a value other than 0 in the first run of its script in the original game.

### C5

- claim: A variable gets a value by a set statement: the keyword set, the variable, the keyword to, and an expression whose result is stored. The variable may be one of another scripted object, named as that object, a period and the variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A set statement on a variable of another persistent scripted reference after which that reference still reads its old value.

**Numbers**

### C6

- claim: A number with a fraction is rounded down to a whole number wherever a whole number is expected, for instance when it is stored in an int variable: 7 divided by 2 stored in an int gives 3, and 4.9 gives 4.
- tag: documented
- source: https://geckwiki.com/index.php?title=Int&oldid=35681
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An int variable in the original game set to 4.9 that reads back as 5.

### C7

- claim: Behind the declared type an int variable is stored as a double-precision floating point number.
- tag: documented
- source: https://geckwiki.com/index.php?title=Int&oldid=35681
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An int variable in the original game set to 16777217 that reads back as 16777216, which a single-precision number would give and a double would not.

### C8

- claim: A float cannot hold most fractions exactly, so a test of two floats for equality may fail where the numbers look equal. The page advises to round down first or to compare with at-most or at-least.
- tag: documented
- source: https://geckwiki.com/index.php?title=Float&oldid=35669
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script in the original game in which 0.1 added ten times to a float starting at 0 compares equal to 1.

**Truth**

### C9

- claim: There is no truth type. Where a truth value is wanted, as in the condition of an if, the number 0 is false, which includes a ref variable that holds nothing, and every other value is true. A function that is documented as returning a truth value returns the number 1 or 0, which fits in an int variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Boolean&oldid=35654
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An if in the original game whose condition is the number 0.5 and whose body does not run.

**Stored forms**

### C10

- claim: A ref variable holds either a reference or a base form. One that holds a reference can stand wherever a reference can be written: as the object a function is called on, as an argument, or in a comparison with a named reference by the equal and not-equal operators.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Calling_reference&oldid=31460 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function called on a ref variable that holds the player in the original game and that acts on a different reference than the same call written with the player's name.

### C11

- claim: A ref variable is tested for holding nothing by comparing it with 0, and for holding something by using it alone as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A ref variable that was set to a valid reference and still makes an if with the bare variable as condition skip its body.

### C12

- claim: Calling a reference function on a ref variable that still holds 0 makes the script stop running without any message.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script in the original game that calls a reference function on an unset ref variable and then still runs its next line in the same frame.

### C13

- claim: A base form holds what all placements of an object share, such as its looks and its starting numbers. It exists in the editor's object list and inside inventories, not in the world; what stands in the world is a reference, which adds what is particular to one placement, such as its position and its present state.
- tag: documented
- source: https://geckwiki.com/index.php?title=Base_Form&oldid=21483
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item form of the original game that has a position of its own without any reference of it existing.

### C14

- claim: A ref variable that holds a base form does not thereby become a reference. Used as the object a function is called on it fails, and one page warns that it can crash the game; it may still be handed to a function as an argument where the function takes a base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=Base_Form&oldid=21483
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Calling_reference&oldid=31460 (saved 2026-11-21), https://geckwiki.com/index.php?title=Function_syntax&oldid=21547 (saved 2026-11-21), https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function called on a ref variable holding a weapon's base form that returns the same sensible result in the original game as when the form is passed as an argument.

**Global variables**

### C15

- claim: A global variable is a form of its own that any script and any condition can read without going through a quest or an object. Its editor id has no spaces and no special characters. Its type is short, long or float; short and long are the same whole-number type.
- tag: documented
- source: https://geckwiki.com/index.php?title=Globals&oldid=37751
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A global whose editor id holds a space and that the editor accepts.

### C16

- claim: Whatever its declared type, a global is stored as a floating point number of limited precision: very large values lose their last digits, the page's case being that every whole number from 2000000000 to 2000000064 is stored as 2000000000. After a division a global mostly has a fraction, so a test for equality with a whole number mostly fails.
- tag: documented
- source: https://geckwiki.com/index.php?title=Globals&oldid=37751
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A long global in the original game set to 2000000001 that reads back as 2000000001.

### C17

- claim: The value entered for a global in the editor is only its starting value: it applies when the plugin is first used with a saved game, and from then on the value comes from the saved game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Globals&oldid=37751
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A global whose editor value was changed in the plugin and which shows the new value in a save made before the change, without the constant flag.

### C18

- claim: A global marked constant goes back to its editor value each time a saved game is loaded. A script that changes such a global while the main menu is up (menu mode 4) changes that starting value for the rest of the session.
- tag: documented
- source: https://geckwiki.com/index.php?title=Globals&oldid=37751
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A constant global in the original game that, changed by a script during play and saved, still has the changed value after that save is loaded.

### C19

- claim: In the script records of New Vegas and Fallout 3 a variable has the type value 0 or 1 and no other (11,121 and 8,101 variables), so there is no third type value for short or long, as claim C1 says. A global has the type letter f, l or s (255 and 225 globals).
- tag: observed
- source: observation:script-variables-and-layout-sets
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:script-variables-and-layout-sets.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script variable with a type value other than 0 and 1, or a global with another letter.

## Open questions

- Is a fraction rounded toward the lower number or toward zero when it is negative? The page says rounded down and shows positive numbers only. The request is [script-arithmetic-edges](../observations/script-arithmetic-edges.md), which also asks whether a short global is rounded and what a form does in a calculation.
- The page on ref variables compares references with the equal operator; the beginner's page says that reference ids should be compared with GetIsReference and not with that operator, without saying what goes wrong. Both are kept. The page of a plugin that changes this says that the original compares in single precision ([jip-utility](jip-utility.md) C21). If that holds for references too, which no page says, two high ids could look equal; the request is [script-reference-equality](../observations/script-reference-equality.md).
- Are float variables of a script stored in double precision like int variables? The page on int says so for int only; the page on globals describes single precision for globals.
- What is the largest whole number an int variable holds exactly in play and in a saved game? The request is [script-int-variable-width](../observations/script-int-variable-width.md).
- How long may a variable name be, and which characters may it hold? No page of this group gives a limit.
- How many variables may one script declare?
- Does a script variable keep its value across a save and load in every kind of script, effect scripts included?
