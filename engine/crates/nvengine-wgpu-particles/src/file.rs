// SPDX-License-Identifier: GPL-3.0-only

//! The particles of a model, made ready to be drawn.

use std::sync::Arc;

use bevy::asset::{Asset, Handle};
use bevy::ecs::system::SystemParamItem;
use bevy::image::Image;
use bevy::reflect::TypePath;
use nvdata_nif::particles::{Particles, System, SystemKind};
use nvdata_nif::surface::AlphaRule;
use nvengine_assets::material::{Compare, Factor, Mixture};
use nvengine_assets::{AssetLoader, ConvertCtx, Converter, EngineAsset, TextureKind};
use nvengine_particles::{Rule, idle};

/// The systems of particles of one model. A model without one has none, and neither has one that is missing or that cannot be
/// read: the reader of what stands there says what is wrong with a file.
///
/// [`AssetLoader`] gives them for the path of a model. Code can put some of its own there, for an emitter that has no file.
#[derive(Asset, TypePath, Debug, Default)]
pub struct Effects(pub(crate) Vec<Effect>);

impl Effects {
    /// Makes the systems of a model ready that code made, and asks for their textures.
    #[must_use]
    pub fn of(particles: &Particles, images: &mut AssetLoader<'_, Image>) -> Self {
        let mut effects = Self::without_textures(particles);
        effects.ask_for_textures(images);
        effects
    }

    pub(crate) fn without_textures(particles: &Particles) -> Self {
        let systems = particles.systems.iter().enumerate();
        let effects = systems.filter_map(|(number, system)| {
            let kind = Kind::of(system);
            // Particles that are models of their own are not drawn yet. One without births is never seen.
            let is_drawn = system.kind != SystemKind::Meshes;
            let rule = Rule::of(particles, number).filter(|rule| is_drawn && rule.most() > 0)?;
            let path = system.textures.first().filter(|path| !path.is_empty());
            let rule = Arc::new(rule);
            Some(Effect {
                reach: rule.reach(),
                rule,
                kind,
                cut: Cut::of(system, kind),
                path: path.cloned(),
                texture: None,
            })
        });
        Self(effects.collect())
    }

    fn ask_for_textures(&mut self, images: &mut AssetLoader<'_, Image>) {
        for effect in &mut self.0 {
            let path = effect.path.as_deref();
            effect.texture = path.map(|path| images.load(path, TextureKind::Colour));
        }
    }
}

/// One system of particles.
#[derive(Debug)]
pub struct Effect {
    pub rule: Arc<Rule>,
    /// The box in which its particles are at every age, in the space of the model.
    pub reach: Option<[[f32; 3]; 2]>,
    pub kind: Kind,
    pub cut: Cut,
    /// The path of its texture, and the texture itself once it is asked for.
    path: Option<String>,
    pub texture: Option<Handle<Image>>,
}

/// How particles get into the picture. All of one kind are drawn alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kind {
    /// What a particle is multiplied with before it is added to what is behind it.
    pub own: Factor,
    /// What that behind it is multiplied with.
    pub behind: Factor,
    /// Whether light falls on them. Otherwise they have their own.
    pub is_lit: bool,
}

impl Kind {
    /// How the surface of a system says it. One that is not mixed hides what is behind it.
    fn of(system: &System) -> Self {
        let surface = &system.surface;
        let mixture = surface.alpha.and_then(AlphaRule::mixture);
        let [own, behind] = mixture.unwrap_or([Some(Factor::One), Some(Factor::Zero)]);
        let shader = surface.shader.as_ref();
        Self {
            own: own.unwrap_or(Mixture::USUAL.own),
            behind: behind.unwrap_or(Mixture::USUAL.behind),
            is_lit: shader.is_some_and(|shader| shader.kind.is_lit()),
        }
    }

    /// Whether black adds nothing to what is behind: fire and sparks.
    pub const fn adds(self) -> bool {
        matches!(self.behind, Factor::One | Factor::NotColour)
    }

    /// Whether they only add light of their own: fire and sparks, and no steam in the light of a lamp.
    pub const fn shines(self) -> bool {
        !self.is_lit
            && matches!(
                (self.own, self.behind),
                (Factor::Alpha | Factor::One, Factor::One)
            )
    }

    /// Whether they hide what is behind them by their alpha: smoke, steam and dust.
    pub const fn is_smoke(self) -> bool {
        matches!((self.own, self.behind), (Factor::Alpha, Factor::NotAlpha))
    }

    /// Whether white leaves what is behind as it is, as a clear glass does.
    pub const fn multiplies(self) -> bool {
        matches!(
            (self.own, self.behind),
            (_, Factor::Colour) | (Factor::BehindColour, Factor::Zero)
        )
    }

    /// Whether nothing is seen where the alpha is 0.
    pub const fn is_by_alpha(self) -> bool {
        matches!(
            (self.own, self.behind),
            (Factor::Alpha, Factor::One | Factor::NotAlpha)
        )
    }

    /// Whether the farthest one has to come first. The others give the same picture in every order.
    pub const fn is_sorted(self) -> bool {
        !self.adds() && !self.multiplies()
    }
}

/// The alpha below which a particle is not drawn, in halves of the steps between two bytes. The halves tell "greater" from
/// "greater or the same".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cut(u16);

impl Cut {
    fn of(system: &System, kind: Kind) -> Self {
        let test = system.surface.alpha.and_then(|rule| {
            let steps = u16::from(rule.threshold) * 2;
            match rule.test()? {
                Compare::Greater => Some(steps + 1),
                Compare::GreaterOrEqual => Some(steps.saturating_sub(1)),
                // No system of the two games compares in another way.
                _ => None,
            }
        });
        // Much of a square is empty, and light is worked out for nothing there.
        let empty = u16::from(kind.is_by_alpha());
        Self(test.unwrap_or_default().max(empty))
    }

    /// The same as a number from 0 to 1.
    pub fn alpha(self) -> f32 {
        f32::from(self.0) / 510.0
    }
}

impl EngineAsset for Effects {
    type Kind = ();
    type Needs = AssetLoader<'static, Image>;

    fn placeholder((): ()) -> Self {
        Self::default()
    }

    fn complete(&mut self, images: &mut SystemParamItem<'_, '_, Self::Needs>) {
        self.ask_for_textures(images);
    }
}

/// Reads [`Effects`] from a model.
#[derive(Debug)]
pub struct EffectsConverter;

impl Converter for EffectsConverter {
    const EXTENSION: &'static str = "nif";
    type Out = Effects;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Effects, String> {
        let particles = idle(bytes);
        Ok(particles.map_or_else(
            |_| Effects::default(),
            |particles| Effects::without_textures(&particles),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{camp_fire, dust, file};

    fn system(alpha: Option<AlphaRule>) -> System {
        let mut one = file(&[(dust([1.0; 3], 1.0), 0.0)]).systems.remove(0);
        one.surface.alpha = alpha;
        one
    }

    fn mixed(own: u16, behind: u16) -> AlphaRule {
        AlphaRule {
            flags: 1 | own << 1 | behind << 5,
            threshold: 0,
        }
    }

    #[test]
    fn the_two_factors_of_a_surface_say_how_it_is_mixed() {
        // The numbers of the format: 0 is one, 1 zero, 2 the colour, 3 the rest of it, 4 that behind, 6 the alpha and 7 the rest of
        // it. First what adds, then what multiplies, then what is nothing without an alpha, and then what is put in order.
        for (own, behind, expected) in [
            (6, 7, [false, false, true, true]),
            (6, 0, [true, false, true, false]),
            (0, 0, [true, false, false, false]),
            (0, 3, [true, false, false, false]),
            (0, 7, [false, false, false, true]),
            (1, 2, [false, true, false, false]),
            (4, 1, [false, true, false, false]),
        ] {
            let one = Kind::of(&system(Some(mixed(own, behind))));
            let is = [
                one.adds(),
                one.multiplies(),
                one.is_by_alpha(),
                one.is_sorted(),
            ];
            assert_eq!(is, expected, "{own} {behind}");
            assert!(!one.is_lit);
        }
        let mut lit = system(Some(mixed(6, 7)));
        lit.surface.shader = camp_fire().systems[1].surface.shader.clone();
        assert!(Kind::of(&lit).is_lit);
    }

    #[test]
    fn a_surface_that_is_not_mixed_hides_what_is_behind_it() {
        let test = AlphaRule {
            flags: 1 << 9 | 4 << 10,
            threshold: 60,
        };
        for alpha in [None, Some(test)] {
            let kind = Kind::of(&system(alpha));
            assert_eq!((kind.own, kind.behind), (Factor::One, Factor::Zero));
            assert!(kind.is_sorted() && !kind.is_by_alpha());
        }
    }

    #[test]
    fn a_particle_is_cut_where_its_alpha_does_not_pass_the_test() {
        let least = |alpha| {
            let system = system(alpha);
            Cut::of(&system, Kind::of(&system)).alpha()
        };
        let cut = |compare: u16, threshold| {
            let flags = 1 << 9 | compare << 10;
            least(Some(AlphaRule { flags, threshold }))
        };
        let byte = |value: u8| f32::from(value) / 255.0;
        // 4 is greater, and 6 greater or the same.
        assert!(cut(4, 60) > byte(60) && cut(4, 60) < byte(61));
        assert!(cut(6, 60) < byte(60) && cut(6, 60) > byte(59));
        assert_eq!([cut(6, 0), cut(0, 60)], [0.0, 0.0]);
        // Without a test only what is not seen at all is left out, and nothing when it is seen without an alpha.
        assert!(least(Some(mixed(6, 7))) > 0.0 && least(Some(mixed(6, 7))) < byte(1));
        assert_eq!([least(Some(mixed(0, 0))), least(None)], [0.0, 0.0]);
    }
}
