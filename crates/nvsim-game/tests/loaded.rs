// SPDX-License-Identifier: GPL-3.0-only

//! Only the scripts near a player run: which those are while things and players come, go, are carried and go through doors, and
//! that a tick does not look at the others.

mod place;

use std::cell::RefCell;
use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvdata_script::{Catalogue, parse_group};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::rng::Rng;
use nvsim_actors::ActorCommand;
use nvsim_actors::commands::leave;
use nvsim_core::{CommandSource, PeerId, forms_looked_at};
use nvsim_game::Command;
use nvsim_items::commands::{drop, take};
use nvsim_items::{Details, ItemCommand, Thing};
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::stores::variables::VARIABLES;
use nvsim_script::vm::Held;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_script::{FunctionTable, Value};
use nvsim_testkit::records::{WORLD, ground, healthy, joins, joins_in, world};
use nvsim_testkit::script::{Line, On, Script, count, scripted};
use nvsim_testkit::{CellSpec, Plugins, cell, inner_cells, object, placed};
use nvsim_world::commands::{enable, move_, place as put};
use nvsim_world::forms::reference::{all, find};
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::{Space, WorldCommand};

use place::{Played, of};

const SCRIPT: u32 = 0x20;
/// An object with the script, which can be carried, and one that cannot.
const LAMP: u32 = 7;
const LEVER: u32 = 8;
/// An object without a script.
const STONE: u32 = 9;
/// Who the players are. They have the script too.
const PERSON: u32 = 0x50;
/// The references of the plugin. There is a lamp in the first field, a lever in the last one, and a lamp in the room.
const HERE: u32 = 0x60;
const FAR: u32 = 0x61;
const INSIDE: u32 = 0x62;
const ROOM: u32 = 0x40;
/// The references from here on are the many of [`plugins`].
const MANY: u32 = 0x1_0000;
/// The world has so many fields in a row. A player attends two in each direction.
const FIELDS: u8 = 12;

thread_local! {
    /// Whose script ran, one after the other.
    static RAN: RefCell<Vec<FormId>> = const { RefCell::new(Vec::new()) };
}

/// One function, which notes on whom it is called.
fn functions() -> FunctionTable {
    const ROWS: &str = r#"
origin = "example"

[[function]]
name = "MadeUpHere"
opcode = 0xFF50
returns = "nothing"
source = "synthetic"
summary = "Notes the reference that it is called on."
built = true
"#;
    let group = parse_group("example", ROWS).unwrap();
    let mut table = FunctionTable::new(Catalogue::from_groups(vec![group]), &WITH_A_TRAIT);
    table.register("MadeUpHere", |ctx, _| {
        let reference = ctx.reference()?;
        RAN.with_borrow_mut(|ran| ran.push(reference));
        Ok(Value::Nothing)
    });
    assert_eq!(table.problems(), []);
    table
}

/// The middle of a field.
fn field(number: u8) -> [f32; 3] {
    let [x, y] = [f32::from(number) * 4096.0 + 2048.0, 2048.0];
    [x, y, ground([x, y, 0.0])]
}

/// The world with its room, and with so many more levers in the last field. The script counts, and notes whose it is.
fn plugins(more: u32) -> Plugins {
    let here = Line::Call(On::Own, 0xFF50, Vec::new());
    let script = Script::new().int("n").block(GAME_MODE, [count("n"), here]);
    let has_script = |kind| RecordSpec::new(kind, LEVER).sub(b"SCRI", &SCRIPT.to_le_bytes());
    let person = healthy(RecordSpec::new(b"NPC_", PERSON), 100);
    let records = [
        script.record(SCRIPT),
        scripted(LAMP, SCRIPT),
        has_script(b"ACTI"),
        object(STONE),
        person.sub(b"SCRI", &SCRIPT.to_le_bytes()),
    ];
    let others = records.into_iter();
    let others = others.fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let mut fields = vec![Vec::new(); FIELDS.into()];
    fields[0].push(placed(HERE, LAMP, field(0)));
    fields[1].push(placed(0x63, STONE, field(1)));
    let last = FIELDS - 1;
    let far = (0..more).map(|at| placed(MANY + at, LEVER, field(last)));
    fields[usize::from(last)].extend(far);
    fields[usize::from(last)].push(placed(FAR, LEVER, field(last)));
    let room = CellSpec::new(cell(ROOM, None), vec![placed(INSIDE, LAMP, [0.0; 3])]);
    let file = PluginFile::new().group(others).group(world(fields));
    Plugins::from_files(&[("Base.esm", file.group(inner_cells(vec![room])))])
}

fn start(plugins: &Plugins) -> Played {
    Played::start(plugins, functions())
}

/// Every reference that must have its turn now, asked one by one: it is in the world, near a player, and has the script.
fn expected(game: &Played) -> Vec<FormId> {
    let stores = game.stores();
    let forms = stores.forms();
    let near = Near::of(stores.get(CENTRES), stores.get(SIDE));
    let is_loaded = |id: FormId| {
        let position = *stores.get(POSITIONS).get(id)?;
        let space = space_of(forms, stores.get(SPACES), id)?;
        let has_script = find(forms, id)?.base != of(STONE);
        (has_script && near.holds(space, position)).then_some(id)
    };
    let mut ids: Vec<_> = all(forms).filter_map(|(id, _)| is_loaded(id)).collect();
    ids.sort_unstable();
    ids
}

/// Makes a tick, and gives whose script ran in it: exactly the expected ones, in the order of their ids.
fn ran(game: &mut Played) -> Vec<FormId> {
    RAN.take();
    game.tick();
    let ran = RAN.take();
    assert_eq!(ran, expected(game), "tick {}", game.now().0);
    ran
}

/// How far a reference has counted.
fn counted(game: &Played, reference: FormId) -> f64 {
    let kept = game.stores().get(VARIABLES).get(reference);
    match kept.map(|kept| kept.get(1)) {
        None => 0.0,
        Some(Held::Number(number)) => number,
        Some(other) => panic!("{other:?}"),
    }
}

fn moves(reference: FormId, to: [f32; 3]) -> WorldCommand {
    move_::Command { reference, to }.into()
}

fn comes(player: u16, to: u8) -> ActorCommand {
    joins(player, PERSON, field(to))
}

fn comes_into_the_room(player: u16) -> ActorCommand {
    joins_in(ROOM, player, PERSON, [0.0; 3])
}

fn goes(player: u16) -> ActorCommand {
    let player = PeerId(player);
    leave::Command { player }.into()
}

#[test]
fn a_script_stands_still_while_nobody_is_near_and_goes_on_with_what_it_had() {
    let mut game = start(&plugins(0));
    game.ticks(5);
    assert_eq!(counted(&game, of(HERE)), 0.0, "nobody plays");

    game.lab(comes(0, 0));
    game.ticks(9);
    assert_eq!(counted(&game, of(HERE)), 10.0);
    assert_eq!(counted(&game, of(FAR)), 0.0);

    // At the other end of the world.
    let body = game.body(0).unwrap();
    game.lab(moves(body, field(FIELDS - 1)));
    game.ticks(4);
    assert_eq!(counted(&game, of(HERE)), 10.0);
    assert_eq!(counted(&game, of(FAR)), 5.0);

    game.lab(moves(body, field(0)));
    assert_eq!(counted(&game, of(HERE)), 11.0);
    assert_eq!(counted(&game, of(FAR)), 5.0);
    assert_eq!(
        counted(&game, of(INSIDE)),
        0.0,
        "a room is near nothing outside"
    );
    // The player is always near himself.
    assert_eq!(counted(&game, body), 16.0);
}

#[test]
fn two_players_at_two_places_have_the_scripts_of_both() {
    let mut game = start(&plugins(0));
    game.lab(comes(0, 0));
    game.lab(comes(1, FIELDS - 1));
    game.lab(comes_into_the_room(2));
    let bodies = [0, 1, 2].map(|player| game.body(player).unwrap());
    let all = [HERE, FAR, INSIDE].map(of).into_iter().chain(bodies);
    assert_eq!(ran(&mut game), all.collect::<Vec<_>>());

    // Two at one place are near the same things, and each runs once.
    game.lab(moves(bodies[1], field(1)));
    let there = [of(HERE), of(INSIDE)].into_iter().chain(bodies);
    assert_eq!(ran(&mut game), there.collect::<Vec<_>>());

    game.lab(goes(0));
    game.lab(goes(1));
    assert_eq!(ran(&mut game), [of(INSIDE), bodies[2]]);
}

#[test]
fn a_thing_that_is_switched_off_runs_when_it_is_near_only() {
    let mut game = start(&plugins(0));
    game.lab(comes(0, 0));
    for reference in [HERE, FAR].map(of) {
        let on = false;
        game.lab(WorldCommand::from(enable::Command { reference, on }));
    }
    let body = game.body(0).unwrap();
    assert_eq!(ran(&mut game), [of(HERE), body]);
}

#[test]
fn a_thing_that_goes_from_one_cell_to_another_comes_into_its_turn_and_out_of_it() {
    let mut game = start(&plugins(0));
    game.lab(comes(0, 0));
    let body = game.body(0).unwrap();
    // Into the last cell that is near, and into the next one.
    for (to, is_near) in [(2, true), (3, false), (1, true)] {
        game.lab(moves(of(FAR), field(to)));
        let others = [of(HERE)].into_iter().chain(is_near.then_some(of(FAR)));
        let expected: Vec<_> = others.chain([body]).collect();
        assert_eq!(ran(&mut game), expected, "in field {to}");
    }
}

#[test]
fn a_thing_that_somebody_carries_has_no_turn_and_one_that_is_dropped_begins_anew() {
    let mut game = start(&plugins(0));
    game.lab(comes(0, 0));
    let by = game.body(0).unwrap();
    assert_eq!(ran(&mut game), [of(HERE), by]);
    let reference = of(HERE);
    game.lab(ItemCommand::from(take::Command { reference, by }));
    assert_eq!(ran(&mut game), [by]);

    let thing = Thing {
        base: of(LAMP),
        details: Details::default(),
    };
    let drops = drop::Command {
        holder: by,
        thing,
        count: 1,
        at: field(1),
    };
    game.lab(ItemCommand::from(drops));
    let there = ran(&mut game);
    let [player, dropped] = there[..] else {
        panic!("{there:?}")
    };
    assert_eq!(player, by);
    assert_eq!(counted(&game, dropped), 2.0);
}

/// One thing that can happen, by the lab.
fn any(rng: &mut Rng, game: &Played) -> Command {
    let there: Vec<_> = game.stores().get(POSITIONS).iter().collect();
    let place = there.len() - 1;
    let mut some = |below: usize| rng.below(u32::try_from(below).unwrap()) as usize;
    let (reference, _) = there[some(place + 1)];
    let to = field(u8::try_from(some(FIELDS.into())).unwrap());
    let player = u16::try_from(some(3)).unwrap();
    match some(14) {
        0..=4 => moves(reference, to).into(),
        5 => {
            let base = of([LAMP, LEVER, STONE][some(3)]);
            let space = Space::World(of(WORLD));
            WorldCommand::from(put::Command {
                base,
                space,
                at: to,
            })
            .into()
        }
        6 => {
            let on = some(2) == 0;
            WorldCommand::from(enable::Command { reference, on }).into()
        }
        7 => ItemCommand::from(take::Command {
            reference,
            by: game.body(player).unwrap_or(reference),
        })
        .into(),
        8..=10 => goes(player).into(),
        11 => comes_into_the_room(player).into(),
        _ => joins(player, PERSON, to).into(),
    }
}

#[test]
fn whatever_happens_those_near_a_player_run_and_a_save_changes_nothing() {
    let plugins = plugins(0);
    let mut game = start(&plugins);
    let mut rng = Rng::new(763);
    let mut sizes = BTreeSet::new();
    for round in 0..400 {
        for _ in 0..rng.below(3) {
            let command = any(&mut rng, &game);
            game.send(CommandSource::Lab, command);
        }
        sizes.insert(ran(&mut game).len());
        if round % 80 == 40 {
            // Whoever loads has to find out everything anew.
            let mut loaded = game.loaded(start(&plugins));
            for _ in 0..3 {
                assert_eq!(ran(&mut loaded), ran(&mut game));
                assert_eq!(loaded.digests(), game.digests(), "round {round}");
            }
            game = loaded;
        }
    }
    assert!(
        sizes.contains(&0) && sizes.iter().any(|size| *size > 8),
        "{sizes:?}"
    );
}

#[test]
fn a_tick_looks_at_as_many_forms_with_8000_scripts_far_away_as_with_none() {
    let [few, many] = [0, 8_000].map(|count| {
        let mut game = start(&plugins(count));
        game.lab(comes(0, 0));
        // The first ticks find out what is where.
        game.ticks(3);
        let before = forms_looked_at();
        game.ticks(1);
        forms_looked_at() - before
    });
    assert_eq!(many, few);
    assert!(many < 500, "{many}");
}
