// SPDX-License-Identifier: GPL-3.0-only

//! The sample mod of the SDK in the made-up game, through a save and a load.

use nvsim_script::Value;

use crate::data::{Game, Start};
use crate::made_up::Files;
use crate::native::Native;
use crate::visits::{MANIFEST, Visits};
use crate::watched::Watched;

/// Visits the mod in one tick, and gives what it got back and what the log says after it.
fn visit(game: &mut Game, more: i64) -> (Vec<String>, Vec<String>) {
    game.tick(&[("visits:Visit", Value::Int(more))]);
    (game.saw(), std::mem::take(&mut game.notes))
}

/// Plays with this program of the mod in this runtime.
pub fn play(runtime: impl Fn() -> Watched, program: &[u8]) {
    let profile: [Files<'_>; 1] = [(MANIFEST.to_owned(), program)];
    let mut game = Game::on(&mut runtime(), &Start::of(&profile));
    assert_eq!(game.open(&[]), []);
    game.tick(&[]);
    let read = |visits: i64| format!("visits: ModDataInt = Int({visits})");
    let sent = |ticket: i32| format!("visits: SetModDataInt = ticket {ticket}");
    let said = |line: &str| format!("[visits] {line}");

    let (saw, notes) = visit(&mut game, 1);
    assert_eq!(saw, [read(0), sent(2)]);
    assert_eq!(notes, [said("0 visits, and 1 more under ticket 2")]);
    // The number is kept with the next tick. The mod reads the one before until then.
    let (saw, notes) = visit(&mut game, 5);
    let told = "visits: tick 3; ticket 2 applied in 3".to_owned();
    assert_eq!(saw, [read(0), sent(3), told]);
    assert_eq!(
        notes,
        [
            said("0 visits, and 5 more under ticket 3"),
            said("ticket 2 was kept in tick 3")
        ]
    );
    assert_eq!(game.visits("visits"), Some(1));

    let mut loaded = Game::on(&mut runtime(), &Start::of(&profile));
    loaded.load(&game.save());
    assert_eq!(loaded.open(&[]), []);
    // The last visit was on its way when the game was saved, and it is kept too.
    loaded.tick(&[]);
    let told = "visits: tick 4; ticket 3 applied in 4; missing";
    assert_eq!(loaded.saw(), [told]);
    let (saw, _) = visit(&mut loaded, 1);
    assert_eq!(saw[0], read(5));
    loaded.tick(&[]);
    assert_eq!(loaded.visits("visits"), Some(6));
}

#[test]
fn the_sample_mod_reads_sends_hears_the_answer_and_goes_on_after_a_load() {
    play(
        || Watched::around(Box::new(Native::<Visits>::default())),
        b"",
    );
}
