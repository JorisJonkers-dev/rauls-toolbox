---
topic: commands-sequences
system: knvse
status: draft
---

# kNVSE commands that play, blend and time animation sequences by file path

## Scope

The twelve commands that act on a single animation sequence named by its file path: ActivateAnim, DeactivateAnim, CrossFadeAnims, BlendToAnim, BlendToAnimFromPose, PlayAnimationPath, SetAnimAdditive, SetAnimWeight, GetAnimCurrentTime, SetAnimCurrentTime, GetGlobalAnimTime and SetGlobalAnimTime, with the notions of priority, weight, easing and time synchronisation they share. Overrides and queries are in commands-overrides-and-queries.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ActivateAnim | https://geckwiki.com/index.php?title=ActivateAnim | 2026-11-21 |
| GECK Wiki, DeactivateAnim | https://geckwiki.com/index.php?title=DeactivateAnim | 2026-11-21 |
| GECK Wiki, CrossFadeAnims | https://geckwiki.com/index.php?title=CrossFadeAnims | 2026-11-21 |
| GECK Wiki, BlendToAnim | https://geckwiki.com/index.php?title=BlendToAnim | 2026-11-21 |
| GECK Wiki, BlendToAnimFromPose | https://geckwiki.com/index.php?title=BlendToAnimFromPose | 2026-11-21 |
| GECK Wiki, PlayAnimationPath | https://geckwiki.com/index.php?title=PlayAnimationPath | 2026-11-21 |
| GECK Wiki, SetAnimAdditive | https://geckwiki.com/index.php?title=SetAnimAdditive | 2026-11-21 |
| GECK Wiki, SetAnimWeight | https://geckwiki.com/index.php?title=SetAnimWeight | 2026-11-21 |
| GECK Wiki, GetAnimCurrentTime | https://geckwiki.com/index.php?title=GetAnimCurrentTime | 2026-11-21 |
| GECK Wiki, SetAnimCurrentTime | https://geckwiki.com/index.php?title=SetAnimCurrentTime | 2026-11-21 |
| GECK Wiki, GetGlobalAnimTime | https://geckwiki.com/index.php?title=GetGlobalAnimTime | 2026-11-21 |
| GECK Wiki, SetGlobalAnimTime | https://geckwiki.com/index.php?title=SetGlobalAnimTime | 2026-11-21 |
| Nexus, kNVSE Animation Plugin, documentation tab (carries the changelog) | https://www.nexusmods.com/newvegas/mods/71336?tab=docs | 2026-12-14 |

## Claims

**Shared notions**

### C1

- claim: A sequence is named by the path of its animation file, relative to the Meshes folder and without that folder's name. Paths of anim-group animations are given without the actor's animation folder prefix in most cases; paths of idle animations include it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path that starts with the Meshes folder's name finds the file where the same path without it does not.

### C2

- claim: Every active sequence has a whole-number priority. A sequence with a higher priority fully replaces lower ones on the bones it drives once it is at full strength; bones it does not drive keep the lower sequence. A sequence's priority is 0 unless something sets another; ActivateAnim's own default is 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A priority 1 sequence that drives only an arm changes the legs' motion.

### C3

- claim: Every active sequence has a weight from 0.0 to 1.0, the most it contributes at full strength. Weights of sequences that share a bone are normalised within one priority level before levels are combined, so only their ratio at the same priority matters.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two sequences at one priority with weights 0.5 and 0.5 give a different pose than the same two with weights 1.0 and 1.0.

### C4

- claim: Easing in ramps a sequence's effective weight from 0.0 to its weight over a given time; easing out ramps it from its weight to 0.0.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence activated with an ease-in time of 1 second is at full weight after one frame.

### C5

- claim: A sequence may be time-synchronised to another: its clock is stretched or squeezed so that matching morph text keys of both fall at the same moments. A synchronisation that would form a cycle is refused.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Sequence A can be synchronised to B while B is synchronised to A.

### C6

- claim: All of these commands are called on an actor reference and work only in scripts, not as conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of them can be chosen as a condition function in the editor.

### C7

- claim: The first-person flag of these commands picks the player's first-person skeleton (1) or the third-person skeleton (0). For an actor that is not the player it defaults to 0; left out for the player it defaults to the view the player is in.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Left out for the player in first person, the command acts on the third-person skeleton.

**ActivateAnim**

### C8

- claim: ActivateAnim takes, in order: the sequence path (string, required), then optionally the first-person flag (0 or 1), the priority (integer), a start-over flag (0 or 1), the weight (float), the ease-in time in seconds (float), and the path of a sequence to synchronise time with (string).
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with all seven arguments in this order fails to compile, or one with only the path does.

### C9

- claim: ActivateAnim starts the sequence on top of whatever else plays on the actor, at the given priority and weight.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor's other animations stop when ActivateAnim starts a sequence at priority 1.

### C10

- claim: The priority defaults to 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence activated without a priority argument reports or behaves as priority 0.

### C11

- claim: The start-over flag defaults to 1: the sequence begins at its start key. With 0 it resumes from where it last stood.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the flag 0 a previously played sequence begins again at its start.

### C12

- claim: The weight defaults to the weight stored in the sequence itself, which GetAnimationAttributes reports as seqWeight.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence whose stored weight is 0.5 is activated at 1.0 when no weight is given.

### C13

- claim: The ease-in time defaults to the larger of the sequence's Blend and BlendIn text keys divided by 30, and to 0 when it has neither.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence with BlendIn 15 and no Blend key eases in over a time other than 0.5 seconds by default.

### C14

- claim: When a synchronisation sequence is named and the two sequences share no pair of identical morph text keys, ActivateAnim does nothing and returns 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Such a call returns 1 and the sequence plays unsynchronised.

### C15

- claim: A sequence started by ActivateAnim never ends on its own, even when its animation reaches its end. It stays active until a script deactivates it or moves away from it with a transition command.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A non-looping sequence started by ActivateAnim is inactive after its length has passed.

### C16

- claim: ActivateAnim has no effect on a sequence that is already active; it has to be deactivated first.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second ActivateAnim on an active sequence restarts it.

**DeactivateAnim**

### C17

- claim: DeactivateAnim takes the sequence path (string) and an optional ease-out time in seconds (float). It returns 1 when the sequence was deactivated and 0 otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=DeactivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a sequence that was not active.

### C18

- claim: The ease-out time defaults to the larger of the sequence's Blend and BlendOut text keys divided by 30.
- tag: documented
- source: https://geckwiki.com/index.php?title=DeactivateAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence with BlendOut 30 fades out over a time other than 1 second by default.

### C19

- claim: DeactivateAnim is meant for sequences that were started through ActivateAnim, BlendToAnim, BlendToAnimFromPose or CrossFadeAnims; PlayAnimationPath sequences may be stopped with it too.
- tag: documented
- source: https://geckwiki.com/index.php?title=DeactivateAnim
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=PlayAnimationPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: DeactivateAnim on a sequence started by PlayAnimationPath returns 0 and the sequence plays on.

**CrossFadeAnims**

### C20

- claim: CrossFadeAnims takes, in order: the source sequence path and the destination sequence path (strings), then the first-person flag, the ease time in seconds (float), the priority (integer), the start-over flag, the destination's final weight (float), and a synchronisation sequence path (string). It returns 1 on success and 0 on failure.
- tag: documented
- source: https://geckwiki.com/index.php?title=CrossFadeAnims
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with these eight arguments in this order fails to compile.

### C21

- claim: CrossFadeAnims eases the source out and the destination in over the same time. It equals a DeactivateAnim on the source and an ActivateAnim on the destination with that time as fade-out and fade-in. The two are not time-synchronised with each other.
- tag: documented
- source: https://geckwiki.com/index.php?title=CrossFadeAnims
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The pose midway through a cross-fade differs from that of the two separate calls with the same time.

### C22

- claim: The call has an effect only while the first sequence is running and the second is not.
- tag: documented
- source: https://geckwiki.com/index.php?title=CrossFadeAnims
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cross-fade to a destination that is already active changes its weight.

### C23

- claim: The priority given applies to both sequences from then on; the weight is where the destination ends after ramping up from 0.0. A synchronisation sequence, when given, drives the destination's clock.
- tag: documented
- source: https://geckwiki.com/index.php?title=CrossFadeAnims
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the source still has its old priority.

**BlendToAnim and BlendToAnimFromPose**

### C24

- claim: BlendToAnim takes, in order: the source and destination sequence paths (strings), the first-person flag, the duration in seconds (float), the destination frame (float), the source's final weight and the destination's final weight (floats), the priority (integer), and a synchronisation sequence path (string). It returns 0 when the blend cannot be started.
- tag: documented
- source: https://geckwiki.com/index.php?title=BlendToAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with these nine arguments in this order fails to compile.

### C25

- claim: BlendToAnim moves from the source to one fixed point of the destination over the duration: the source eases out and the destination eases in while each is held at one frame. The destination frame is the point of the destination to arrive at; 0.0 means its first frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=BlendToAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: During the blend the destination sequence advances in time.

### C26

- claim: The source has to be an active sequence. Both sequences are activated, or activated again, at the given priority.
- tag: documented
- source: https://geckwiki.com/index.php?title=BlendToAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A blend from an inactive source starts and returns non-zero.

### C27

- claim: While such a blend runs on a character whose movement comes from the animation, the character does not move forward, because both sequences stand still.
- tag: documented
- source: https://geckwiki.com/index.php?title=BlendToAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A walking actor keeps its speed through a BlendToAnim.

### C28

- claim: BlendToAnimFromPose takes, in order: the destination sequence path (string), the first-person flag, the duration in seconds (float), the destination frame (float), the priority (integer), and a synchronisation sequence path (string).
- tag: documented
- source: https://geckwiki.com/index.php?title=BlendToAnimFromPose
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with these six arguments in this order fails to compile.

### C29

- claim: BlendToAnimFromPose blends from the pose the character's skeleton has at that moment, whatever produced it, to the given point of the destination. It is meant for cases where the pose matches no frame of any sequence, such as after physics moved the body, and costs more than BlendToAnim because a temporary sequence holding the current pose is made.
- tag: documented
- source: https://geckwiki.com/index.php?title=BlendToAnimFromPose
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The blend starts from the first frame of some sequence and not from the current pose.

**PlayAnimationPath**

### C30

- claim: PlayAnimationPath takes the sequence path (string) and the optional first-person flag. It returns 1 when the sequence was started and 0 otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a third argument compiles.

### C31

- claim: PlayAnimationPath starts the sequence on top of everything else, with the weight and ease-in time the sequence itself carries. Which bones it takes over follows from the priorities stored inside the animation file.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The command lets a script pass a weight.

### C32

- claim: A sequence that does not loop is deactivated by the plugin when it reaches its end key. A looping one is not.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A non-looping sequence started this way is still active long after its end.

### C33

- claim: When the sequence is already playing, PlayAnimationPath deactivates it and starts it again.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayAnimationPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second call during play is ignored.

### C34

- claim: Version 35 fixed a crash in this command; the command predates that version.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog of version 35 does not mention the command.

**SetAnimAdditive**

### C35

- claim: SetAnimAdditive takes, in order: the additive sequence path (string), then optionally the first-person flag, the path of a reference-pose sequence (string) and a time point in that sequence (float). It returns 1 when the sequence was made additive and 0 otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimAdditive
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with these four arguments in this order fails to compile.

### C36

- claim: An additive sequence is applied on top of the actor's base animation as a difference from a reference pose, instead of replacing it. The reference pose is the given sequence at the given time; without a reference sequence a default idle animation is used, and the time defaults to 0.0.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimAdditive
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An additive sequence replaces the base pose on its bones.

### C37

- claim: SetAnimAdditive only marks the sequence. It is then played with ActivateAnim, PlayAnimationPath or another of these commands.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimAdditive
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The sequence starts playing at the SetAnimAdditive call.

### C38

- claim: Additive animations exist since version 30; version 34 added commands for them.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71336?tab=docs
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A copy of a version before 30 accepts the command.

**Weight and time**

### C39

- claim: SetAnimWeight takes the sequence path (string) and a weight (float) and sets the weight of that sequence on the calling actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call GetAnimationAttributes reports the old weight for an active sequence.

### C40

- claim: GetAnimCurrentTime takes the sequence path (string) and returns the sequence's current time on the calling reference. It is the same number GetAnimationAttributes gives as calculatedTime, and equals that sequence's offset plus the actor's global animation time.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimCurrentTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value differs from offset plus GetGlobalAnimTime for an active sequence.

### C41

- claim: SetAnimCurrentTime takes the sequence path (string) and a time in seconds (float) and moves the sequence to that time.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimCurrentTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call GetAnimCurrentTime returns a value unrelated to the one set.

### C42

- claim: The game still advances the sequence by the frame time after the call. Holding a sequence at one time therefore means setting it every frame, and playing it backwards means subtracting twice the frame time each frame. The page says such scripts have to run from a main-loop callback in game mode.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAnimCurrentTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A single SetAnimCurrentTime freezes the sequence for good.

### C43

- claim: GetGlobalAnimTime takes the optional first-person flag and returns the actor's accumulated animation time, the clock all its sequences run on.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGlobalAnimTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two calls a frame apart return the same value while the game runs.

### C44

- claim: SetGlobalAnimTime takes the time (float) and the optional first-person flag and sets that clock, which moves every sequence the actor plays. Writing back the current value minus the frame time each frame freezes the actor's pose.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGlobalAnimTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting the clock back each frame lets the actor's animations run on.

## Open questions

- The opcode of each command. No saved page states one per command; the author's range is 0x3911 to 0x3960.
- What the commands return when the result is not named on their page (SetAnimWeight, SetAnimCurrentTime, SetGlobalAnimTime, BlendToAnimFromPose).
- The defaults of the optional arguments of CrossFadeAnims, BlendToAnim and BlendToAnimFromPose (duration, weights, priority). Only ActivateAnim's defaults are documented.
- Whether path strings are matched without regard to case and with either slash. The examples use backslashes.
- How these script-driven sequences interact with the game's own choice of animations when the anim group changes underneath them.
