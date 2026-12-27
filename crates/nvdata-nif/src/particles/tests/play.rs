// SPDX-License-Identifier: GPL-3.0-only
//! A sequence that moves the particles of its file.

use nvdata_testkit::{covers, ids};

use super::*;
use crate::motion::{Repeat, Sequence, Switch, Target, Track};
use crate::surface::{Changes, SurfaceMotion, Timing};

fn number(value: f32) -> Movement {
    Movement::Number(Channel {
        rest: Some([value]),
        curve: None,
    })
}

fn switch(on: bool) -> Movement {
    Movement::Switch(Switch {
        rest: Some(on),
        keys: Vec::new(),
    })
}

/// A model of the testkit whose controllers have nothing of their own, as a file with sequences has them.
fn made() -> Particles {
    let mut made = read(&particle::model(34, 0).file);
    let of_a_sequence = Timing {
        flags: 1 << 3 | 1 << 5,
        ..Timing::default()
    };
    for controller in &mut made.systems[0].controllers {
        controller.timing = of_a_sequence;
        match &mut controller.drives {
            Drives::Update | Drives::Reset => {}
            Drives::Births { rate, runs, .. } => (*rate, *runs) = (None, None),
            Drives::Active { movement, .. } | Drives::Number { movement, .. } => *movement = None,
        }
    }
    let own = made.systems[0].object;
    made.objects[own].name = "Smoke".to_owned();
    let still = |changes| SurfaceMotion {
        changes,
        timing: of_a_sequence,
        movement: None,
        pictures: Vec::new(),
    };
    made.objects[own].shown = vec![still(Changes::Shown)];
    made.systems[0].surface.motions = vec![still(Changes::Alpha)];
    made
}

/// A track for a controller of a system. The third name is that of the value.
fn track([node, controller, value]: [&str; 3], modifier: &str, movement: Movement) -> Track {
    Track {
        target: Target {
            node: node.to_owned(),
            controller: controller.to_owned(),
            controller_id: modifier.to_owned(),
            interpolator_id: value.to_owned(),
            ..Target::default()
        },
        priority: 0,
        movement: Some(movement),
    }
}

fn sequence(tracks: Vec<Track>) -> Sequence {
    Sequence {
        name: "Idle".to_owned(),
        repeat: Repeat::BackAndForth,
        frequency: 2.0,
        start: 1.0,
        stop: 4.0,
        tracks,
        ..Sequence::default()
    }
}

/// The name of the emitter that all controllers of the model change.
fn emitter(made: &Particles) -> String {
    let is_emitter = |one: &&Modifier| matches!(one.kind, ModifierKind::Emitter(_));
    let all = &made.systems[0].modifiers;
    all.iter().find(is_emitter).unwrap().name.clone()
}

#[test]
fn a_sequence_gives_births_and_numbers_and_shows_a_system() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let mut made = made();
    let name = emitter(&made);
    let births = |value, movement| track(["Smoke", "NiPSysEmitterCtlr", value], &name, movement);
    made.play(&sequence(vec![
        births("BirthRate", number(7.0)),
        births("EmitterActive", switch(true)),
        track(
            ["Smoke", "NiPSysModifierActiveCtlr", ""],
            &name,
            switch(false),
        ),
        track(["Smoke", "NiPSysEmitterSpeedCtlr", ""], &name, number(5.0)),
        track(["Smoke", "NiVisController", ""], "", switch(true)),
        track(["Smoke", "NiAlphaController", ""], "", number(0.5)),
    ]));
    let mut driven = 0;
    for controller in &made.systems[0].controllers {
        let expected = match &controller.drives {
            // The one with many places has a type of its own, and no track is for it.
            Drives::Births {
                rate,
                runs,
                targets: None,
                ..
            } => {
                assert_eq!(rate.as_ref(), Some(&number(7.0)));
                assert_eq!(runs.as_ref(), Some(&switch(true)));
                true
            }
            Drives::Active { movement, .. } => {
                assert_eq!(movement.as_ref(), Some(&switch(false)));
                true
            }
            Drives::Number {
                number: Driven::Speed,
                movement,
                ..
            } => {
                assert_eq!(movement.as_ref(), Some(&number(5.0)));
                true
            }
            _ => false,
        };
        let timing = controller.timing;
        assert_eq!(timing.is_of_a_sequence(), !expected, "{controller:?}");
        if expected {
            driven += 1;
            assert_eq!(timing.repeat(), Repeat::BackAndForth);
            // It begins at 1, runs twice as fast, and is back after 3 seconds.
            assert!(timing.is_active());
            let times = [0.5, 1.0, 3.5].map(|at| timing.at(at));
            assert_eq!(times, [1.0, 2.0, 1.0]);
        }
    }
    assert_eq!(driven, 3);
    let shown = &made.objects[made.systems[0].object].shown[0];
    assert_eq!(shown.movement, Some(switch(true)));
    assert!(!shown.timing.is_of_a_sequence());
    let clears = &made.systems[0].surface.motions[0];
    assert_eq!(clears.movement, Some(number(0.5)));
    assert!(!clears.timing.is_of_a_sequence());
}

#[test]
fn a_track_for_something_else_changes_nothing() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let before = made();
    let mut made = before.clone();
    let name = emitter(&made);
    let rate = |node, controller, value| track([node, controller, value], &name, number(7.0));
    let other_modifier = track(
        ["Smoke", "NiPSysEmitterCtlr", "BirthRate"],
        "another",
        number(7.0),
    );
    made.play(&sequence(vec![
        rate("Fire", "NiPSysEmitterCtlr", "BirthRate"),
        rate("Smoke", "NiPSysEmitterCtlr", "another"),
        rate("Smoke", "NiMaterialColorController", ""),
        other_modifier,
        Track {
            movement: None,
            ..rate("Smoke", "NiPSysEmitterCtlr", "BirthRate")
        },
    ]));
    assert_eq!(made, before);
}
