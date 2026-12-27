// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the solid shapes of a model.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{
    Filter, Form, Joint, JointEnd, JointKind, Material, SolidBody, SolidModel, SolidShape,
};

static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let shape = |x: f32, filter, form| SolidShape {
        place: Transform {
            translation: [x, 0.0, 0.0],
            ..Transform::default()
        },
        material: Material(5),
        filter,
        form,
    };
    let points = vec![[0.0; 3], [7.0, 0.0, 0.0], [0.0, 7.0, 0.0], [0.0, 0.0, 7.0]];
    let mesh = Form::Mesh {
        points: points.clone(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        shell: 0.5,
    };
    let shapes = vec![
        shape(
            0.0,
            None,
            Form::Box {
                half: [7.0, 14.0, 3.5],
                shell: 0.5,
            },
        ),
        shape(7.0, None, Form::Ball { radius: 7.0 }),
        shape(
            0.0,
            None,
            Form::Capsule {
                ends: [[0.0; 3], [0.0, 0.0, 7.0]],
                radius: 3.5,
            },
        ),
        shape(0.0, None, Form::Hull { points, shell: 0.0 }),
        shape(0.0, Some(Filter::default()), mesh.clone()),
        shape(14.0, None, mesh),
    ];
    let body = |shapes| SolidBody {
        node: "Made Thing".to_owned(),
        motion: 7,
        shapes,
        ..SolidBody::default()
    };
    let first = shapes[..1].to_vec();
    let joint = |kind| Joint {
        kind,
        ends: [0, 1].map(|body| {
            Some(JointEnd {
                body,
                point: [7.0; 3],
            })
        }),
        axis: None,
    };
    let second = SolidBody {
        joints: JointKind::ALL.map(joint).to_vec(),
        ..body(shapes)
    };
    let model = SolidModel {
        bodies: vec![body(first), second],
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.expect("sound shapes")
});

/// The points and the other lengths of a shape.
fn numbers(form: &Form) -> (Vec<[f32; 3]>, f32) {
    match form {
        Form::Box { half, shell } => (vec![*half], *shell),
        Form::Ball { radius } => (Vec::new(), *radius),
        Form::Capsule { ends, radius } => (ends.to_vec(), *radius),
        Form::Hull { points, shell } | Form::Mesh { points, shell, .. } => (points.clone(), *shell),
    }
}

/// Whether two lengths are the same but for the last digits: a file has them divided.
fn near(one: f32, other: f32) -> bool {
    (one - other).abs() <= one.abs() * 1e-6 + 1e-30
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = rest.to_vec();
    if pick % 2 == 0 {
        bytes.clone_from(&SOUND);
        for change in rest.chunks_exact(6) {
            let at = usize::from(u16::from_le_bytes([change[0], change[1]]));
            if let Some(word) = bytes.get_mut(at..at + 4) {
                word.copy_from_slice(&change[2..]);
            }
        }
    }
    let Ok(model) = SolidModel::read(&bytes) else {
        return;
    };
    for body in &model.bodies {
        assert!(!body.shapes.is_empty() && body.mass >= 0.0);
        for joint in &body.joints {
            for end in joint.ends.iter().flatten() {
                assert!(end.body < model.bodies.len());
                assert!(end.point.iter().all(|n| n.is_finite()));
            }
        }
        for shape in &body.shapes {
            assert!(shape.place.scale > 0.0);
            let (points, radius) = numbers(&shape.form);
            assert!(radius >= 0.0 && radius.is_finite());
            for point in &points {
                assert!(point.iter().all(|n| n.is_finite()));
                assert!(shape.place.point(*point).iter().all(|n| n.is_finite()));
            }
            if let Form::Mesh { triangles, .. } = &shape.form {
                let mut corners = triangles.as_flattened().iter();
                assert!(corners.all(|corner| usize::from(*corner) < points.len()));
            }
        }
    }
    // The tests hold that a shape comes back the same. Here a length may be so small or so large that it does not.
    if let Ok(file) = model.to_file()
        && let Ok(again) = SolidModel::of(&file)
        && again.left_out.is_empty()
    {
        assert!(again.bodies.len() == model.bodies.len());
        for (one, other) in model.bodies.iter().zip(&again.bodies) {
            assert!((one.filter, one.motion) == (other.filter, other.motion));
            assert!(one.shapes.len() == other.shapes.len());
            for (one, other) in one.shapes.iter().zip(&other.shapes) {
                assert!((one.material, one.filter) == (other.material, other.filter));
                let ((points, radius), (others, other)) =
                    (numbers(&one.form), numbers(&other.form));
                assert!(near(radius, other) && points.len() == others.len());
                let mut all = points.as_flattened().iter().zip(others.as_flattened());
                assert!(all.all(|(one, other)| near(*one, *other)));
            }
        }
    }
});
