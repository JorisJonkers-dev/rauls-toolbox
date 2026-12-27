// SPDX-License-Identifier: GPL-3.0-only

//! What years and the road do to clothes: dust from the knees down, colour that the sun took from the shoulders and the knees,
//! sweat below the arms, dirt in the folds. All of it lies on the points of the mesh, over the picture of the cloth.

use super::form::{Form, Limb};
use super::math::{V, apart, hills, mix, smooth};
use super::mesh::Mesh;
use crate::kit::State;

/// A clean spot is that light, so that dust and faded spots have room above it. The colour of each garment is made up for it.
pub(super) const CLEAN: f32 = 0.80;

/// The colour that a surface needs, so that a clean spot has this one after many washes: a fourth of what sets it off from grey
/// went with the water.
pub(super) fn washed(colour: [u8; 3]) -> [u8; 3] {
    let [red, green, blue] = colour.map(f32::from);
    let grey = 0.30 * red + 0.59 * green + 0.11 * blue;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held between 0 and 255"
    )]
    [red, green, blue].map(|n| (mix(n, grey, 0.26) / 0.94).round().clamp(0.0, 255.0) as u8)
}

/// How much of everything there is in a state.
const fn much(state: State) -> f32 {
    match state {
        State::Kept => 0.35,
        State::Worn => 0.75,
        State::Broken | State::Ruined => 1.0,
    }
}

/// Puts the years on a garment.
pub(super) fn wear(mesh: &mut Mesh, form: &Form, state: State, seed: u32) {
    let much = much(state);
    let [arms, elbows, knees] = [
        form.sides.map(|side| side.arm),
        form.sides.map(|side| side.elbow),
        form.sides.map(|side| side.knee),
    ];
    let near = |all: [V; 2], at: V, by: V, far: f32| -> f32 {
        let far_of =
            all.map(|joint| apart([joint[0] + by[0], joint[1] + by[1], joint[2] + by[2]], at));
        1.0 - smooth(far * 0.35, far, far_of[0].min(far_of[1]))
    };
    mesh.dye(0, |corner| {
        let at = corner.at;
        // Two sizes of spots, so that no edge of what follows is a line.
        let spots = 0.6 * hills(seed, [at[0] * 9.0 + at[2] * 7.0, at[1] * 8.0])
            + 0.4 * hills(seed + 1, [at[0] * 26.0 - at[2] * 23.0, at[1] * 24.0]);
        let hollow = corner.hollow.max(0.0);
        let ridge = (-corner.hollow).max(0.0);
        let arm = matches!(nearest(form, at), Limb::Left | Limb::Right);
        // The sun takes the colour of the shoulders, work that of knees, elbows and the seat.
        let sun = if arm {
            0.0
        } else {
            smooth(arms[0][1] - 0.06, arms[0][1] + 0.05, at[1])
        };
        let work = (near(knees, at, [0.0, 0.02, -0.06], 0.17)
            + near(elbows, at, [0.0, 0.0, 0.05], 0.12))
        .min(1.0);
        let faded = much * (0.35 * sun + 0.75 * work * (0.85 + 0.25 * spots) + 0.30 * ridge);
        // Below the arms and at the collar it is dark.
        let sweat = 0.8 * near(arms, at, [0.0, -0.12, 0.0], 0.13)
            + 0.5 * (1.0 - smooth(0.05, 0.13, apart(at, form.neck)));
        let stain = smooth(
            0.42,
            0.8,
            hills(seed + 2, [at[0] * 6.0 + at[2] * 5.0, at[1] * 5.0]),
        ) * 0.6;
        let dark = 0.30 * hollow + much * (0.16 * sweat + 0.09 * stain);
        let light = CLEAN * (1.0 + 0.24 * faded) * (1.0 - dark);
        // Dust comes from the ground, and lies on what looks up.
        let knee = knees[0][1];
        let ground = smooth(knee + 0.10, 0.10, at[1] + 0.05 * spots);
        let lies = 0.22 * smooth(0.35, 0.95, corner.normal[1]);
        let dust = much * (0.62 * ground * (0.85 + 0.18 * spots) + lies).clamp(0.0, 1.0);
        let clean = [
            light,
            light * (1.0 - 0.03 * faded),
            light * (1.0 - 0.06 * faded),
        ];
        [0, 1, 2].map(|n| mix(clean[n], [1.0, 0.915, 0.775][n], dust).min(1.0))
    });
}

fn nearest(form: &Form, at: V) -> Limb {
    let all = [Limb::Trunk, Limb::Left, Limb::Right];
    let far = |limb: Limb| form.far(&[limb], at).0;
    all.into_iter()
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .unwrap_or(Limb::Trunk)
}
