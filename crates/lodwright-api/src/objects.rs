// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-api
//! The objects of one world: which references a request takes, and what the generator is told about them. The step that
//! writes them and the count of the memory that it takes ask the same.

use std::collections::HashMap;

use lodwright_contract::{Request, WarningRecord};
use lodwright_core::lights::FarLightSource;
use lodwright_core::objects::Instance;
use lodwright_core::plugin::{BaseObject, Plugin};
use lodwright_core::worldspace::Worldspace;
use lodwright_gen::{FolderAssets, IncludeRules, Surfaces};

use crate::Error;
use crate::generate::{far_model_without_flag, load_order_error};

/// The smallest light radius (game units) that gets a far light point (`objects.far_lights`): street lamps and
/// building lights, not candles and small fixtures. Own design.
const FAR_LIGHT_MIN_RADIUS: u32 = 256;

/// The objects that a request takes in one world.
pub(crate) struct WorldObjects {
    pub(crate) instances: Vec<Instance>,
    /// The cell from which the blocks of the world are counted.
    anchor: (i32, i32),
    /// References that an include rule matches and that are disabled when the game starts.
    held_back: usize,
    include: IncludeRules,
    own_references: Vec<Instance>,
    own_bounds: HashMap<u32, [i16; 6]>,
    far_lights: Vec<FarLightSource>,
}

fn rules_error(detail: String) -> Error {
    Error::new(
        "request_invalid",
        "the request's inclusion rules are not valid",
    )
    .with_detail(detail)
}

impl WorldObjects {
    pub(crate) fn collect(
        request: &Request,
        plugins: &[(String, Plugin)],
        world: &Worldspace,
        anchor: (i32, i32),
        assets: &FolderAssets,
    ) -> Result<Self, Error> {
        let id = world.form_id();
        let mut instances = lodwright_core::objects::visible_instances(plugins, id)
            .map_err(|e| load_order_error(&e))?;
        let include = IncludeRules::new(&request.inclusion.include_rules, &request.plugins)
            .map_err(rules_error)?;
        let mut held_back = 0;
        if !include.is_empty() {
            let takes = |b: &BaseObject| {
                b.model
                    .as_deref()
                    .is_some_and(|m| include.matches_base(m, b.signature))
            };
            let matched = lodwright_core::objects::references_where(plugins, id, &takes)
                .map_err(|e| load_order_error(&e))?;
            held_back = include.take(&mut instances, matched.taken, &matched.held_back);
        }
        if request.objects.far_model_without_flag {
            instances.extend(far_model_without_flag(plugins, id, assets, &instances)?);
        }
        let filter = |found: Vec<Instance>| {
            lodwright_gen::filter_instances(found, &request.inclusion, &request.plugins)
                .map_err(rules_error)
        };
        let instances = filter(instances)?;
        // the models the request takes from the shipped far blocks in this world: their shapes are read from the
        // games' own archives, never from a mod's
        let own_models: Vec<&str> = request
            .objects
            .shapes_from_shipped_blocks
            .iter()
            .filter(|rule| rule.world.eq_ignore_ascii_case(world.name()))
            .flat_map(|rule| rule.models.iter().map(String::as_str))
            .collect();
        let own_references = filter(
            lodwright_core::objects::references_of_models(plugins, id, &own_models)
                .map_err(|e| load_order_error(&e))?,
        )?;
        let own_bounds = if own_references.is_empty() {
            HashMap::new()
        } else {
            lodwright_core::objects::base_bounds(plugins).map_err(|e| load_order_error(&e))?
        };
        let far_lights = if request.objects.far_lights {
            lodwright_core::lights::far_light_sources(plugins, id, FAR_LIGHT_MIN_RADIUS)
                .map_err(|e| load_order_error(&e))?
        } else {
            Vec::new()
        };
        Ok(Self {
            instances,
            anchor,
            held_back,
            include,
            own_references,
            own_bounds,
            far_lights,
        })
    }

    /// The warning about the references that an include rule matches and that do not stand when the game starts.
    pub(crate) fn warning(&self, world: &str) -> Option<WarningRecord> {
        let held = self.held_back;
        (held > 0).then(|| {
            WarningRecord::new(
                "include_rule_reference_not_enabled",
                Some(world),
                None,
                std::iter::empty::<String>(),
                Some(held as u64),
                format!(
                    "the include rules match {held} references in {world} that are disabled when the game starts (themselves or through their enable parent); the far view shows what stands at the start, so they are left out"
                ),
            )
        })
    }

    /// Bytes that this holds.
    pub(crate) fn bytes(&self) -> u64 {
        let all = self.instances.iter().chain(&self.own_references);
        let instances: usize = all
            .map(|i| size_of::<Instance>() + i.model.len() + 32)
            .sum();
        let lights = size_of_val(self.far_lights.as_slice()) + self.own_bounds.len() * 64;
        (instances + lights) as u64
    }

    /// Calls `then` with what the generator is told beside the instances.
    pub(crate) fn with_surfaces<R>(
        &self,
        request: &Request,
        world: &Worldspace,
        assets: &FolderAssets,
        threads: usize,
        phase: Option<&dyn Fn(&str)>,
        then: impl FnOnce(Surfaces<'_>) -> R,
    ) -> R {
        let read_own = |path: &str| {
            assets.shipped_read(path, &|archive| {
                !lodwright_core::shipped::is_game_archive(archive)
            })
        };
        let ground = |x: f32, y: f32| world.ground_height(x, y);
        let water = |x: f32, y: f32| {
            // source: cell-size-units
            #[allow(clippy::cast_possible_truncation)] // a cell number of a world fits an i32
            let cell = ((x / 4096.0).floor() as i32, (y / 4096.0).floor() as i32);
            world.water_height(cell.0, cell.1)
        };
        let rule_shapes = |i: &Instance| self.include.generate_for(i);
        then(Surfaces {
            ground: request
                .objects
                .drop_under_terrain
                .then_some(&ground as lodwright_gen::HeightAt),
            water: request
                .objects
                .drop_under_water
                .then_some(&water as lodwright_gen::HeightAt),
            grid_anchor: self.anchor,
            plugins: &request.plugins,
            phase,
            threads,
            own: Some(lodwright_gen::OwnSource {
                references: &self.own_references,
                bounds: &self.own_bounds,
                read: &read_own,
            }),
            full_models: request.objects.shapes_from_full_models.map(|shapes| {
                lodwright_gen::FarLimits {
                    keep: shapes.keep,
                    max_error: shapes.max_error,
                }
            }),
            rule_shapes: self
                .include
                .generates()
                .then_some(&rule_shapes as lodwright_gen::RuleShapes<'_>),
            far_lights: &self.far_lights,
            glow: request.objects.far_glow,
        })
    }
}
