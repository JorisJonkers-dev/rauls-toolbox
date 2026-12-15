// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
//! The audio checks of the manifest preflight, run with the real audio parameter checker. They were tests of the
//! preflight in `ttwright-core`; the checker now lives in this crate behind the `AssetMedia` seam of `ttwright-api`.

use serde_json::json;
use ttwright_api::app::{GameNeeds, InstallError, check_manifest};
use ttwright_api::services::ManifestLoader;
use ttwright_contract::ErrorCode;
use ttwright_media::Media;
use ttwright_testkit::Manifest;

fn run(m: &Manifest) -> Result<GameNeeds, InstallError> {
    let manifest =
        ManifestLoader::load_from_bytes(&serde_json::to_vec(&m.build()).unwrap()).unwrap();
    let assets = ManifestLoader::parse_assets(&manifest).unwrap();
    check_manifest(&manifest, &assets, 0, &Media)
}

fn feature(m: &Manifest) -> String {
    let e = run(m).unwrap_err();
    assert_eq!(e.code, ErrorCode::UnsupportedFeature, "{e}");
    e.feature.unwrap()
}

fn base() -> Manifest {
    let mut m = Manifest::new("Tale of Two Wastelands", "3.4.0");
    m.variable("FO3ROOT", 4, Some("HKLM\\Software\\x"));
    m.variable("SUB", 0, Some("%DESTINATION%\\Sub"));
    m.location("FO3 Data", 0, "%FO3DATA%");
    m.location("Out", 0, "%SUB%");
    m.archive_target("Out.bsa", "%DESTINATION%\\Out.bsa");
    m.asset(0, "", 0, 1, "a.txt", None);
    m.asset(
        5,
        "-f:24000 -q:5",
        0,
        1,
        "sound\\a.wav",
        Some("sound\\a.ogg"),
    );
    m.post_command("cmd.exe /C ren \"%DESTINATION%\\a\" \"b\"");
    m.file_attr("%DESTINATION%\\b", "2010-10-19T12:00:00+02:00");
    m.check(json!({"Type": 0, "Loc": 0, "File": "a.txt", "Checksums": "00000000"}));
    m
}

#[test]
fn audio_parameters_and_formats_are_checked() {
    let mut m = base();
    m.asset(4, "-f:22050 -b:96", 0, 1, "a.ogg", None);
    assert_eq!(feature(&m), "audio_param:-b");
    let mut m = base();
    m.asset(5, "", 0, 1, "a.wav", Some("a.xwm"));
    assert_eq!(feature(&m), "audio_format:xwm");
}

#[test]
fn the_ttw_radio_parameters_and_a_personal_folder_location_are_accepted() {
    let mut m = base();
    m.variable("USERPROFILE", 2, None);
    m.variable("GAMEINI", 0, Some("%USERPROFILE%\\My Games"));
    m.location("Documents", 0, "%GAMEINI%");
    m.asset(5, "-c:2 -fmt:mp3 -b:192", 0, 1, "a.mp3", None);
    m.asset(5, "", 0, 1, "b.wav", Some("b.wav"));
    m.asset(5, "-f:24000 -q:5", 0, 1, "c.wav", Some("c.wav"));
    assert!(run(&m).is_ok());
}

#[test]
fn audio_parameter_values_that_cannot_be_honoured_are_refused() {
    for (params, target, expect) in [
        ("-b:100", "a.mp3", "audio_param:-b:100"),
        ("-c:6", "a.mp3", "audio_param:-c:6"),
        ("-fmt:flac", "a.mp3", "audio_param:-fmt:flac"),
        ("-z:1", "a.mp3", "audio_param:-z"),
        ("-fmt:ogg", "a.mp3", "audio_param:asset-2"),
        ("-b:192", "a.wav", "audio_param:asset-2"),
    ] {
        let mut m = base();
        m.asset(5, params, 0, 1, "a.wav", Some(target));
        assert_eq!(feature(&m), expect, "{params} -> {target}");
    }
}
