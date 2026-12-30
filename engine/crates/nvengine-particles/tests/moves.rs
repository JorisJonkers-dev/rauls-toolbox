// SPDX-License-Identifier: GPL-3.0-only

//! What each kind of emitter and modifier does to particles that are easy to follow.

#[allow(dead_code, reason = "each test uses some of them")]
mod effects;

use std::sync::Arc;

use effects::{Made, emitter, file};
use nvdata_nif::particles::{
    Collider, ColliderShape, EmitterShape, Field, ModifierKind, Object, ObjectKind, Particles,
    SystemKind,
};
use nvengine_particles::{Particle, Rule, Run};

const POINT: EmitterShape = EmitterShape::Ball {
    object: None,
    radius: 0.0,
};

/// Particles that live for two seconds, ten in each, with this in their way.
fn made(shape: EmitterShape, speed: f32, modifiers: Vec<ModifierKind>) -> Particles {
    let mut emitter = emitter(shape);
    (emitter.speed, emitter.life) = (speed, 2.0);
    let made = Made {
        name: "One",
        texture: "one",
        kind: SystemKind::Plain,
        most: 100,
        rate: 10.0,
        emitter,
        modifiers,
        adds: false,
        is_lit: false,
        pictures: [1, 1],
    };
    file(&[(made, 0.0)])
}

fn at(particles: &Particles, age: f64) -> Vec<Particle> {
    let mut run = Run::new(Arc::new(Rule::of(particles, 0).unwrap()), 1);
    run.go(age, 1.0);
    let mut all = Vec::new();
    run.particles([0.0; 3], &mut all);
    all
}

/// The oldest one, which is almost two seconds old.
fn oldest(modifiers: Vec<ModifierKind>) -> [f32; 3] {
    at(&made(POINT, 100.0, modifiers), 5.0)[0].place
}

fn pull(strength: f32, force: u32) -> ModifierKind {
    ModifierKind::Gravity {
        object: None,
        axis: [1.0, 0.0, 0.0],
        decay: 0.0,
        strength,
        force,
        turbulence: 0.0,
        turbulence_scale: 1.0,
        in_world: false,
    }
}

fn field(field: Field, magnitude: f32) -> ModifierKind {
    ModifierKind::Field {
        object: None,
        magnitude,
        attenuation: 0.0,
        ends: false,
        end: None,
        field,
    }
}

#[test]
fn a_particle_without_forces_goes_straight_ahead() {
    let [x, y, z] = oldest(Vec::new());
    assert_eq!([x, y], [0.0, 0.0]);
    assert!((190.0..200.0).contains(&z), "{z}");
}

#[test]
fn a_pull_makes_it_faster_along_the_axis() {
    // 50 for each second, in every second: 100 units after two of them, and a little more by the length of a step.
    let [x, _, z] = oldest(vec![pull(50.0, 0)]);
    assert!((92.0..102.0).contains(&x), "{x}");
    assert!((190.0..200.0).contains(&z), "{z}");
    // One towards a point turns it round.
    let [x, _, z] = oldest(vec![pull(80.0, 1)]);
    assert_eq!(x, 0.0);
    assert!((30.0..50.0).contains(&z), "{z}");
}

#[test]
fn a_model_that_is_turned_still_pulls_down_in_the_world() {
    let mut down = pull(50.0, 0);
    if let ModifierKind::Gravity { in_world, .. } = &mut down {
        *in_world = true;
    }
    // The X of the world is the Y of the model.
    let turn = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let rule = Rule::of(&made(POINT, 0.0, vec![down]), 0).unwrap();
    let mut run = Run::new(Arc::new(rule), 1).turned(turn);
    run.go(5.0, 1.0);
    let mut all = Vec::new();
    run.particles([0.0; 3], &mut all);
    assert_eq!(all[0].place[0], 0.0);
    assert!(all[0].place[1] > 90.0);
}

#[test]
fn a_drag_and_still_air_brake_it() {
    let drag = ModifierKind::Drag {
        object: None,
        axis: [0.0, 0.0, 1.0],
        share: 0.1,
        range: None,
        end: None,
    };
    // A tenth of the speed goes in each of 30 steps a second, so about 30 units are the whole way.
    let [.., z] = oldest(vec![drag]);
    assert!((28.0..33.0).contains(&z), "{z}");
    let air = Field::Air {
        direction: [1.0, 0.0, 0.0],
        friction: 0.1,
        inherited: 0.0,
        inherits_turn: false,
        along_only: false,
        spreads: false,
        spread: 0.0,
    };
    let [x, _, z] = oldest(vec![field(air, 100.0)]);
    assert!((28.0..33.0).contains(&z), "{z}");
    assert!((155.0..175.0).contains(&x), "{x}");
}

#[test]
fn a_field_ends_where_the_file_says() {
    let along = Field::Gravity {
        direction: [1.0, 0.0, 0.0],
    };
    let mut near = field(along, 50.0);
    if let ModifierKind::Field { ends, end, .. } = &mut near {
        (*ends, *end) = (true, Some(50.0));
    }
    // It has half a second, and goes on with 25 units a second then.
    let [x, ..] = oldest(vec![near]);
    assert!((40.0..48.0).contains(&x), "{x}");
    let brake = Field::Drag {
        one_way: false,
        direction: [0.0; 3],
    };
    let [.., z] = oldest(vec![field(brake, 3.0)]);
    assert!((28.0..33.0).contains(&z), "{z}");
}

#[test]
fn a_ceiling_throws_it_back_or_ends_it() {
    let ceiling = |bounce, dies| {
        let object = Object {
            name: "Ceiling".to_owned(),
            parent: Some(0),
            transform: nvdata_nif::model::Transform {
                translation: [0.0, 0.0, 100.0],
                ..Default::default()
            },
            in_model: true,
            ..Object::default()
        };
        let collider = Collider {
            bounce,
            spawns: false,
            dies,
            spawner: None,
            object: Some(2),
            shape: ColliderShape::Plane {
                width: 10.0,
                height: 10.0,
                across: [1.0, 0.0, 0.0],
                along: [0.0, 1.0, 0.0],
            },
        };
        let colliders = ModifierKind::Colliders {
            colliders: vec![collider],
        };
        let mut all = made(POINT, 100.0, vec![colliders]);
        all.objects.push(object);
        all
    };
    let back = at(&ceiling(0.5, false), 5.0);
    assert_eq!(back.len(), 20);
    assert!(
        (45.0..60.0).contains(&back[0].place[2]),
        "{}",
        back[0].place[2]
    );
    let ended = at(&ceiling(0.5, true), 5.0);
    assert!((9..=11).contains(&ended.len()), "{}", ended.len());
    assert!(ended.iter().all(|one| one.place[2] < 100.0));
}

#[test]
fn a_box_a_cylinder_and_a_ball_are_filled() {
    let farthest = |shape: EmitterShape| {
        let mut all = made(shape, 0.0, Vec::new());
        all.systems[0].controllers = effects::births(400.0);
        all.systems[0].data.as_mut().unwrap().most = 1000;
        let mut far = [0.0_f32; 3];
        let mut wide = 0.0_f32;
        for one in at(&all, 5.0) {
            let [x, y, z] = one.place.map(f32::abs);
            far = [far[0].max(x), far[1].max(y), far[2].max(z)];
            wide = wide.max((x * x + y * y).sqrt());
        }
        (far, wide)
    };
    let (far, _) = farthest(EmitterShape::Box {
        object: None,
        width: 20.0,
        height: 40.0,
        depth: 60.0,
    });
    for (far, half) in far.into_iter().zip([10.0, 20.0, 30.0]) {
        assert!((half * 0.95..=half).contains(&far), "{far} of {half}");
    }
    let (far, wide) = farthest(EmitterShape::Cylinder {
        object: None,
        radius: 10.0,
        height: 60.0,
    });
    assert!((9.5..=10.001).contains(&wide), "{wide}");
    assert!((28.0..=30.0).contains(&far[2]), "{}", far[2]);
    let (far, _) = farthest(EmitterShape::Ball {
        object: None,
        radius: 10.0,
    });
    assert!(
        far.iter().all(|far| (9.0..=10.001).contains(far)),
        "{far:?}"
    );
}

#[test]
fn the_nodes_and_the_meshes_of_a_file_give_off_particles() {
    let mut all = made(EmitterShape::Nodes { object: Some(0) }, 0.0, Vec::new());
    // A rod of 50 units above the place of the model.
    all.objects.push(Object {
        name: "Rod".to_owned(),
        parent: Some(0),
        transform: nvdata_nif::model::Transform {
            translation: [0.0, 0.0, 50.0],
            ..Default::default()
        },
        in_model: true,
        kind: ObjectKind::Node(None),
        ..Object::default()
    });
    let along = at(&all, 5.0);
    assert!(
        along
            .iter()
            .all(|one| one.place[0] == 0.0 && (0.0..=50.0).contains(&one.place[2]))
    );
    assert!(along.iter().any(|one| one.place[2] > 30.0));

    // A triangle at 5 units that looks along X.
    let part = nvdata_nif::model::ModelPart {
        positions: vec![[5.0, 0.0, 0.0], [5.0, 10.0, 0.0], [5.0, 0.0, 10.0]],
        triangles: vec![[0, 1, 2]],
        ..Default::default()
    };
    let faces = EmitterShape::Meshes {
        meshes: vec![2],
        first_way: 0,
        emission: 2,
        axis: [0.0; 3],
    };
    let mut all = made(faces, 10.0, Vec::new());
    all.objects.push(Object {
        name: "Plate".to_owned(),
        parent: Some(0),
        in_model: true,
        kind: ObjectKind::Shape(Some(Box::new(part))),
        ..Object::default()
    });
    let from_it = at(&all, 5.0);
    assert!((23.0..=25.0).contains(&from_it[0].place[0]), "{from_it:?}");
    let is_inside = |one: &Particle| {
        let [_, y, z] = one.place;
        y >= 0.0 && z >= 0.0 && y + z <= 10.001
    };
    assert!(from_it.iter().all(is_inside));
}
