---
topic: locks-computers-games
system: menus
status: draft
---

# Picking a lock, computers and their word game, and the games of chance

## Scope

The small games of Fallout 3 and New Vegas that have a screen of their own: a lock that is picked, a computer that is read and the word game that opens it, and in New Vegas the four games for money. What each shows, which keys work, and where the two games differ. The rules that decide who wins are stated only as far as the manuals state them.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout 3, the manual of the PC version: the parts on locks and on computers | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| Fallout: New Vegas, the manual of the PC version: the parts on the games for money | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| GECK wiki, pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks and on faults of the original | [tweaks](../tweaks/), [original-faults](../original-faults/) | their own dates |

## Claims

**A lock**

### C1

- claim: Picking a lock is a menu with the number 1014. A script reads which door or container it is for, the angle of the pin, the level of the lock and the skill of the character.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLockPickMenuValue
- method: read; page saved 2026-11-21; and the page GetMenuTargetRef
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives nothing for the angle while the pin is turned.

### C2

- claim: Fallout 3: the mouse turns the pin, the keys W, A, S and D turn the lock with the second tool, F tries to force the lock, and E leaves.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on locks
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mouse turns the lock and not the pin in the unchanged Fallout 3.

### C3

- claim: The nearer the pin is to the one right place, the further the lock turns before the pin breaks; only at the right place does it turn all the way and open.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on locks
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The lock of the unchanged Fallout 3 turns all the way with the pin far from the right place.

### C4

- claim: Forcing a lock that fails breaks it for good: then only a key opens it. A script reads whether a lock is whole, broken, broken a second time by a perk, or one that cannot be opened at all.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLockedOut
- method: read; page saved 2026-11-21; and the manual of Fallout 3, the part on locks
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A lock that was forced and failed can be picked again in the unchanged Fallout 3.

### C5

- claim: New Vegas has the same screen with the same keys.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The key F does nothing on this screen of the unchanged New Vegas.

### C6

- claim: The health of the pin that the screen shows when it opens is wrong in the unchanged game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C17
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The screen shows the right health of the pin from its first frame.

### C7

- claim: The screen shows the lock from the front in the middle, large, with the pin above and the second tool below. The level of the lock, the skill of the character and the number of pins left stand in a corner, and the keys at the lower edge. The world is seen behind it, darker. A lock whose level is above the skill is refused with a message before the screen opens.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**A computer**

### C8

- claim: A computer is a menu with the number 1057, and the word game that opens a locked one is a menu with the number 1055. A script reads which computer it is.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu while a computer is read is 1055.

### C9

- claim: The screen of a computer is a model, and a script can give one computer or a list of them another model.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTerminalUIModel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Every computer of the game shows the same frame after the function was used.

### C10

- claim: A computer shows a text at the top and a list of entries below it. An entry shows a further text, leads to another list, or does something in the world, and a script can add an entry.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the saved pages of the functions for computers name entries and their texts and do not describe the screen; the pages on the record of a computer are not saved. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A computer of the unchanged game shows its entries above its text.

### C11

- claim: The number keys do not choose an entry of a computer, Tab does not close it, and it closes without a fade when a key closes it.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C7, [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C34, and [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C6, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The key 1 opens the first entry of a computer in the unchanged game.

### C12

- claim: The text of a computer has the third of the five colours of the interface, apart from the display and the wrist computer.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSystemColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Changing the colour of the wrist computer changes the text of a computer.

### C13

- claim: The text of a computer appears letter by letter, with a sound, in a font of equal widths, and a key shows the rest at once.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The text of a computer of the unchanged game is there in one frame.

**The word game**

### C14

- claim: A locked computer can be tried only with enough skill in science. The screen shows a number of possible words, of which one is right.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on computers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The word game opens in the unchanged Fallout 3 with a skill below what the computer asks.

### C15

- claim: A wrong guess says how many of its letters stand at the same place as in the right word, as that number against the length of the word.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on computers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A wrong guess in the unchanged Fallout 3 says only that it was wrong.

### C16

- claim: The player has at least four tries. After the last wrong one the computer stays locked until the player has its password. The player can leave at any time with E and come back, and then the words and the tries are new.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on computers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Coming back to the word game of the unchanged Fallout 3 shows the same words.

### C17

- claim: Among the signs between the words are groups that begin and end with the two halves of one kind of bracket on the same line, with or without signs between. Choosing such a group takes a wrong word away or gives all tries back.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on computers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A pair of brackets on two different lines can be chosen in the unchanged Fallout 3.

### C18

- claim: New Vegas has the same game with the same rules.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The word game of the unchanged New Vegas gives three tries.

### C19

- claim: The screen shows two columns of lines of signs, each line with a number before it, the words scattered among the signs; the tries left as small boxes at the top; and at the right a column that repeats each guess with its answer. The mouse or the arrow keys move a mark over words and signs.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**The games for money**

### C20

- claim: New Vegas only: four games for money have a menu each: the slot machine (1080), blackjack (1081), roulette (1082) and the card game of the caravans (1083). A script reads the opponent in the card game.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21; and the page MenuMode
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu at a roulette table of the unchanged New Vegas is 1081.

### C21

- claim: In blackjack, at the slot machine and in roulette the keys E and Q raise and lower the bet, and W places it. At blackjack and at the slot machine S chooses the highest bet of the table or machine.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the games for money
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key W raises the bet at a slot machine of the unchanged New Vegas.

### C22

- claim: Blackjack, after the cards are dealt: F takes a card, R ends the hand, S gives the round up for half of the bet where the house allows it, E splits a pair into two hands at twice the bet, and Q changes between the two hands, of which a green arrow marks the one that is played. With two cards the bet can be doubled for exactly one more card.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the games for money
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key F ends the hand in the unchanged New Vegas.

### C23

- claim: The slot machine: W starts a spin, and F shows the list of what each row of signs pays.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the games for money
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged New Vegas shows no list of payments at a slot machine.

### C24

- claim: Roulette: the mouse moves over the fields of the table, and the upper left corner of the screen shows the bet under the pointer and what it pays. A bet can be on one number, on two or four numbers, on 12 or 18 numbers, on even or odd, or on a colour. Up to 10 bets can be placed for one turn, and S starts the wheel.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the games for money
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An eleventh bet can be placed in the unchanged New Vegas.

### C25

- claim: The card game starts from a conversation and has three parts. Betting: the lower left corner shows the bet of the opponent, the player's bet and the player's money; W meets the bet, A raises it, F goes on. Building the deck: the upper row shows the deck and the second row all cards the player owns; the arrow keys or arrows that can be clicked move, W adds a card, A takes one out, S fills the deck by chance, and W goes on when it is done. Playing: the arrow keys choose a card of the hand, W takes it, then W puts it at the place chosen; numbers in the middle of the screen show the worth of each of the six piles.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the games for money
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key A adds a card to the deck in the unchanged New Vegas.

### C26

- claim: A house has rules of its own as data: how many decks blackjack uses, whether the dealer stops at a soft 17, how often each of seven signs is on a reel of a slot machine, and the most that a player may win before the house stops the play.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCasinoNumDecks
- method: read; page saved 2026-11-21; and the pages GetCasinoBJ17Stand, GetCasinoReelStops and GetCasinoMaxWinnings
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A slot machine of the unchanged New Vegas with eight different signs.

### C27

- claim: Each of the four games fills the screen with its table or machine seen from near; the bet, the money and what was won stand in a corner, and the keys at the lower edge. The world rests.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C28

- claim: Fallout 3 has none of the four games.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manual of Fallout 3 does not name a game for money, and the list of menus gives the four numbers as some of those that came with New Vegas ([list-of-menus](list-of-menus.md), C4). rung 2: request menu-folder-inventory lists the menu files of Fallout 3.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-folder-inventory finds a menu file for one of the four games in Fallout 3.

## Open questions

- The places of every part: request menu-layout-other-menus.
- Whether the world rests during each of these, and the buttons of a controller: request menu-time-and-keys.
- The keys of the lock and of the word game in New Vegas, which its manual does not give: the same request.
