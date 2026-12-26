// SPDX-License-Identifier: GPL-3.0-only

//! A conversation: who speaks, what is said, and what the players can answer.
//!
//! Every player of a session is in it, and the world rests meanwhile (P9, P17 and P21 in `docs/design/README.md`).
//! One leads and chooses. For the others the same press on an answer is a vote, and the leader sees it.
//!
//! The picture is that of the original: a list from which the player takes an answer, `[documented]` on page 19 of its
//! manual, and a line that a press skips, `[documented]` in claim C7 of `specs/tweaks/settings-dialogue-quests.md`. That
//! it stands at the lower end of the screen, with the name of who speaks above it, is a `[hypothesis]`, and so is that
//! nothing else is on it. The last line stays above the answers, which is ours. Who leads, the votes and the buttons
//! stand below, and only when there are others.
//!
//! [`menu`] makes it from the row of `nvsim-dialogue`. Its owner has the [`Seen`] beside it, and does what [`Wish::of`]
//! reads from an answer of the [`UiHost`](crate::UiHost). A step back closes nothing: the menu goes when the row goes.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use nvdata_resolve::FormId;
use nvsim_core::Forms;
use nvsim_dialogue::forms::line::Line;
use nvsim_dialogue::rows::talk::TalkRow;
use nvsim_dialogue::{Answer, Votes};

use super::MOMENT;
use crate::arrange::Side;
use crate::host::{Did, UiAnswer};
use crate::model::{Branch, MenuId, Owner, UiAction, UiModel};
use crate::parts::{Look, button, column, list, row, text};
use crate::picture::{Is, Picture};
use crate::stand_in::{StandIns, boxed};
use crate::texts::{Texts, filled, short};
use crate::tree::Limits;
use crate::value::{Value, Values};

/// Where it stands and how it looks.
const PICTURE: &Picture = &[
    (
        "all",
        &[
            ("wide", Is::Yes),
            ("across", Is::Word("middle")),
            ("down", Is::Word("end")),
        ],
    ),
    ("speaker", &[("look", Is::Word("heading"))]),
    ("said", &[("look", Is::Word("plain"))]),
    ("leads", &[("look", Is::Word("quiet"))]),
    ("player", &[("look", Is::Word("quiet"))]),
];

/// The name of the menu.
#[must_use]
pub fn id() -> MenuId {
    "conversation".into()
}

/// Where it stands in the look of a game: in a box at the lower end, and the world stays to be seen.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), |menu| boxed(menu, Side::End, 60));
}

/// The conversation that goes on, as the player at this machine is in it.
#[derive(Debug, Clone, Copy)]
pub struct Talk<'a> {
    /// The one who speaks.
    pub speaker: FormId,
    /// What he is called.
    pub name: &'a str,
    /// What the simulation says about it: the row under the one who speaks, whose `is_waiting` is not set.
    pub row: &'a TalkRow,
    /// What the others would choose. They follow the row.
    pub votes: &'a Votes,
    /// The character of the player at this machine.
    pub me: FormId,
    /// The characters of all players who are here, with what they are called.
    pub players: &'a BTreeMap<FormId, String>,
    /// The forms, for the texts of the lines and the answers.
    pub forms: Forms<'a>,
}

/// What the player at this machine can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// He leads, or nobody does and there is nobody else.
    Leads,
    /// Nobody leads, and the first who answers does from then on.
    CanLead,
    /// Somebody else leads.
    Votes,
}

impl Talk<'_> {
    fn is_alone(&self) -> bool {
        let mut all = self.players.keys().chain(&self.row.leader);
        all.all(|player| *player == self.me)
    }

    fn role(&self) -> Role {
        match self.row.leader {
            Some(leader) if leader != self.me => Role::Votes,
            None if !self.is_alone() => Role::CanLead,
            _ => Role::Leads,
        }
    }

    /// The answers in the order of the row. A topic that is there twice is one answer.
    fn answers(&self) -> impl Iterator<Item = &Answer> {
        let mut topics = BTreeSet::new();
        let answers = self.row.answers.iter();
        answers.filter(move |answer| topics.insert(answer.topic))
    }
}

/// What a press can hit.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Offer {
    speaker: FormId,
    turn: u32,
    leader: Option<FormId>,
    line: Option<FormId>,
    answers: Vec<FormId>,
    /// How many are here. Each has a line, so another number of them moves what is on the screen.
    players: usize,
}

impl Offer {
    fn of(talk: &Talk<'_>) -> Self {
        Self {
            speaker: talk.speaker,
            turn: talk.row.turn,
            leader: talk.row.leader,
            line: talk.row.line,
            answers: talk.answers().map(|answer| answer.topic).collect(),
            players: talk.players.len(),
        }
    }
}

/// What the player has seen of the conversation: the last line, and since when he can do what he can do now. It is no
/// state of the game, and an empty one is right at any time.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    offer: Option<Offer>,
    since: Duration,
    said: Option<FormId>,
}

impl Seen {
    /// Follows the conversation. Call it in every frame before [`menu`]. `now` is the time since any moment, from a clock
    /// that goes on while the world rests.
    pub fn follow(&mut self, talk: &Talk<'_>, now: Duration) {
        let offer = Offer::of(talk);
        if self.offer.as_ref() == Some(&offer) {
            return;
        }
        // A conversation with the same person begins again at the first turn.
        let goes_on = self
            .offer
            .as_ref()
            .is_some_and(|before| before.speaker == offer.speaker && before.turn <= offer.turn);
        if offer.line.is_some() || !goes_on {
            self.said = offer.line;
        }
        self.offer = Some(offer);
        self.since = now;
    }

    /// Whether the player cannot know yet what a press would hit.
    fn is_new(&self, talk: &Talk<'_>, now: Duration) -> bool {
        self.offer.as_ref() != Some(&Offer::of(talk)) || now.saturating_sub(self.since) < MOMENT
    }
}

/// What the player at this machine wants, for the conversation and the turn that he saw. Whoever does it hands both on,
/// so that a wish that comes too late hits nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wish {
    /// The one who spoke.
    pub speaker: FormId,
    /// The number of the turn.
    pub turn: u32,
    /// What he wants.
    pub what: What,
}

/// What a player can want in a conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// The answer with this topic is given. The command `choose`.
    Choose(FormId),
    /// This player would give the answer with this topic. It is no command: it goes into the [`Votes`] of each machine.
    Vote(FormId),
    /// The rest of the line is skipped. The command `over`.
    Skip,
    /// The conversation ends without an answer. The command `stop`.
    Stop,
    /// This player, who does not lead, wants that. The command `enough`.
    Enough,
    /// The pause menu comes up over the conversation.
    Pause,
}

/// The names of the actions, and of their values.
const CHOOSE: &str = "talk.choose";
const VOTE: &str = "talk.vote";
const SKIP: &str = "talk.skip";
const STOP: &str = "talk.stop";
const ENOUGH: &str = "talk.enough";
const PAUSE: &str = "talk.pause";
/// A step back that comes too early. It is no wish, but without it the host would close the menu.
const TOO_EARLY: &str = "talk.too-early";
const SPEAKER: &str = "speaker";
const TURN: &str = "turn";
const TOPIC: &str = "topic";

impl Wish {
    /// What the player wanted with this answer of the host. Nothing when it is not about a conversation, or when he made
    /// a step back before he could see what there is.
    #[must_use]
    pub fn of(answer: &UiAnswer) -> Option<Self> {
        let Did::Used { action, .. } = &answer.did else {
            return None;
        };
        if answer.owner != Owner::Engine || answer.menu != id() {
            return None;
        }
        let topic = || form(&action.args, TOPIC);
        Some(Self {
            speaker: form(&action.args, SPEAKER)?,
            turn: u32::try_from(whole(&action.args, TURN)?).ok()?,
            what: match action.target.as_str() {
                CHOOSE => What::Choose(topic()?),
                VOTE => What::Vote(topic()?),
                SKIP => What::Skip,
                STOP => What::Stop,
                ENOUGH => What::Enough,
                PAUSE => What::Pause,
                _ => return None,
            },
        })
    }

    fn action(self) -> UiAction {
        let (name, topic) = match self.what {
            What::Choose(topic) => (CHOOSE, Some(topic)),
            What::Vote(topic) => (VOTE, Some(topic)),
            What::Skip => (SKIP, None),
            What::Stop => (STOP, None),
            What::Enough => (ENOUGH, None),
            What::Pause => (PAUSE, None),
        };
        let action = UiAction::new(name).with(TURN, i64::from(self.turn));
        let action = action.with(SPEAKER, number(self.speaker));
        match topic {
            Some(topic) => action.with(TOPIC, number(topic)),
            None => action,
        }
    }
}

/// An id as a value of an action. All of them are far below the largest number.
fn number(form: FormId) -> i64 {
    i64::try_from(form.as_u64()).unwrap_or_default()
}

fn whole(values: &Values, name: &str) -> Option<i64> {
    match values.get(name) {
        Some(Value::Int(number)) => Some(*number),
        _ => None,
    }
}

fn form(values: &Values, name: &str) -> Option<FormId> {
    let number = u64::try_from(whole(values, name)?).ok()?;
    FormId::from_u64(number).ok()
}

/// The menu. When something else can be pressed than before, presses count only after a [`MOMENT`], and until then it looks
/// the same. So call it in every frame, and give the host the new one when it is another.
#[must_use]
pub fn menu(texts: &Texts, talk: &Talk<'_>, seen: &Seen, now: Duration) -> UiModel {
    let draft = Draft {
        texts,
        talk,
        role: talk.role(),
        is_new: seen.is_new(talk, now),
    };
    let mut parts = vec![text("speaker", Look::Plain, &draft.name(Some(talk.name)))];
    if talk.row.answers.is_empty() {
        // The line is what a press skips. It stands where the answers come, so the first of them has the focus then.
        // Between a choice and the next line nothing is said for a moment, and the last line stays.
        let skips = talk.row.line.is_some() && draft.role != Role::Votes;
        let said = draft.said(talk.row.line.or(seen.said)).join("\n");
        let said = if said.is_empty() {
            texts.no_words.to_owned()
        } else {
            fits(&said)
        };
        let line = draft.press("line", &said, skips.then_some(What::Skip));
        parts.push(column("answers", [line]));
    } else {
        let said = draft.said(seen.said).into_iter().enumerate();
        parts.extend(said.map(|(at, said)| text(&format!("said {at}"), Look::Plain, &fits(said))));
        parts.push(column("answers", draft.answers()));
    }
    parts.extend(draft.others());
    // Each turn has a list of its own, so a new line is seen from its start.
    let id_of_list = format!("talk {} {}", talk.speaker, talk.row.turn);
    let mut all = vec![list(&id_of_list, parts)];
    if !talk.is_alone() {
        all.push(draft.last());
    }
    let back = match draft.role {
        _ if draft.is_new => UiAction::new(TOO_EARLY),
        Role::Leads => draft.wish(What::Stop),
        Role::CanLead | Role::Votes => draft.wish(What::Enough),
    };
    UiModel::new(id(), column("all", all).does(back)).drawn_by(PICTURE)
}

struct Draft<'a> {
    texts: &'a Texts,
    talk: &'a Talk<'a>,
    role: Role,
    is_new: bool,
}

impl<'a> Draft<'a> {
    fn wish(&self, what: What) -> UiAction {
        let (speaker, turn) = (self.talk.speaker, self.talk.row.turn);
        Wish {
            speaker,
            turn,
            what,
        }
        .action()
    }

    /// A button. As long as it is new nothing happens with it, and it looks and has the focus like any other.
    fn press(&self, id: &str, on_it: &str, what: Option<What>) -> Branch {
        match what.filter(|_| !self.is_new) {
            Some(what) => button(id, on_it, self.wish(what)),
            None => Branch::new(id, "button", on_it),
        }
    }

    fn name(&self, name: Option<&str>) -> String {
        let name = short(name.unwrap_or_default());
        if name.is_empty() {
            return self.texts.somebody.to_owned();
        }
        name
    }

    fn player(&self, player: FormId) -> String {
        if player == self.talk.me {
            return self.texts.you.to_owned();
        }
        self.name(self.talk.players.get(&player).map(String::as_str))
    }

    /// The texts of a line, one after the other.
    fn said(&self, line: Option<FormId>) -> Vec<&'a str> {
        let line = line.and_then(|line| self.talk.forms.get::<Line>(line));
        let texts = line.map_or(&[][..], |line| &line.responses).iter();
        let texts = texts.map(|text| text.as_str().trim());
        texts.filter(|text| !text.is_empty()).collect()
    }

    /// The number of each answer is there for the votes, so who is alone sees none.
    fn answers(&self) -> Vec<Branch> {
        let turn = self.talk.row.turn;
        let answers = self.talk.answers().zip(1..);
        let answers = answers.map(|(answer, number)| {
            let said = answer
                .text(self.talk.forms)
                .map(|text| text.as_str().trim());
            let said = said.filter(|said| !said.is_empty());
            let mut said = fits(said.unwrap_or(self.texts.no_words));
            if !self.talk.is_alone() {
                said = format!("{number}. {said}");
            }
            let what = match self.role {
                Role::Votes => What::Vote(answer.topic),
                Role::Leads | Role::CanLead => What::Choose(answer.topic),
            };
            // Its name says of which turn it is, so nothing of a turn is taken for something of the next.
            let id = format!("answer {} {turn}", answer.topic);
            let part = self.press(&id, &said, Some(what));
            match self.about(answer.topic) {
                Some(about) => part.about(&fits(&about)),
                None => part,
            }
        });
        answers.collect()
    }

    /// What is said about the answer that has the focus: what a press is, and who voted for it.
    fn about(&self, topic: FormId) -> Option<String> {
        let texts = self.texts;
        if self.talk.is_alone() {
            return None;
        }
        if self.role == Role::CanLead {
            return Some(texts.who_answers_leads.to_owned());
        }
        let names: Vec<_> = self
            .talk
            .votes
            .of(topic)
            .map(|by| self.player(by))
            .collect();
        let votes = if names.is_empty() {
            texts.no_votes.to_owned()
        } else {
            filled(texts.votes, &[("names", &names.join(", "))])
        };
        if self.role == Role::Leads {
            return Some(votes);
        }
        let leader = self.leader();
        let vote = filled(texts.is_a_vote, &[("name", &leader)]);
        Some(format!("{vote} {votes}"))
    }

    fn leader(&self) -> String {
        let leader = self.talk.row.leader;
        leader.map_or_else(|| self.name(None), |leader| self.player(leader))
    }

    /// Who leads, and a line for each of the others with what he would answer. There are as many lines whatever they
    /// do, so nothing moves when a vote comes.
    fn others(&self) -> Vec<Branch> {
        let Self { texts, talk, .. } = *self;
        if talk.is_alone() {
            return Vec::new();
        }
        let leads = match self.role {
            Role::Leads => texts.you_lead.to_owned(),
            Role::CanLead => texts.nobody_leads.to_owned(),
            Role::Votes => filled(texts.leads, &[("name", &self.leader())]),
        };
        let leads = text("leads", Look::Plain, &leads);
        let others = talk.players.keys();
        let others = others.filter(|player| talk.row.leader != Some(**player));
        let others = others.map(|player| {
            let votes = |answer: &Answer| talk.votes.of(answer.topic).any(|by| by == *player);
            let vote = talk.answers().position(votes);
            let does = match vote {
                _ if talk.row.enough.contains(player) => texts.has_enough.to_owned(),
                Some(at) => filled(texts.votes_for, &[("number", &(at + 1).to_string())]),
                None if self.role == Role::CanLead || talk.row.answers.is_empty() => {
                    texts.listens.to_owned()
                }
                None => texts.no_vote.to_owned(),
            };
            let words = [("name", &*self.player(*player)), ("does", &*does)];
            let line = filled(texts.player_does, &words);
            text(&format!("player {player}"), Look::Plain, &line)
        });
        [leads].into_iter().chain(others).collect()
    }

    /// How a player gets out, and to the pause menu, because a step back is something else here.
    fn last(&self) -> Branch {
        let texts = self.texts;
        let leave = if self.role == Role::Leads {
            let end = self.press("leave", texts.end_talk, Some(What::Stop));
            end.about(texts.end_talk_about)
        } else {
            let has_enough = self.talk.row.enough.contains(&self.talk.me);
            let enough = if has_enough {
                self.press("leave", texts.you_have_enough, None)
            } else {
                self.press("leave", texts.i_have_enough, Some(What::Enough))
            };
            enough.about(texts.enough_about)
        };
        let pause = self.press("pause", texts.menu, Some(What::Pause));
        row("last", [leave, pause])
    }
}

/// A text as far as a part can hold it, with room for the number before it. The text of a line can be a bit longer, and
/// then the whole menu would be refused.
fn fits(text: &str) -> String {
    const ROOM: usize = 20;
    let most = Limits::OF_THE_ENGINE.text - ROOM;
    if text.len() <= most {
        return text.to_owned();
    }
    let end = text.floor_char_boundary(most - '\u{2026}'.len_utf8());
    format!("{}\u{2026}", &text[..end])
}

#[cfg(test)]
#[path = "conversation/tests.rs"]
mod tests;
