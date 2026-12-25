// SPDX-License-Identifier: GPL-3.0-only
//! A made-up Instance for the tests of `raul-legacy`, built with the library that `raul` works with.

use std::path::Path;

use nvmod_api::mods::{Edit, EditRequest};
use nvmod_api::{CancelToken, JobError, NoProgress, Outcome, init, profile, stage, target};

fn done<T>(outcome: Result<Outcome<T>, JobError>) {
    assert!(matches!(outcome.unwrap(), Outcome::Done(_)));
}

/// An Instance with the Profile `Default` over a made-up copy of the game at `base`.
pub fn instance(base: &Path, instance: &Path) {
    let request = init::CreateRequest {
        instance: instance.to_owned(),
        base: base.to_owned(),
    };
    done(init::create(&request, &mut NoProgress, &CancelToken::new()));
    let request = profile::CreateRequest {
        instance: instance.to_owned(),
        name: None,
    };
    done(profile::create(
        &request,
        &mut NoProgress,
        &CancelToken::new(),
    ));
}

/// Makes an empty Mod, at the top of the list.
#[allow(dead_code)]
pub fn add_mod(instance: &Path, name: &str) {
    let request = EditRequest {
        instance: instance.to_owned(),
        profile: None,
        name: name.to_owned(),
        edit: Edit::Create { to: None },
        dry_run: false,
    };
    done(nvmod_api::mods::edit(
        &request,
        &mut NoProgress,
        &CancelToken::new(),
    ));
}

/// Builds the Staging tree of the Profile.
#[allow(dead_code)]
pub fn stage(instance: &Path, copy: bool) {
    let request = stage::StageRequest {
        instance: instance.to_owned(),
        profile: None,
        copy,
        full: false,
    };
    done(stage::stage(&request, &mut NoProgress, &CancelToken::new()));
}

/// Makes nv-rs the engine of the Instance.
#[allow(dead_code)]
pub fn choose_nv_rs(instance: &Path) {
    let request = target::SetRequest {
        instance: instance.to_owned(),
        target: target::Target::NvRs,
    };
    done(target::set(&request, &mut NoProgress, &CancelToken::new()));
}
