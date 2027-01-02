// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The opt-in update check against the Toolbox's GitHub Releases (ADR-0005).

use nvbase_fetch::{FetchError, Header, ScriptedFetcher, Step};
use raul_core::update::{
    MAX_LIST_BYTES, RELEASES_URL, Release, Settings, check, newer_releases, unstamped,
};
use raul_testkit::{covers, ids};

const RELEASES: &str = r#"[
  {"tag_name": "raul-v0.3.0-rc.1", "prerelease": true, "draft": false, "html_url": "https://example.invalid/rc"},
  {"tag_name": "raul-v0.2.0", "prerelease": false, "draft": false, "html_url": "https://example.invalid/0.2.0"},
  {"tag_name": "raul-v0.4.0", "prerelease": false, "draft": true, "html_url": "https://example.invalid/draft"},
  {"tag_name": "nvengine-v9.0.0", "prerelease": false, "draft": false, "html_url": "https://example.invalid/eng"},
  {"tag_name": "raul-v0.1.0", "prerelease": false, "draft": false, "html_url": "https://example.invalid/0.1.0"}
]"#;

/// The newest release that is newer than `current`.
fn newer_release(current: &str, list: &str) -> Result<Option<Release>, String> {
    Ok(newer_releases(current, list)?.into_iter().next())
}

#[test]
fn a_newer_release_is_offered() {
    covers(&[ids::update::check::NEWER_OFFERED]);
    let r = newer_release("0.1.0", RELEASES).unwrap().unwrap();
    assert_eq!(r.version, "0.2.0");
    assert_eq!(r.url, "https://example.invalid/0.2.0");
}

#[test]
fn the_running_version_is_not_offered_again() {
    assert_eq!(newer_release("0.2.0", RELEASES).unwrap(), None);
}

#[test]
fn a_version_ten_is_newer_than_version_nine() {
    let json =
        r#"[{"tag_name": "raul-v0.10.0", "prerelease": false, "draft": false, "html_url": "u"}]"#;
    assert_eq!(
        newer_release("0.9.0", json).unwrap().unwrap().version,
        "0.10.0"
    );
}

#[test]
fn drafts_and_prereleases_are_never_offered() {
    covers(&[ids::update::check::NO_DRAFTS]);
    let r = newer_release("0.2.0", RELEASES).unwrap();
    assert!(r.is_none(), "{r:?}");
}

#[test]
fn update_checks_are_off_until_the_person_turns_them_on() {
    covers(&[ids::update::check::OFF_BY_DEFAULT]);
    let dir = nvdata_testkit::TempDir::new("raul-settings-missing");
    assert!(!Settings::load(&dir.path().join("settings.toml")).check_for_updates);
}

#[test]
fn a_saved_setting_is_read_back() {
    let dir = nvdata_testkit::TempDir::new("raul-settings");
    let path = dir.path().join("raul/settings.toml");
    Settings {
        check_for_updates: true,
        ..Settings::default()
    }
    .save(&path)
    .unwrap();
    assert!(Settings::load(&path).check_for_updates);
}

#[test]
fn saving_the_update_setting_keeps_the_other_settings() {
    let dir = nvdata_testkit::TempDir::new("raul-settings-keep");
    let path = dir.path().join("settings.toml");
    std::fs::write(&path, "theme = \"bleach\"\ncheck_for_updates = false\n").unwrap();
    Settings {
        check_for_updates: true,
        ..Settings::default()
    }
    .save(&path)
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("theme = \"bleach\""), "{text}");
    assert!(Settings::load(&path).check_for_updates);
}

#[test]
fn a_settings_file_that_does_not_parse_is_not_overwritten() {
    let dir = nvdata_testkit::TempDir::new("raul-settings-bad");
    let path = dir.path().join("settings.toml");
    std::fs::write(&path, "check_for_updates = [oops").unwrap();
    assert!(
        Settings {
            check_for_updates: true,
            ..Settings::default()
        }
        .save(&path)
        .is_err()
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "check_for_updates = [oops"
    );
}

#[test]
fn a_release_is_newer_than_its_own_pre_releases() {
    let json =
        r#"[{"tag_name": "raul-v0.2.0", "prerelease": false, "draft": false, "html_url": "u"}]"#;
    for running in ["0.1.0-dev.7", "0.2.0-dev.7", "0.2.0-rc.1", "0.2.0-rc.10"] {
        assert_eq!(
            newer_release(running, json).unwrap().unwrap().version,
            "0.2.0",
            "{running}"
        );
    }
    assert_eq!(newer_release("0.2.1-dev.1", json).unwrap(), None);
}

#[test]
fn a_build_from_the_source_tree_is_unstamped_and_a_release_is_never_unstamped() {
    assert!(unstamped("0.0.0"));
    assert!(unstamped("0.0.0-dev.123"));
    assert!(!unstamped("0.0.1"));
    assert!(!unstamped("0.10.0"));
    assert!(!unstamped("0.1.0-dev.7"));
}

#[test]
fn a_tag_with_a_pre_release_part_is_never_offered_even_when_not_marked() {
    let json = r#"[
      {"tag_name": "raul-v0.3.0-rc.2", "prerelease": false, "draft": false, "html_url": "rc"},
      {"tag_name": "raul-v0.2.0", "prerelease": false, "draft": false, "html_url": "0.2.0"}
    ]"#;
    assert_eq!(
        newer_release("0.1.0", json).unwrap().unwrap().version,
        "0.2.0"
    );
    assert_eq!(newer_release("0.3.0-rc.1", json).unwrap(), None);
}

#[test]
fn build_metadata_does_not_make_a_release_newer() {
    let json = r#"[{"tag_name": "raul-v0.2.0+linux.9", "prerelease": false, "draft": false, "html_url": "u"}]"#;
    assert_eq!(newer_release("0.2.0", json).unwrap(), None);
    assert_eq!(newer_release("0.2.0+build.1", json).unwrap(), None);
    assert_eq!(
        newer_release("0.1.0+build.1", json)
            .unwrap()
            .unwrap()
            .version,
        "0.2.0+linux.9"
    );
}

#[test]
fn a_tag_that_is_not_semver_is_skipped() {
    let json = r#"[
      {"tag_name": "raul-v0.9", "prerelease": false, "draft": false, "html_url": "short"},
      {"tag_name": "nightly", "prerelease": false, "draft": false, "html_url": "name"},
      {"tag_name": "raul-v0.2.0", "prerelease": false, "draft": false, "html_url": "0.2.0"}
    ]"#;
    assert_eq!(
        newer_release("0.1.0", json).unwrap().unwrap().version,
        "0.2.0"
    );
}

#[test]
fn a_running_version_that_is_not_semver_is_an_error() {
    assert!(newer_release("0.2", RELEASES).is_err());
    assert!(newer_release("0.2.0.1", RELEASES).is_err());
}

#[test]
fn the_check_asks_for_the_release_list_over_https_and_reads_the_answer() {
    covers(&[ids::update::check::HTTPS_ONLY]);
    let fetcher = ScriptedFetcher::new([Step::file(RELEASES)]);
    let newer = check(&fetcher, "0.1.0").unwrap().remove(0);
    assert_eq!(newer.version, "0.2.0");
    let asked = fetcher.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].url.as_str(), RELEASES_URL);
    assert!(RELEASES_URL.starts_with("https://"));
    let names: Vec<_> = asked[0].headers.iter().map(Header::name).collect();
    assert_eq!(names, ["Accept"], "nothing about the person");
}

#[test]
fn a_check_that_fails_names_the_address_and_what_to_do() {
    covers(&[ids::update::check::FAILURE_SAYS_WHY]);
    let refused = ScriptedFetcher::new([Step::Fails(FetchError::Refused(403))]);
    let e = check(&refused, "0.1.0").unwrap_err();
    assert!(e.contains(RELEASES_URL) && e.contains("HTTP 403"), "{e}");
    assert!(e.contains("try again in about"), "{e}");
}

#[test]
fn a_release_list_that_is_too_large_is_refused() {
    let large = vec![b' '; usize::try_from(MAX_LIST_BYTES).unwrap() + 1];
    let e = check(&ScriptedFetcher::new([Step::file(large)]), "0.1.0").unwrap_err();
    assert!(e.contains("bigger"), "{e}");
}

#[test]
fn the_lod_acknowledgement_is_kept_beside_the_update_setting() {
    let dir = nvdata_testkit::TempDir::new("raul-settings-lod");
    let path = dir.path().join("settings.toml");
    assert!(!Settings::load(&path).lod_advanced_understood);
    Settings {
        lod_advanced_understood: true,
        ..Settings::default()
    }
    .save(&path)
    .unwrap();
    let mut s = Settings::load(&path);
    assert!(s.lod_advanced_understood);
    s.check_for_updates = true;
    s.save(&path).unwrap();
    let back = Settings::load(&path);
    assert!(back.lod_advanced_understood && back.check_for_updates);
}

#[test]
fn the_benchmark_window_is_minimized_until_chosen_and_is_kept_beside_the_other_settings() {
    use raul_core::update::BenchWindow;
    let dir = nvdata_testkit::TempDir::new("raul-settings-bench-window");
    let path = dir.path().join("settings.toml");
    assert_eq!(
        Settings::load(&path).benchmark_window,
        BenchWindow::Minimized
    );
    let mut s = Settings::load(&path);
    s.benchmark_window = BenchWindow::FullScreen;
    s.check_for_updates = true;
    s.save(&path).unwrap();
    let back = Settings::load(&path);
    assert_eq!(back.benchmark_window, BenchWindow::FullScreen);
    assert!(back.check_for_updates);
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("benchmark_window = \"fullscreen\"")
    );
    // A word the file does not know falls back to the default with the rest of the file.
    std::fs::write(&path, "benchmark_window = \"windowed\"\n").unwrap();
    assert_eq!(
        Settings::load(&path).benchmark_window,
        BenchWindow::Minimized
    );
}

#[test]
fn a_benchmark_window_is_read_by_its_word() {
    use raul_core::update::BenchWindow;
    for mode in BenchWindow::ALL {
        assert_eq!(BenchWindow::parse(mode.word()), Some(mode));
    }
    assert_eq!(
        BenchWindow::parse("Full-Screen"),
        Some(BenchWindow::FullScreen)
    );
    assert_eq!(
        BenchWindow::parse("minimised"),
        Some(BenchWindow::Minimized)
    );
    assert_eq!(BenchWindow::parse("windowed"), None);
}
