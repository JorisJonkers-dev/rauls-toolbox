// SPDX-License-Identifier: GPL-3.0-only

//! What the rules of a request make of single references: which one an include rule takes in although nothing marks it
//! visible from far, and which one an exclusion rule leaves out.

use std::collections::HashSet;

use lodwright_contract::Request;
use lodwright_core::objects::{Candidate, Instance};
use lodwright_core::plugin::Plugin;
use lodwright_gen::{FolderAssets, IncludeRules, filter_instances};

use crate::Error;
use crate::generate::far_model_without_flag;

/// The rules of `request` in one world.
pub(super) struct Rules<'a> {
    request: &'a Request,
    include: IncludeRules,
    /// The references that are taken because their model has a far model.
    unmarked: HashSet<u32>,
}

fn invalid(why: String) -> Error {
    Error::new(
        "request_invalid",
        "the request's inclusion rules are not valid",
    )
    .with_detail(why)
}

impl<'a> Rules<'a> {
    pub(super) fn new(
        request: &'a Request,
        plugins: &[(String, Plugin)],
        world: u32,
        assets: &FolderAssets,
    ) -> Result<Self, Error> {
        let include = IncludeRules::new(&request.inclusion.include_rules, &request.plugins)
            .map_err(invalid)?;
        let unmarked = if request.objects.far_model_without_flag {
            far_model_without_flag(plugins, world, assets, &[])?
        } else {
            Vec::new()
        };
        Ok(Self {
            request,
            include,
            unmarked: unmarked.iter().map(|found| found.reference).collect(),
        })
    }

    /// Why the run leaves `found` out, or nothing when it takes it.
    pub(super) fn left_out_because(&self, found: &Candidate) -> Result<Option<String>, Error> {
        let instance = &found.instance;
        let taken = self.unmarked.contains(&instance.reference)
            || (found.stands_at_the_start() && self.include.matches(instance));
        if let Some(why) = found.left_out_because().filter(|_| !taken) {
            return Ok(Some(why.to_owned()));
        }
        if !self.request.objects.enabled {
            return Ok(Some("the settings build no distant objects".to_owned()));
        }
        let kept = filter_instances(
            vec![instance.clone()],
            &self.request.inclusion,
            &self.request.plugins,
        )
        .map_err(invalid)?;
        Ok(kept
            .is_empty()
            .then(|| "a setting leaves out its plugin, its record or its model".to_owned()))
    }

    /// Whether the run makes the far shape of `instance` from its full model when it has no far model.
    pub(super) fn makes_a_shape(&self, instance: &Instance) -> bool {
        self.request.objects.shapes_from_full_models.is_some()
            || self.include.generate_for(instance).is_some()
    }
}
