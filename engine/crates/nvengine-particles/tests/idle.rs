// SPDX-License-Identifier: GPL-3.0-only

//! A model whose births are in a sequence of its file.

use nvdata_nif::motion::Value;
use nvdata_nif::particles::{Drives, Particles};
use nvdata_testkit::nif::{Bytes, NifBuilder};
use nvdata_testkit::particle;
use nvengine_particles::idle;

/// Puts a sequence into a file that gives an emitter 40 births a second for two seconds, again and again.
fn add_sequence(file: &mut NifBuilder, name: &str, [node, emitter]: [&str; 2]) {
    let mut rate = Bytes::default();
    rate.numbers(&[40.0]).link(None);
    let rate = file.add("NiFloatInterpolator", rate);
    let target = [node, "", "NiPSysEmitterCtlr", emitter, "BirthRate"];
    let mut bytes = Bytes::default();
    bytes.word(file.text(name)).word(1).word(1);
    bytes.link(Some(rate)).link(None).byte(0);
    for text in target {
        bytes.word(file.text(text));
    }
    // Its weight, no marks, that it begins again, its speed, and from when to when.
    bytes.numbers(&[1.0]).link(None).word(0);
    bytes.numbers(&[1.0, 0.0, 2.0]);
    bytes.link(None).word(file.text(name)).short(0);
    file.add("NiControllerSequence", bytes);
}

/// The births a second at the beginning, and when they begin again, of the first emitter.
fn births(particles: &Particles) -> (f32, Option<f32>) {
    let mut controllers = particles.systems[0].controllers.iter();
    let found = controllers.find_map(|one| match &one.drives {
        Drives::Births {
            rate: Some(rate),
            targets: None,
            ..
        } => Some((rate, one.timing)),
        _ => None,
    });
    let (rate, timing) = found.expect("the model of the testkit has an emitter");
    match rate.at(timing.at(0.0)) {
        Value::Number(Some(rate)) => (rate, timing.stop),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_model_has_the_births_of_its_idle_sequence() {
    let of = |name: Option<&str>| {
        let mut made = particle::model(34, 0).file;
        let plain = Particles::read(&made.build()).unwrap();
        let system = &plain.systems[0];
        let modifier = system.controllers.iter().find_map(|one| match &one.drives {
            Drives::Births { modifier, .. } => Some(modifier.clone()),
            _ => None,
        });
        let node = &plain.objects[system.object].name;
        if let Some(name) = name {
            add_sequence(&mut made, name, [node, &modifier.unwrap()]);
        }
        births(&idle(&made.build()).unwrap())
    };
    let own = of(None);
    assert_ne!(own, (40.0, Some(2.0)));
    assert_eq!(of(Some("Idle")), (40.0, Some(2.0)));
    // A door that nobody opens stirs up nothing.
    assert_eq!(of(Some("Open")), own);
}

#[test]
fn a_file_that_does_not_read_has_no_particles() {
    assert!(idle(b"made up").is_err());
}
