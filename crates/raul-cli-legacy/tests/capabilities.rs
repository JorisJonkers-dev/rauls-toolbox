// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! A program that links nv-rs tells an Instance what the engine can do, where the Doctor reads it.

use nvmod_testkit::BaseBuilder;
use raul_testkit::{covers, ids};

mod world;

const CAPABILITIES: &str = r#"{"schema_version":1,"extenders":[]}"#;

#[test]
fn a_run_writes_what_the_engine_can_do_into_the_instance() {
    covers(&[ids::play::launch::ENGINE_TARGET]);
    raul_core::capabilities::provide(CAPABILITIES);
    let temp = nvdata_testkit::TempDir::new("legacy-capabilities");
    let (base, instance) = (temp.path().join("base"), temp.path().join("instance"));
    BaseBuilder::steam().write(&base);
    world::instance(&base, &instance);
    world::choose_nv_rs(&instance);
    // A file that is no program: everything before the start happens, and the start fails.
    let viewer = temp.path().join("viewer.txt");
    std::fs::write(&viewer, "made up").unwrap();
    let line = ["run", "game", "--instance", instance.to_str().unwrap()];
    let args: Vec<String> = [&line[..], &["--viewer", viewer.to_str().unwrap()]]
        .concat()
        .iter()
        .map(|word| (*word).to_owned())
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = raul_cli_legacy::run_in(Some(temp.path()), &args, &mut out, &mut err);
    assert_eq!(code, raul_cli_legacy::FAILED);
    let written = std::fs::read_to_string(instance.join("nv-rs").join("capabilities.json"));
    assert_eq!(written.unwrap(), CAPABILITIES);
}
