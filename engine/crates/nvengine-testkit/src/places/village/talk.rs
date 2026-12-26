// SPDX-License-Identifier: GPL-3.0-only

//! What the people of the village say, and the quest in which the player finds the clapper of the bell.

use nvdata_testkit::plugin_file::{GroupSpec, RecordSpec};
use nvsim_testkit::records::{GOODBYE, Whom, asks, choices, objective};
use nvsim_testkit::script::{Arg, Line, On, Script};
use nvsim_testkit::village::{PLAYER, call};

use super::{
    ASKED, CLAPPER, COIN, DONE, FOUND, ILSE, MARA, ODO, PIET, QUEST, REWARD, TESSA, Villager,
};

/// With this topic everybody begins. The lines of a topic have the numbers after its own.
const GREETING: u32 = 0x720;
/// The player asks what is wrong with the bell.
pub const WHAT_IS_MISSING: u32 = 0x740;
const WHAT_PLACE: u32 = 0x748;
/// The player tells whom he asks for the clapper.
pub const ABOUT_THE_CLAPPER: u32 = 0x750;
const THE_PUMP: u32 = 0x758;
const THE_HOUSE: u32 = 0x760;
const THE_FIRE: u32 = 0x768;
/// The player goes.
pub const FAREWELL: u32 = 0x770;

/// The functions of the conditions: whether a stage is done, how many of a thing somebody has, and what time it is.
const STAGE_DONE: u32 = 59;
const ITEM_COUNT: u32 = 47;
const TIME: u32 = 18;
/// The numbers of the objectives.
const ASK_ODO: i32 = 1;
const BRING_IT: i32 = 2;

/// The quest, with the text of its stages for the journal and what the player has to do.
pub(super) fn quest() -> RecordSpec {
    let stage = |quest: RecordSpec, number: i16, completes: bool, text: &str| {
        quest
            .sub(b"INDX", &number.to_le_bytes())
            .sub(b"QSDT", &[u8::from(completes)])
            .sub(b"CNAM", format!("{text}\0").as_bytes())
    };
    let what = |quest: RecordSpec, number: i32, text: &str| {
        objective(quest, number).sub(b"NNAM", format!("{text}\0").as_bytes())
    };
    let quest = RecordSpec::new(b"QUST", QUEST)
        .sub(b"FULL", b"The silent bell\0")
        // It runs from the start of the game.
        .sub(b"DATA", &[1, 0]);
    let quest = stage(
        quest,
        ASKED,
        false,
        "The bell of Saltwell has lost its clapper. Tessa Rill thinks that Odo Brandt had it last.",
    );
    let quest = stage(
        quest,
        FOUND,
        false,
        "Odo left the clapper on the table of Ilse Varga, whose house is open.",
    );
    let quest = stage(quest, DONE, true, "The bell of Saltwell rings again.");
    let quest = what(quest, ASK_ODO, "Ask Odo Brandt about the clapper");
    what(quest, BRING_IT, "Bring the clapper to Tessa Rill")
}

/// What everybody says first.
fn greetings() -> Vec<RecordSpec> {
    let everybody = [
        &tessa()[..],
        &odo(),
        &ilse(),
        &evenings(
            PIET,
            "Evening. The fire is for everybody.",
            "Too warm to work and too early to stop.",
        ),
        &evenings(
            MARA,
            "Sit down with us. Odo will tell the story of the pump again.",
            "I count the crates. There are always four.",
        ),
    ];
    everybody.concat()
}

/// The group of all topics with their lines.
pub(super) fn conversations() -> GroupSpec {
    let all = [
        topic(GREETING, "GREETING", greetings()),
        topic(
            WHAT_IS_MISSING,
            "What is wrong with the bell?",
            [
                says(
                    0,
                    "Nothing, since you came.",
                    &[WHAT_PLACE, FAREWELL],
                    &[done(DONE)],
                ),
                says(
                    0,
                    "It still has no clapper, and Odo told you where that is.",
                    &[WHAT_PLACE, FAREWELL],
                    &[done(FOUND)],
                ),
                does(
                    says(
                        0,
                        "It has no clapper. I took it down for Odo to mend, and that was in spring. Ask him where it is.",
                        &[WHAT_PLACE, FAREWELL],
                        &[],
                    ),
                    [sets(ASKED), shows(ASK_ODO)],
                ),
            ],
        ),
        topic(
            WHAT_PLACE,
            "What is this place?",
            [says(
                0,
                "Saltwell. Twelve houses, two water towers and one bell. The well went dry before I was born.",
                &[WHAT_IS_MISSING, FAREWELL],
                &[],
            )],
        ),
        topic(
            ABOUT_THE_CLAPPER,
            "Tessa is looking for the clapper of the bell.",
            [does(
                says(
                    0,
                    "Still? I mended it weeks ago. It is on the table in Ilse's house. The door is open, just take it.",
                    &[THE_PUMP, FAREWELL],
                    &[],
                ),
                [sets(FOUND), completes(ASK_ODO), shows(BRING_IT)],
            )],
        ),
        topic(
            THE_PUMP,
            "What are you mending?",
            [says(
                0,
                "A pump. It has run for two days out of ten. I call that a start.",
                &[FAREWELL],
                &[],
            )],
        ),
        topic(
            THE_HOUSE,
            "Your door is open.",
            [says(
                0,
                "It has been since the hinge broke. Nobody here takes what is not theirs. Mind the beams.",
                &[FAREWELL],
                &[],
            )],
        ),
        topic(
            THE_FIRE,
            "Do you stand here every evening?",
            [says(
                0,
                "Every evening since the radio broke. You hear more here anyway.",
                &[FAREWELL],
                &[],
            )],
        ),
        topic(
            FAREWELL,
            "I have to go.",
            [says(GOODBYE, "Safe roads.", &[], &[])],
        ),
    ];
    let mut group = GroupSpec::top(b"DIAL");
    for (topic, lines) in all {
        let children = GroupSpec::new(7, topic.form_id.to_le_bytes());
        let children = lines.into_iter().fold(children, GroupSpec::record);
        group = group.record(topic).group(children);
    }
    group
}

/// A topic with what the player says and its lines, which get their numbers here.
fn topic(
    number: u32,
    text: &str,
    lines: impl IntoIterator<Item = RecordSpec>,
) -> (RecordSpec, Vec<RecordSpec>) {
    let topic = RecordSpec::new(b"DIAL", number)
        .sub(b"EDID", format!("{text}\0").as_bytes())
        .sub(b"FULL", format!("{text}\0").as_bytes())
        .sub(b"DATA", &[0, 0]);
    let numbered = (number + 1..).zip(lines);
    let lines = numbered.map(|(form_id, line)| RecordSpec { form_id, ..line });
    (topic, lines.collect())
}

/// A line with its marks and its sentence, the topics that can be chosen after it, and the conditions under which it is said.
fn says(marks: u16, text: &str, then: &[u32], conditions: &[Vec<u8>]) -> RecordSpec {
    let [low, high] = marks.to_le_bytes();
    let mut response = [0; 20];
    // The number of the sentence, which counts from 1.
    response[12] = 1;
    let line = RecordSpec::new(b"INFO", 0)
        .sub(b"DATA", &[0, 0, low, high])
        .sub(b"QSTI", &QUEST.to_le_bytes())
        .sub(b"TRDT", &response)
        .sub(b"NAM1", format!("{text}\0").as_bytes());
    let add = |line: RecordSpec, condition: &Vec<u8>| line.sub(b"CTDA", condition);
    choices(conditions.iter().fold(line, add), then)
}

/// The same line, after which this happens.
fn does(line: RecordSpec, lines: impl IntoIterator<Item = Line>) -> RecordSpec {
    Script::new().result(lines).add_to(line)
}

fn sets(stage: i16) -> Line {
    call(On::Own, "SetStage", &[thing(QUEST), Arg::Int(stage.into())])
}

fn shows(number: i32) -> Line {
    let args = [thing(QUEST), Arg::Int(number), Arg::Int(1)];
    call(On::Own, "SetObjectiveDisplayed", &args)
}

fn completes(number: i32) -> Line {
    let args = [thing(QUEST), Arg::Int(number), Arg::Int(1)];
    call(On::Own, "SetObjectiveCompleted", &args)
}

fn tessa() -> Vec<RecordSpec> {
    let gives = [
        call(PLAYER, "RemoveItem", &[thing(CLAPPER.base), Arg::Int(1)]),
        call(
            PLAYER,
            "AddItem",
            &[thing(COIN), Arg::Int(REWARD.cast_signed())],
        ),
        completes(ASK_ODO),
        completes(BRING_IT),
        sets(DONE),
    ];
    let has_it = asks(Whom::Player, ITEM_COUNT, [CLAPPER.base, 0], 1.0);
    vec![
        says(
            0,
            "It rings again. They heard it on the other side of the hills this morning.",
            &[WHAT_PLACE, FAREWELL],
            &[is(TESSA), done(DONE)],
        ),
        does(
            says(
                GOODBYE,
                "That is it! Tonight the bell calls everybody in again. Take these coins, and my thanks.",
                &[],
                &[is(TESSA), done(ASKED), has_it],
            ),
            gives,
        ),
        says(
            0,
            "Have you found the clapper? Odo is over there with his crate, and he forgets half of what he mends.",
            &[WHAT_IS_MISSING, WHAT_PLACE, FAREWELL],
            &[is(TESSA), done(ASKED)],
        ),
        says(
            0,
            "Welcome to Saltwell. I would ring for you, but the bell is silent.",
            &[WHAT_IS_MISSING, WHAT_PLACE, FAREWELL],
            &[is(TESSA)],
        ),
    ]
}

fn odo() -> Vec<RecordSpec> {
    vec![
        says(
            0,
            "I hear the bell. So the clapper holds. I had my doubts.",
            &[THE_PUMP, FAREWELL],
            &[is(ODO), done(DONE)],
        ),
        says(
            0,
            "The clapper is on the table in Ilse's house, the one with the open door.",
            &[THE_PUMP, FAREWELL],
            &[is(ODO), done(FOUND)],
        ),
        says(
            0,
            "If it is broken, put it down there. If it is not, wait a week.",
            &[ABOUT_THE_CLAPPER, THE_PUMP, FAREWELL],
            &[is(ODO), done(ASKED)],
        ),
        says(
            0,
            "If it is broken, put it down there. If it is not, wait a week.",
            &[THE_PUMP, FAREWELL],
            &[is(ODO)],
        ),
    ]
}

fn ilse() -> Vec<RecordSpec> {
    vec![
        says(
            0,
            "You come for the clapper. It is on the table, beside the beans. Those are not mine either.",
            &[THE_HOUSE, FAREWELL],
            &[is(ILSE), done(FOUND)],
        ),
        says(
            0,
            "Come in. It is cooler here than under the sky.",
            &[THE_HOUSE, FAREWELL],
            &[is(ILSE)],
        ),
    ]
}

/// The lines of somebody at the fire: one from six in the evening on, and one for the rest of the day.
fn evenings(who: Villager, late: &str, early: &str) -> Vec<RecordSpec> {
    let is_late = asks(Whom::Speaker, TIME, [0, 0], 18.0);
    vec![
        says(0, late, &[THE_FIRE, FAREWELL], &[is(who), is_late]),
        says(0, early, &[FAREWELL], &[is(who)]),
    ]
}

/// The condition that this one speaks. Everybody has a thing that nobody else has, because no function that the engine knows
/// names a person.
fn is(who: Villager) -> Vec<u8> {
    asks(Whom::Speaker, ITEM_COUNT, [who.token, 0], 1.0)
}

/// The condition that the quest was at this stage.
fn done(stage: i16) -> Vec<u8> {
    asks(
        Whom::Speaker,
        STAGE_DONE,
        [QUEST, u32::try_from(stage).expect("a stage is over 0")],
        1.0,
    )
}

fn thing(local: u32) -> Arg {
    Arg::Ref(On::Form(local))
}
