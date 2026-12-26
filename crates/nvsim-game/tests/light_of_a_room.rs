// SPDX-License-Identifier: GPL-3.0-only

//! The light of a made-up room in the joined game: a script changes it with the functions of the light, somebody comes
//! in, the lamp is switched off, and a save keeps it all. It needs the scripts, the world, the people and the light at once, so
//! no lower level can show it.

mod place;

use nvdata_script::{Catalogue, SYNTHETIC_OPCODES_FROM};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::PeerId;
use nvsim_light::stores::near::{HANGING, HangingLamp, ROOMS};
use nvsim_script::FunctionTable;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::script::{Arg, Line, On, Script, scripted};
use nvsim_testkit::{CellSpec, Plugins, cell, inner_cells, placed};
use nvsim_world::commands::enable;
use nvsim_world::{Space, WorldCommand};

use place::{Played, of};

/// A room with a lamp and a stone. The stone has the script.
const ROOM: u32 = 0x10;
const LAMP: u32 = 0x40;
const HANGS: u32 = 0x30;
const STONE: u32 = 0x31;
const SCRIPT: u32 = 0x20;
/// The functions that the script calls. The place in this list is the made-up number of each.
const CALLED: [&str; 3] = [
    "SetRadius",
    "SetLightTraitNumeric",
    "SetInteriorLightingTraitNumeric",
];

fn number(name: &str) -> u16 {
    let place = CALLED.iter().position(|one| *one == name).unwrap();
    let first = usize::try_from(SYNTHETIC_OPCODES_FROM).unwrap() + 0x50;
    u16::try_from(first + place).unwrap()
}

/// The functions of the light with made-up numbers, because no page gives the numbers.
fn functions() -> FunctionTable {
    let mut groups = Catalogue::builtin().unwrap().groups().to_vec();
    for row in groups.iter_mut().flat_map(|group| &mut group.functions) {
        let is_called = CALLED.contains(&row.name.as_str());
        row.opcode = is_called.then(|| number(&row.name).into());
    }
    let mut table = FunctionTable::new(Catalogue::from_groups(groups), &WITH_A_TRAIT);
    nvsim_light::functions::register(&mut table);
    table
}

fn plugins() -> Plugins {
    let form = |local| Arg::Ref(On::Form(local));
    let call = |on, name, args: &[Arg]| Line::Call(on, number(name), args.to_vec());
    let script = Script::new().block(
        GAME_MODE,
        [
            call(On::Form(HANGS), "SetRadius", &[Arg::Float(77.0)]),
            // The green of the lamp, for every place where it hangs.
            call(
                On::Own,
                "SetLightTraitNumeric",
                &[form(LAMP), Arg::Int(2), Arg::Float(9.0)],
            ),
            // Where the fog of the room ends.
            call(
                On::Own,
                "SetInteriorLightingTraitNumeric",
                &[form(ROOM), Arg::Int(13), Arg::Float(500.0)],
            ),
        ],
    );
    let stands = vec![
        placed(HANGS, LAMP, [0.0, 0.0, 200.0]),
        placed(STONE, 7, [0.0; 3]),
    ];
    let room = CellSpec::new(cell(ROOM, None).sub(b"XCLL", &[0; 40]), stands);
    let lamp = RecordSpec::new(b"LIGH", LAMP).sub(b"DATA", &[0; 32]);
    let file = PluginFile::new()
        .group(GroupSpec::top(b"SCPT").record(script.record(SCRIPT)))
        .group(GroupSpec::top(b"WEAP").record(scripted(7, SCRIPT)))
        .group(GroupSpec::top(b"NPC_").record(RecordSpec::new(b"NPC_", 8)))
        .group(GroupSpec::top(b"LIGH").record(lamp))
        .group(inner_cells(vec![room]));
    Plugins::from_files(&[("Base.esm", file)])
}

fn start(plugins: &Plugins) -> Played {
    Played::start(plugins, functions())
}

/// The lamp of the room as whoever draws gets it.
fn hangs(game: &Played) -> Option<HangingLamp> {
    game.stores().get(HANGING).get(of(HANGS)).copied()
}

#[test]
fn a_script_changes_the_light_of_a_room_that_somebody_goes_into_and_a_save_keeps_it() {
    let plugins = plugins();
    let mut game = start(&plugins);
    game.ticks(1);
    assert_eq!(hangs(&game), None, "nobody is there");
    assert_eq!(game.stores().get(ROOMS).iter().count(), 0);

    game.lab(ActorCommand::from(join::Command {
        player: PeerId(0),
        character: CharacterId(1),
        base: of(8),
        space: Space::Inside(of(ROOM)),
        at: [0.0; 3],
        around: 0,
    }));
    let lamp = hangs(&game).expect("somebody came in");
    assert_eq!(lamp.shines.radius.to_bits(), 77_f32.to_bits());
    assert_eq!(lamp.shines.colour, [0, 9, 0]);
    assert!(lamp.is_on);
    let light = |game: &Played| game.stores().get(ROOMS).get(of(ROOM)).unwrap().light;
    let fog = |game: &Played| light(game).unwrap().fog_far;
    assert_eq!(fog(&game).to_bits(), 500_f32.to_bits());

    // A command of this very tick counts in this very tick.
    game.lab(WorldCommand::from(enable::Command {
        reference: of(HANGS),
        on: false,
    }));
    assert!(!hangs(&game).unwrap().is_on);

    let loaded = game.loaded(start(&plugins));
    assert_eq!(loaded.digests(), game.digests());
    let after = |mut game: Played| {
        game.ticks(3);
        game.digests()
    };
    assert_eq!(after(loaded), after(game));
}
