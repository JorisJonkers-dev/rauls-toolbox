// SPDX-License-Identifier: GPL-3.0-only

//! How a part gets together with what is behind it: glass, beams of light, painted shadows, and leaves that are cut out and mixed.
//!
//! Bevy has four kinds of mixtures, and a file names what both sides are multiplied with. The numbers of the file go to the
//! graphics card as they are. What a part asks for beyond that is in `surface.wesl`.

use bevy::color::{Alpha, LinearRgba};
use bevy::material::AlphaMode;
use bevy::pbr::StandardMaterial;
use bevy::render::render_resource::{
    BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
};
use nvengine_assets::material::{Compare, Factor, Mixture};
use nvengine_assets::{AlphaUse, Part};
use nvengine_wgpu_seam::own_light;

use super::SurfaceMaterial;

/// What of a mixture needs a shader or a pipeline of its own. By default it is nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(C)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a word of the shader"
)]
pub struct Mixing {
    /// What the part and what is behind it are multiplied with, unless that is the usual mixture.
    factors: Option<[Factor; 2]>,
    /// It is left out where its alpha is too small, and mixed elsewhere.
    is_cut: bool,
    /// It hides what is behind it and is drawn later.
    hides: bool,
    /// Its alpha changes with the angle at which it is seen.
    fades: bool,
    /// It only adds light of its own to what is behind it, as a flame does.
    shines: bool,
    /// It is smoke or mist, which can end softly.
    is_smoke: bool,
}

impl Mixing {
    pub fn of(part: &Part) -> Self {
        let material = &part.material;
        let Some(mixture) = material.mixture else {
            return Self::default();
        };
        let is_cut = matches!(part.look.alpha, AlphaUse::Cut(_));
        // Nothing in a file says so. Of all parts of a Tale of Two Wastelands installation 1,780 are mixed as usual, have no light on
        // them, lie on nothing and hide nothing. 486 of them have angles of their own at which they fade, and those are mist, smoke,
        // dust and light in the air. The others are signs, stains and beams `[observed]`: a count of all models.
        let is_smoke = part.look.unlit
            && mixture == Mixture::USUAL
            && !(is_cut || material.depth.hides || material.decal.is_some())
            && material.fade.is_some_and(|fade| {
                let [start, stop] = fade.cosines;
                (start - 1.0).abs().max(stop.abs()) > 0.001
            });
        Self {
            factors: (mixture != Mixture::USUAL).then_some([mixture.own, mixture.behind]),
            is_cut,
            // Something that is only mixed hides nothing here, whatever its file says, because its clear spots would hide too.
            hides: is_cut && material.depth.hides,
            fades: part.look.unlit && material.fade.is_some(),
            shines: part.look.unlit
                && matches!(
                    (mixture.own, mixture.behind),
                    (Factor::Alpha | Factor::One, Factor::One)
                ),
            is_smoke,
        }
    }

    /// The words for `surface.wesl`.
    pub fn words(self) -> impl Iterator<Item = &'static str> {
        let factors = self.factors.unwrap_or([Factor::Alpha, Factor::NotAlpha]);
        [
            (adds(factors), "ADDS"),
            (multiplies(factors), "MULTIPLIES"),
            (self.is_cut, "CUT_AND_MIXED"),
            (self.fades, "FADES"),
            (self.shines, "SHINES"),
            (self.shines && factors[0] == Factor::Alpha, "BY_ALPHA"),
            (self.is_smoke, "SMOKE"),
        ]
        .into_iter()
        .filter_map(|(is_on, word)| is_on.then_some(word))
    }

    /// Lets the graphics card mix as the file says.
    pub fn set(self, descriptor: &mut RenderPipelineDescriptor) {
        if let Some([own, behind]) = self.factors
            && let Some(fragment) = &mut descriptor.fragment
        {
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(if self.shines {
                    own_light::ADDED
                } else {
                    BlendState {
                        color: BlendComponent {
                            src_factor: factor(own),
                            dst_factor: factor(behind),
                            operation: BlendOperation::Add,
                        },
                        alpha: BlendComponent::OVER,
                    }
                });
            }
        }
        if self.hides
            && let Some(depth) = &mut descriptor.depth_stencil
        {
            depth.depth_write_enabled = Some(true);
        }
    }
}

/// Whether black adds nothing to what is behind.
fn adds([_, behind]: [Factor; 2]) -> bool {
    matches!(behind, Factor::One | Factor::NotColour)
}

/// Whether white leaves what is behind as it is.
fn multiplies([own, behind]: [Factor; 2]) -> bool {
    behind == Factor::Colour || (own, behind) == (Factor::BehindColour, Factor::Zero)
}

/// The picture itself has an alpha of 1. More than that is a mark of [`own_light`] and counts for no mixture.
const fn factor(factor: Factor) -> BlendFactor {
    match factor {
        Factor::One | Factor::BehindAlpha => BlendFactor::One,
        Factor::Zero | Factor::NotBehindAlpha | Factor::AlphaSaturated => BlendFactor::Zero,
        Factor::Colour => BlendFactor::Src,
        Factor::NotColour => BlendFactor::OneMinusSrc,
        Factor::BehindColour => BlendFactor::Dst,
        Factor::NotBehindColour => BlendFactor::OneMinusDst,
        Factor::Alpha => BlendFactor::SrcAlpha,
        Factor::NotAlpha => BlendFactor::OneMinusSrcAlpha,
    }
}

/// Gives a material the alpha of a part. `surface.wesl` finds the numbers of the cut and of the angles in two places that Bevy has
/// for something that lets light through.
pub fn mix(base: &mut StandardMaterial, part: &Part) {
    let material = &part.material;
    if material.mixture.is_some() || material.cut.is_some() {
        base.base_color.set_alpha(material.alpha);
    }
    if material.mixture.is_none() {
        return;
    }
    base.alpha_mode = AlphaMode::Blend;
    if let Some(cut) = material.cut {
        // Half of a step between two bytes tells "greater" from "greater or equal".
        let half = if cut.test == Compare::Greater {
            0.5
        } else {
            -0.5
        };
        base.thickness = cut.threshold + half / 255.0;
    }
    if let Some(fade) = material.fade {
        let [first, last] = fade.cosines;
        // Between two that are the same the alpha changes at once, and nothing is divided by 0.
        let last = if (first - last).abs() < 1e-4 {
            first - 1e-4
        } else {
            last
        };
        let [near, far] = fade.alphas;
        base.attenuation_color = LinearRgba::new(first, last, near, far).into();
    }
}

/// Whether anything of a part is seen. These are left out, and the report on the files names them:
///
/// - Something without light whose colour comes from the place in the world, which is not known here. Drawn in white it hides a
///   town: the dome of light over a city is one.
/// - Something without light, a texture or colours. It has nothing to show.
/// - Something that moves the view of what is behind it (claim C47 of `specs/nif/surfaces.md`). Nothing moves it yet. All such
///   shapes of both games are hot air, waves and the like, whose texture is plain white, a dot of light or one of directions
///   (`specs/observations/creature-files-counted.md`), so drawn as a thing each is a white lump.
pub fn is_seen(part: &Part) -> bool {
    let material = &part.material;
    if material.refraction.is_some() {
        return false;
    }
    let has_colours = part.colour.is_some() || material.vertices.is_some();
    !part.look.unlit || (has_colours && !material.glow.from_outside)
}

/// Whether something is mixed with what is behind it. Bevy draws that after everything else, the farthest first.
pub const fn is_mixed(material: &SurfaceMaterial) -> bool {
    !matches!(
        material.base.alpha_mode,
        AlphaMode::Opaque | AlphaMode::Mask(_)
    )
}

/// Whether a part throws a shadow: light does not, and nor does a shadow that is painted.
pub fn throws_a_shadow(part: &Part) -> bool {
    let mixture = part
        .material
        .mixture
        .map(|mixture| [mixture.own, mixture.behind]);
    !mixture.is_some_and(|factors| part.look.unlit || adds(factors) || multiplies(factors))
}

#[cfg(test)]
mod tests {
    use bevy::asset::Handle;
    use nvengine_assets::Look;
    use nvengine_assets::material::{Material, Refraction};

    use super::*;

    #[test]
    fn what_moves_the_view_behind_it_is_left_out() {
        let part = |refraction| Part {
            mesh: Handle::default(),
            colour: Some(Handle::default()),
            look: Look::default(),
            material: Material {
                refraction,
                ..Material::default()
            },
        };
        assert!(is_seen(&part(None)));
        let hot_air = Refraction {
            strength: 0.0,
            flicker: Some(17),
            tinted: false,
        };
        assert!(!is_seen(&part(Some(hot_air))));
    }

    #[test]
    fn no_mixture_of_a_file_asks_for_the_alpha_of_the_picture() {
        for one in Factor::ALL {
            let mut mixture = own_light::ADDED;
            mixture.color.src_factor = factor(one);
            assert!(!own_light::reads_the_mark(&mixture), "{one:?}");
        }
    }
}
