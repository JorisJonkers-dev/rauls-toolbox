// SPDX-License-Identifier: GPL-3.0-only

//! What the player can choose.

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_screen::{Effect, add_folder};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, ViewValues};

/// The setting for how many particles there are.
pub const PARTICLE_DENSITY: SettingKey<String> = SettingKey::new("graphics.particle-density");

/// Whether smoke and mist get thinner where they touch something. The game has nothing like it.
pub const SOFT_PARTICLES: SettingKey<bool> = SettingKey::new("graphics.soft-particles");

/// How many particles there are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density {
    /// The share of those that the files ask for.
    pub share: f32,
    /// The most in the whole picture. When there would be more, each fire has fewer.
    pub most: u32,
}

impl Density {
    /// Each with its word in the settings, from the cheapest on.
    const WORDS: [(&'static str, Self); 4] = [
        ("low", Self::of(0.4, 2_500)),
        ("medium", Self::of(0.7, 5_000)),
        ("high", Self::of(1.0, 10_000)),
        ("ultra", Self::of(1.0, 20_000)),
    ];

    const fn of(share: f32, most: u32) -> Self {
        Self { share, most }
    }

    /// The one that counts now. An unknown word is `high`, which is what the files ask for.
    pub fn chosen(settings: &Settings) -> Self {
        let chosen = settings.value(PARTICLE_DENSITY.name());
        let mut words = Self::WORDS.iter();
        let known = words
            .find(|(word, _)| matches!(chosen, Some(SettingValue::Text(chosen)) if chosen == word));
        known.unwrap_or(&Self::WORDS[2]).1
    }

    /// The share of each fire when all together ask for so many.
    ///
    /// Over the limit it goes in steps, so that it does not change with every spark.
    pub fn share_of(self, asked: f32) -> f32 {
        const STEPS: f32 = 32.0;
        #[allow(clippy::cast_precision_loss, reason = "the limit is a small number")]
        let fits = self.most as f32 / asked.max(1.0);
        if fits >= 1.0 {
            1.0
        } else if fits * STEPS >= 1.0 {
            (fits * STEPS).floor() / STEPS
        } else {
            fits
        }
    }
}

/// Declares the settings, and says what they are in the two looks.
pub fn add(app: &mut App) {
    let words = Density::WORDS.map(|(word, _)| word);
    app.init_resource::<ViewValues>();
    declare(
        app,
        [SettingDef::choice(
            PARTICLE_DENSITY,
            "Particle density",
            "How much fire, smoke, steam and dust there is. `high` is what the files of the game ask for, and `ultra` allows \
             twice as much in one picture.",
            &words,
            words[2],
        ),
        SettingDef::switch(
            SOFT_PARTICLES,
            "Soft particles",
            "Smoke and mist get thinner where they touch a wall or the ground. Without it they end there in a hard line, as in \
             the game.",
            false,
        )
        .graphics_addition()],
    );
    add_line(app, Line::of(PARTICLE_DENSITY).both(words));
    add_line(app, Line::of(SOFT_PARTICLES).beautiful([true; 4]));
    let density = Effect {
        switch: PARTICLE_DENSITY.name(),
        // They are drawn together with all other things that one can see through, so they have no time of their own.
        passes: |_| Some(&[]),
        needs: CameraNeeds::default(),
    };
    let soft = Effect {
        switch: SOFT_PARTICLES.name(),
        passes: |settings| settings.get(SOFT_PARTICLES).then_some(&[]),
        needs: CameraNeeds {
            depths: true,
            ..CameraNeeds::default()
        },
    };
    add_folder(app, "particles", vec![density, soft]);
    app.add_systems(Update, soften.in_set(PartSystems));
}

/// Tells the shaders of everything that is smoke, that of a model too.
fn soften(settings: Res<'_, Settings>, mut values: ResMut<'_, ViewValues>) {
    values.soft = settings.get(SOFT_PARTICLES);
}

#[cfg(test)]
mod tests {
    use nvengine_looks::{LOOK, Look, Looks, LooksPlugins, QUALITY, Quality};

    use super::*;

    #[test]
    fn each_step_of_quality_has_its_density_in_both_looks() {
        let mut app = App::new();
        app.add_plugins(LooksPlugins);
        add(&mut app);
        let looks = app.world().resource::<Looks>().table();
        let faults = looks.faults(app.world().resource::<Settings>());
        let faults = faults.iter().map(ToString::to_string);
        // The looks have a line for a setting of the world too, and there is no world here.
        assert!(!faults.into_iter().any(|fault| fault.contains("particle")));
        for look in [Look::Original, Look::Beautiful] {
            for (step, (_, density)) in Quality::ALL.into_iter().zip(Density::WORDS) {
                let mut settings = app.world_mut().resource_mut::<Settings>();
                for (key, word) in [(LOOK, look.name()), (QUALITY, step.name())] {
                    let word = SettingValue::Text(word.to_owned());
                    settings.set(key.name(), word).unwrap();
                }
                app.update();
                let settings = app.world().resource::<Settings>();
                assert_eq!(Density::chosen(settings), density);
            }
        }
    }

    #[test]
    fn over_the_limit_every_fire_has_fewer_and_never_more_than_fit() {
        let density = Density::of(1.0, 1000);
        assert_eq!(
            [0.0, 999.0, 1000.0].map(|asked| density.share_of(asked)),
            [1.0; 3]
        );
        let shares = [1001.0, 2000.0, 3000.0].map(|asked| density.share_of(asked));
        assert_eq!(shares, [31.0 / 32.0, 0.5, 10.0 / 32.0]);
        for asked in [1001.0_f32, 5000.0, 1e6, 1e9] {
            let share = density.share_of(asked);
            assert!(share > 0.0 && share * asked <= 1001.0);
        }
    }
}
