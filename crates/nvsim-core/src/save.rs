// SPDX-License-Identifier: GPL-3.0-only

//! What the core keeps in a save, and what it asks of the domains.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use nvdata_resolve::FormId;
use nvsim_save::{SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys};

use crate::command::{CommandEnvelope, CommandSource, Inbox};
use crate::event::EventSeq;
use crate::ids::{ModId, PeerId, Tick};
use crate::stores::Stores;

/// The latest tick and the highest number of an event that a save can have. No game gets there, and what a game adds
/// to them after a load never overflows.
const LAST: u64 = u64::MAX / 2;

/// A command that can wait in a save.
///
/// Each command is one file in the crate of its domain and says there how it is written. The enum of a domain writes
/// the name of the file first, so a command keeps its meaning when a file is added.
pub trait SaveCommand: Sized {
    /// Writes the command, a form with [`write_named`].
    ///
    /// # Errors
    ///
    /// Returns the first error of `out`.
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError>;

    /// Reads what [`SaveCommand::write`] wrote. `version` is that of the section `core`, which rises when the bytes of
    /// a command change.
    ///
    /// # Errors
    ///
    /// Returns the first error of `input`, and [`SectionReader::wrong`] for a value that cannot be.
    fn read(
        version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError>;
}

/// Writes a form that a command names. Whoever sent the command can have named anything, so an id that is of no plugin
/// is no error here. The command is refused in its tick.
///
/// # Errors
///
/// Returns the error of [`SectionWriter::form`].
pub fn write_named(
    id: FormId,
    keys: &SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    let key = keys.to_stable(id).ok();
    out.bool(key.is_some());
    key.map_or(Ok(()), |key| out.form(&key))
}

/// Reads what [`write_named`] wrote. A form whose plugin is gone becomes [`FormId::MAX`], which no form has, so the
/// command that names it is still there, and its sender gets an answer.
///
/// # Errors
///
/// Returns the error of [`SectionReader::form`].
pub fn read_named(
    input: &mut SectionReader<'_>,
    keys: &SessionKeys<'_>,
) -> Result<FormId, SaveError> {
    let id = if input.bool()? {
        keys.from_stable(&input.form()?)
    } else {
        None
    };
    Ok(id.unwrap_or(FormId::MAX))
}

/// What one domain keeps in a save. The section of the domain implements it.
///
/// It exists so that whoever joins the domains can save and load each of them in the same way.
pub trait DomainSection: SaveSection<State = Self> + Default {
    /// What a save of this state holds. `asleep` is what [`DomainSection::restore`] gave back when this game was
    /// loaded, or the default in a new game.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::UnknownForm`] when the state has a form that is not of the session of `keys`.
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError>;

    /// Puts the state of a save into stores that a [`Start`](crate::Start) has just filled.
    ///
    /// Returns what has no place now, because its plugin is missing or no longer has the form. It is asleep: hand it to
    /// [`DomainSection::of`] with every save, and it is back when the plugin is.
    #[must_use = "what is asleep is lost when the next save is made without it"]
    fn restore(self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self;
}

/// The section `core`: what the loop needs to go on where it was. [`SimLoop::core`](crate::SimLoop::core) makes it, and
/// [`SimLoop::load`](crate::SimLoop::load) takes it.
#[derive(Debug, Clone)]
pub struct CoreSection<C> {
    /// The commands that wait and the numbers that were taken. Its next tick is the one after the last that was made.
    pub(crate) inbox: Inbox<C>,
    pub(crate) per_second: NonZeroU32,
    pub(crate) next_event: EventSeq,
}

impl<C> CoreSection<C> {
    /// The last tick that was made.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        Tick(self.inbox.next_tick().0 - 1)
    }
}

/// Version 1 is the last tick, the rate as a `u32` and the number of the next event, then two lists. An item of the
/// first is a source and the highest number that was taken from it. An item of the second is a command that waits: its
/// tick, its source, its number and what [`SaveCommand::write`] writes.
impl<C: SaveCommand> SaveSection for CoreSection<C> {
    type State = Self;
    const ID: SectionId = SectionId::CORE;
    const VERSION: u32 = 1;

    fn write(
        state: &Self,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.u64(state.tick().0);
        out.u32(state.per_second.get());
        out.u64(state.next_event.0);
        out.list(state.inbox.highest(), |out, (source, seq)| {
            write_source(source, out)?;
            out.u64(seq);
            Ok(())
        })?;
        let mut waiting: Vec<_> = state.inbox.waiting().collect();
        waiting.sort_by(|a, b| place(a).cmp(&place(b)));
        out.list(waiting, |out, envelope| {
            out.u64(envelope.tick.0);
            write_source(&envelope.source, out)?;
            out.u64(envelope.seq);
            envelope.command.write(keys, out)
        })
    }

    fn read(
        version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let tick = Tick(counted(input, "tick")?);
        let per_second = NonZeroU32::new(input.u32()?)
            .ok_or_else(|| input.wrong("a second cannot have 0 ticks"))?;
        let next_event = EventSeq(counted(input, "event")?);
        let mut highest: BTreeMap<CommandSource, u64> = BTreeMap::new();
        input.list(|input| {
            let (source, seq) = (read_source(input)?, input.u64()?);
            if highest
                .last_key_value()
                .is_some_and(|(last, _)| *last >= source)
            {
                return Err(input.wrong(format!("{source:?} is not in its place")));
            }
            highest.insert(source, seq);
            Ok(())
        })?;
        let mut waiting: Vec<CommandEnvelope<C>> = Vec::new();
        input.list(|input| {
            let envelope = CommandEnvelope {
                tick: Tick(input.u64()?),
                source: read_source(input)?,
                seq: input.u64()?,
                command: C::read(version, input, keys)?,
            };
            // A command is taken before it waits, and it waits for a tick that was not made.
            let taken = highest
                .get(&envelope.source)
                .is_some_and(|highest| envelope.seq <= *highest);
            let in_place = waiting
                .last()
                .is_none_or(|before| place(before) < place(&envelope));
            if !taken || !in_place || envelope.tick <= tick {
                return Err(input.wrong(format!(
                    "the command {} of {:?} cannot wait for tick {}",
                    envelope.seq, envelope.source, envelope.tick
                )));
            }
            waiting.push(envelope);
            Ok(())
        })?;
        Ok(Self {
            inbox: Inbox::restore(tick.next(), highest, waiting),
            per_second,
            next_event,
        })
    }
}

/// The place of a waiting command in a save. The order of arrival is not kept, because nothing depends on it.
fn place<C>(envelope: &CommandEnvelope<C>) -> (Tick, &CommandSource, u64) {
    (envelope.tick, &envelope.source, envelope.seq)
}

fn counted(input: &mut SectionReader<'_>, what: &str) -> Result<u64, SaveError> {
    let number = input.u64()?;
    if number > LAST {
        return Err(input.wrong(format!("no game gets to {what} {number}")));
    }
    Ok(number)
}

fn write_source(source: &CommandSource, out: &mut SectionWriter) -> Result<(), SaveError> {
    match source {
        CommandSource::Input => out.u8(0),
        CommandSource::Peer(peer) => {
            out.u8(1);
            out.u16(peer.0);
        }
        CommandSource::CodeMod(id) => {
            out.u8(2);
            out.text(id.as_str())?;
        }
        CommandSource::DllHost(id) => {
            out.u8(3);
            out.text(id.as_str())?;
        }
        CommandSource::Console => out.u8(4),
        CommandSource::Lab => out.u8(5),
        CommandSource::Editor => out.u8(6),
    }
    Ok(())
}

fn read_source(input: &mut SectionReader<'_>) -> Result<CommandSource, SaveError> {
    Ok(match input.u8()? {
        0 => CommandSource::Input,
        1 => CommandSource::Peer(PeerId(input.u16()?)),
        2 => CommandSource::CodeMod(read_mod(input)?),
        3 => CommandSource::DllHost(read_mod(input)?),
        4 => CommandSource::Console,
        5 => CommandSource::Lab,
        6 => CommandSource::Editor,
        other => return Err(input.wrong(format!("{other} is no source of commands"))),
    })
}

fn read_mod(input: &mut SectionReader<'_>) -> Result<ModId, SaveError> {
    let id = input.text()?.parse();
    id.map_err(|_| input.wrong("a text is not the id of a mod"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Order, from};
    use nvdata_resolve::LoadOrder;
    use nvsim_save::{SaveFile, SaveHeader, Section};
    use proptest::prelude::*;

    type Core = CoreSection<Order>;

    fn empty() -> SaveFile {
        SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: Vec::new(),
            tick: 0,
        })
    }

    fn written(core: &Core) -> Vec<u8> {
        let mut save = empty();
        save.put::<Core>(core, &SessionKeys::new(&LoadOrder::default()))
            .unwrap();
        save.section(&Core::ID).unwrap().body().to_vec()
    }

    fn read(bytes: &[u8]) -> Result<Core, SaveError> {
        let mut save = empty();
        save.insert(Section::new(Core::ID, 1, bytes.to_vec()));
        let read = save.get::<Core>(&SessionKeys::new(&LoadOrder::default()));
        read.map(Option::unwrap)
    }

    /// After tick 7. Something was taken from every source, and the lab and a mod wait.
    fn core() -> Core {
        let id = |id: &str| id.parse::<ModId>().unwrap();
        let sources = [
            CommandSource::Input,
            CommandSource::Peer(PeerId(3)),
            CommandSource::CodeMod(id("a")),
            CommandSource::DllHost(id("b-2")),
            CommandSource::Console,
            CommandSource::Lab,
            CommandSource::Editor,
        ];
        let waiting = [
            from(CommandSource::Lab, 5, 9, Order::Remove(1)),
            from(CommandSource::Lab, 4, 8, Order::Set(1, 2)),
            from(CommandSource::CodeMod(id("a")), 5, 8, Order::Add(2, 3)),
        ];
        CoreSection {
            inbox: Inbox::restore(Tick(8), sources.map(|source| (source, 5)), waiting),
            per_second: NonZeroU32::new(60).unwrap(),
            next_event: EventSeq(11),
        }
    }

    #[test]
    fn the_section_has_these_bytes() {
        let five: &[u8] = &[5, 0, 0, 0, 0, 0, 0, 0];
        let expected = [
            &[7, 0, 0, 0, 0, 0, 0, 0][..],            // Tick 7,
            &[60, 0, 0, 0],                           // 60 ticks in a second,
            &[11, 0, 0, 0, 0, 0, 0, 0],               // and event 11 is the next.
            &[7, 0, 0, 0],             // Seven sources, each with its highest number:
            &[0],                      // the player,
            five,                      //
            &[1, 3, 0],                // player 3 of the session,
            five,                      //
            &[2, 1, 0, 0, 0, b'a'],    // the code mod `a`,
            five,                      //
            &[3, 3, 0, 0, 0],          // the DLL of
            b"b-2",                    // `b-2`,
            five,                      //
            &[4],                      // the console,
            five,                      //
            &[5],                      // the lab,
            five,                      //
            &[6],                      // and the editor.
            five,                      //
            &[3, 0, 0, 0],             // Three commands wait:
            &[8, 0, 0, 0, 0, 0, 0, 0], // for tick 8
            &[2, 1, 0, 0, 0, b'a'],    // one of the mod,
            five,                      // its number 5,
            &[1, 2, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0], // which adds 3 to the count of 2;
            &[8, 0, 0, 0, 0, 0, 0, 0], // for tick 8
            &[5, 4, 0, 0, 0, 0, 0, 0, 0], // number 4 of the lab,
            &[0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0], // which sets the count of 1 to 2;
            &[9, 0, 0, 0, 0, 0, 0, 0], // and for tick 9
            &[5, 5, 0, 0, 0, 0, 0, 0, 0], // number 5 of the lab,
            &[2, 1, 0, 0, 0],          // which removes the count of 1.
        ];
        let bytes = written(&core());
        assert_eq!(bytes, expected.concat());
        assert_eq!(written(&read(&bytes).unwrap()), bytes);
    }

    #[test]
    fn a_section_that_no_game_can_have_is_refused() {
        let told = |spoil: &dyn Fn(&mut Core)| {
            let mut core = core();
            spoil(&mut core);
            read(&written(&core)).unwrap_err().to_string()
        };
        let waits = |core: &mut Core, seq, tick| {
            let highest: Vec<_> = core
                .inbox
                .highest()
                .map(|(source, seq)| (source.clone(), seq))
                .collect();
            let waiting = [from(CommandSource::Lab, seq, tick, Order::Remove(1))];
            core.inbox = Inbox::restore(core.inbox.next_tick(), highest, waiting);
        };
        let bytes = written(&core());
        // What stands in the bytes at the only place with `old` becomes `new`.
        let changed = |old: &[u8], new: &[u8]| {
            let found: Vec<_> = (0..bytes.len())
                .filter(|at| bytes[*at..].starts_with(old))
                .collect();
            let [at] = found[..] else {
                panic!("{old:?} is at {found:?}")
            };
            let mut bytes = bytes.clone();
            bytes.splice(at..at + old.len(), new.iter().copied());
            read(&bytes).unwrap_err().to_string()
        };
        let far = Tick(LAST + 2);
        let cases = [
            (
                told(&|core| core.inbox = Inbox::new(far)),
                "no game gets to tick",
            ),
            (
                told(&|core| core.next_event = EventSeq(LAST + 1)),
                "no game gets to event",
            ),
            (
                told(&|core| waits(core, 6, 8)),
                "the command 6 of Lab cannot wait",
            ),
            (told(&|core| waits(core, 5, 7)), "cannot wait for tick 7"),
            (
                changed(&[60, 0, 0, 0], &[0; 4]),
                "a second cannot have 0 ticks",
            ),
            (changed(b"b-2", b"B-2"), "a text is not the id of a mod"),
            // The editor becomes something else, then the console once more.
            (
                changed(&[6, 5, 0, 0], &[7, 5, 0, 0]),
                "7 is no source of commands",
            ),
            (
                changed(&[6, 5, 0, 0], &[4, 5, 0, 0]),
                "Console is not in its place",
            ),
            // The command of tick 9 becomes one of tick 8, with the number of the one before it.
            (
                changed(
                    &[9, 0, 0, 0, 0, 0, 0, 0, 5, 5],
                    &[8, 0, 0, 0, 0, 0, 0, 0, 5, 4],
                ),
                "the command 4 of Lab cannot wait",
            ),
        ];
        for (error, expected) in cases {
            assert!(error.contains(expected), "{error}");
        }
    }

    /// A section that is one form, as a command names it.
    struct Named;

    impl SaveSection for Named {
        type State = FormId;
        const ID: SectionId = SectionId::new("named");
        const VERSION: u32 = 1;

        fn write(
            id: &FormId,
            keys: &SessionKeys<'_>,
            out: &mut SectionWriter,
        ) -> Result<(), SaveError> {
            write_named(*id, keys, out)
        }

        fn read(
            _: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<FormId, SaveError> {
            read_named(input, keys)
        }
    }

    #[test]
    fn a_form_that_a_command_names_can_be_anything() {
        let order = |name| LoadOrder::from_names([name]).unwrap();
        let (here, elsewhere) = (order("Doors.esp"), order("Lamps.esp"));
        let through = |id: FormId, to: &LoadOrder| {
            let mut save = empty();
            save.put::<Named>(&id, &SessionKeys::new(&here)).unwrap();
            save.get::<Named>(&SessionKeys::new(to)).unwrap().unwrap()
        };
        let door = FormId::from_parts(0, 5).unwrap();
        let made = FormId::run_time(door.local());
        assert_eq!(through(door, &here), door);
        assert_eq!(through(door, &elsewhere), FormId::MAX);
        assert_eq!(through(made, &elsewhere), made);
        for nowhere in [FormId::from_parts(4, 5).unwrap(), FormId::MAX] {
            assert_eq!(through(nowhere, &here), FormId::MAX);
        }
    }

    proptest! {
        #[test]
        fn changed_bytes_are_refused_or_mean_what_they_say(
            changes in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..6),
            left_out in 0_usize..3,
        ) {
            let mut bytes = written(&core());
            for (at, value) in &changes {
                let at = at.index(bytes.len());
                bytes[at] = *value;
            }
            bytes.truncate(bytes.len() - left_out);
            if let Ok(core) = read(&bytes) {
                prop_assert_eq!(written(&core), bytes);
            }
        }
    }
}
