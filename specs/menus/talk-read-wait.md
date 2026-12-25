---
topic: talk-read-wait
system: menus
status: draft
---

# Conversation, reading, and waiting or sleeping

## Scope

Three kinds of menu of Fallout 3 and New Vegas in which the player reads and chooses: a conversation, a book or a note that is read, and the box for waiting or sleeping. What each shows, which keys work, what time does, and where the two games differ. What a conversation is made of in the plugins is in [dialogue](../dialogue/); here is only what the screen shows.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version: the parts on conversation, on the keys and on healing | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| Fallout 3, the manual of the PC version: the parts on conversation and on healing | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| GECK wiki, pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks | [tweaks](../tweaks/) | their own dates |

## Claims

**Conversation**

### C1

- claim: A conversation is a menu with the number 1009. A script reads who the player speaks with.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu during a conversation is 1004.

### C2

- claim: The player chooses one of the answers that the screen lists, and the other person reacts to it.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on conversation; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game shows one answer at a time.

### C3

- claim: Fallout 3: an answer that tries to persuade begins with the name of the skill and the chance in percent that it works. A failure makes later tries with that person harder, and each such answer can be tried once. An answer that begins with the name of an attribute, a skill or a perk without a number is there because of that value and always works.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on conversation
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An answer to persuade shows no number in the unchanged Fallout 3.

### C4

- claim: New Vegas: an answer that begins with the name of a skill or of a group is there because the skill, a perk or the standing with that group is high enough. When two numbers follow the name and the answer turns red under the pointer, the skill is too low: the first number is the skill of the character and the second the skill needed. Such an answer can be tried again later.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on conversation
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An answer of the unchanged New Vegas shows a chance in percent.

### C5

- claim: A choice can be clicked only 500 milliseconds after the answers appear.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-dialogue-quests](../tweaks/settings-dialogue-quests.md), C3, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A click 100 milliseconds after the answers appear chooses one in the unchanged game.

### C6

- claim: The number keys do not choose an answer in the unchanged game, and no numbers stand before the answers.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-dialogue-quests](../tweaks/settings-dialogue-quests.md), C5, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The key 1 chooses the first answer in the unchanged game.

### C7

- claim: A spoken line gives way to the next by itself when its sound ends, and a click ends a line early.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-dialogue-quests](../tweaks/settings-dialogue-quests.md), C6 and C7, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A line of the unchanged game stays until a key is pressed.

### C8

- claim: While the other person speaks, the camera shows that person from near, and what is said stands as a subtitle in the lower third when subtitles are on. Then the answers stand in the lower third in place of the subtitle, below each other, set at the left, with the one under the pointer brighter. More answers than fit are reached with the wheel or the arrow keys.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C9

- claim: The world rests during a conversation: nobody else moves, and the hour of the game does not advance.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person behind the speaker walks on during a conversation in the unchanged game.

### C10

- claim: An answer that was chosen before is darker than one that is new.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: All answers of the unchanged game have the same brightness on a second visit.

### C11

- claim: The parts of the display while playing are hidden during a conversation.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The compass shows during a conversation in the unchanged game.

**Reading**

### C12

- claim: A book of a plugin is either one that is opened as pages or one that is read as a roll, and it can be one that cannot be taken; a script reads both marks.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBookFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives a number above 3 for a book of the unchanged game.

### C13

- claim: A note of the wrist computer is one of four kinds: sound, text, picture, voice ([wrist-computer](wrist-computer.md), C33), and it is read on the page of the notes there, not in a menu of its own.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteType
- method: read; page saved 2026-11-21. The page gives the four kinds; where a note is read is from the manuals, the part on the notes
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A note with text opens a menu of its own in the unchanged game.

### C14

- claim: The menu for books has the number 1026 and is not used by the unchanged games: a plugin brings it back.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Using a book of the unchanged game makes 1026 the top menu.

### C15

- claim: In both games a book that teaches a skill is used up when it is used and shows a message, and no page is shown.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Using such a book in the unchanged game opens a page to read.

**Waiting and sleeping**

### C16

- claim: Waiting and sleeping share one menu, with the number 1012. A script reads whether it is closed, open for waiting or open for sleeping.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSleepWaitMenuState
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives the same number for waiting and for sleeping.

### C17

- claim: Waiting has a key of its own in play, T as shipped. Sleeping starts by using a bed. Sleeping in a bed heals, and it heals crippled limbs.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the parts on the keys and on healing; the manual of Fallout 3 says the same of beds
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key T does nothing in the unchanged game.

### C18

- claim: The box has a slider for the number of hours, which shows that number and not the time at which the wait ends.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C15, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The box of the unchanged game shows the time of day at which the wait ends.

### C19

- claim: After the player confirms, the hours pass one by one with a pause between them, and the pause follows the speed of the time of the game.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C1, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: All hours of a wait pass in one frame in the unchanged game.

### C20

- claim: The game saves by itself on resting and on waiting, unless the settings switch that off ([start-pause-settings](start-pause-settings.md), C19).
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the settings
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A new install of New Vegas does not save when the player sleeps.

### C21

- claim: The slider goes from 1 to 24 hours. The box stands in the middle of the screen, about a third of it wide, with the time and date now at its top, the slider, the number of hours, and two buttons, to start and to leave. While the hours pass, the number counts down and the box stays.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C22

- claim: Waiting and sleeping are refused with a message while enemies are near, while the player is in the air or takes radiation, and sleeping in a bed that belongs to somebody else.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The box opens in the unchanged game with an enemy in sight.

## Open questions

- The places of every part: request menu-layout-other-menus.
- Whether the world rests in a conversation, and the buttons of a controller: request menu-time-and-keys.
- What several players need in a conversation is not a question of the original: it is in [the design page](../../docs/design/menus-like-the-original.md#several-players).
