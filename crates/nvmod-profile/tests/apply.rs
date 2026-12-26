// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-profile
//! The one join the unit tests cannot show: the public API of the crate on a made-up Instance and a made-up Proton
//! prefix, apply then finish. The rules (what is placed, saved, put back, refused or rolled back) are unit tests in
//! `src/golden.rs`, `src/txn.rs` and the other modules.

use nvdata_testkit::{TempDir, write_file};
use nvmod_instance::NvmodInstance;
use nvmod_profile::{Target, apply, finish};
use nvmod_testkit::BaseBuilder;
use nvmod_testkit::{covers, ids};
use std::fs;

#[test]
fn a_profile_is_placed_in_a_prefix_and_what_the_game_wrote_comes_back() {
    covers(&[ids::run::prefix::LOCAL_SETTINGS]);
    let base = TempDir::new("pj-base");
    BaseBuilder::steam().write(base.path());
    let scratch = TempDir::new("pj");
    let root = scratch.path().join("inst");
    let prefix = scratch.path().join("prefix");
    let instance = NvmodInstance::create(&root, base.path()).expect("create the Instance");
    instance.create_profile("A").expect("create the profile");
    fs::create_dir_all(prefix.join("pfx/drive_c/users/steamuser/Documents/My Games"))
        .expect("prefix");
    fs::create_dir_all(prefix.join("pfx/drive_c/users/steamuser/AppData/Local")).expect("prefix");
    write_file(
        &root,
        "profiles/A/settings.ini",
        b"[General]\r\nLocalSettings=true\r\n",
    );
    write_file(
        &root,
        "profiles/A/fallout.ini",
        b"[General]\r\nfrom=profile\r\n",
    );
    let target = Target::from_prefix(&prefix, nvmod_instance::Game::NewVegas).expect("a prefix");

    let report = apply(&instance, "A", &target, false).expect("apply");
    assert_eq!(report.status, "applied");
    assert_eq!(
        fs::read(target.my_games.join("fallout.ini")).expect("placed"),
        b"[General]\r\nfrom=profile\r\n"
    );

    fs::write(
        target.my_games.join("fallout.ini"),
        b"[General]\r\nfrom=game\r\n",
    )
    .expect("the game writes");
    let report = finish(&instance, &target, false).expect("finish");
    assert_eq!(report.status, "collected");
    assert_eq!(
        fs::read(root.join("profiles/A/fallout.ini")).expect("collected"),
        b"[General]\r\nfrom=game\r\n"
    );
}
