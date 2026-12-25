// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! The Doctor job, called in process on synthetic fixtures: a base copy, an nvmod Instance and a Mod Organizer 2
//! instance. Plugins and executables are synthetic headers built by the testkit; no game data is used.

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{PeBuilder, TempDir, write_file};
use nvmod_api::doctor::{CheckOutput, CheckRequest, OPEN_REFUSAL, Report, Severity, Target};
use nvmod_api::{CancelToken, ErrorKind, JobError, NoProgress, Outcome};
use nvmod_instance::NvmodInstance;
use nvmod_testkit::{BaseBuilder, Mo2Builder, ModSpec, snapshot};
use nvmod_testkit::{covers, ids};
use std::fs;
use std::path::PathBuf;

const MASTERLIST: &str = r"
globals:
  - {type: say, content: 'Masterlist for tests'}
";

/// The job name of a Doctor refusal or failure that is not about the Instance file's schema.
const CHECK: &str = "doctor.check";

fn run(target: Target, fail_on: Severity) -> Result<Outcome<CheckOutput>, JobError> {
    nvmod_api::doctor::check(
        &CheckRequest { target, fail_on },
        &mut NoProgress,
        &CancelToken::new(),
    )
}

fn done(target: Target, fail_on: Severity) -> CheckOutput {
    run(target, fail_on)
        .expect("the check runs")
        .done()
        .expect("not cancelled")
}

fn refused(target: Target) -> JobError {
    run(target, Severity::Error).expect_err("refused")
}

/// An nvmod Instance with a Default profile, staged, and a masterlist beside it. No Mods.
struct Instance {
    base: TempDir,
    inst: TempDir,
}

impl Instance {
    fn new() -> Self {
        let base = TempDir::new("doctor-base");
        BaseBuilder::steam().write(base.path());
        write_file(base.path(), "nvse_1_4.dll", &PeBuilder::dll().build());
        write_file(
            base.path(),
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let inst = TempDir::new("doctor-inst");
        let root = inst.path().join("fnv");
        let instance = NvmodInstance::create(&root, base.path()).expect("create the Instance");
        instance
            .create_profile("Default")
            .expect("create the profile");
        nvmod_deploy::stage(&instance, "Default", nvmod_deploy::Options::default()).expect("stage");
        fs::write(inst.path().join("masterlist.yaml"), MASTERLIST).expect("masterlist");
        Self { base, inst }
    }

    fn root(&self) -> PathBuf {
        self.inst.path().join("fnv")
    }

    fn masterlist(&self) -> PathBuf {
        self.inst.path().join("masterlist.yaml")
    }

    fn target(&self) -> Target {
        Target::Instance {
            folder: self.root(),
            profile: None,
            game: None,
            masterlist: Some(self.masterlist()),
            catalog: None,
        }
    }
}

/// A Mod Organizer 2 instance with a Default and an Other profile, Default selected. Its JIP plugin has a
/// Nexus id that does not match its mod folder, so the Doctor has a warning to report.
fn mo2() -> (TempDir, TempDir) {
    let game = TempDir::new("doctor-game");
    write_file(
        game.path(),
        "FalloutNV.exe",
        &PeBuilder::exe()
            .versions([1, 4, 0, 525], [1, 4, 0, 525])
            .large_address_aware(true)
            .import("nvse_steam_loader.dll")
            .build(),
    );
    write_file(game.path(), "FalloutNV_backup.exe", b"b");
    write_file(
        game.path(),
        "nvse_1_4.dll",
        &PeBuilder::dll()
            .versions([6, 4, 0, 0], [6, 4, 0, 0])
            .build(),
    );
    let root = TempDir::new("doctor-mo2");
    Mo2Builder::new(game.path())
        .mod_dir(ModSpec::new("JIP LN NVSE Plugin").file(
            "NVSE/Plugins/jip_nvse.dll",
            &PeBuilder::nvse_plugin().nvse_version(1, 3).build(),
        ))
        .mod_dir(ModSpec::new("MAC-TEN").nexus(10, "14.5"))
        .profile(
            "Default",
            &["+JIP LN NVSE Plugin", "+MAC-TEN"],
            &["FalloutNV.esm"],
        )
        .profile("Other", &[], &[])
        .selected("Default")
        .write(root.path());
    (game, root)
}

fn mo2_target(game: &TempDir, root: &TempDir) -> Target {
    Target::Instance {
        folder: root.path().to_path_buf(),
        profile: None,
        game: Some(game.path().to_path_buf()),
        masterlist: None,
        catalog: None,
    }
}

#[test]
fn a_base_copy_is_checked_and_reported_without_writing() {
    covers(&[ids::api::jobs::DOCTOR_JOB]);
    let dir = TempDir::new("doctor-steam");
    BaseBuilder::steam().write(dir.path());
    let before = snapshot(dir.path());
    let out = done(
        Target::Base {
            folder: dir.path().to_path_buf(),
        },
        Severity::Error,
    );
    let Report::Base(report) = &out.report else {
        panic!("a base copy is reported as a base copy");
    };
    assert!(report.exe.is_some(), "the executable is found");
    assert!(!out.found, "{:?}", report.findings);
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn an_nvmod_instance_is_checked_and_reported_as_an_instance() {
    let s = Instance::new();
    let out = done(s.target(), Severity::Error);
    let Report::Instance(report) = &out.report else {
        panic!("an nvmod Instance is reported as one");
    };
    assert!(report.target.is_some(), "the Instance's target is reported");
    assert!(!out.found, "{:?}", report.findings);
}

#[test]
fn a_mod_organizer_instance_is_checked_and_the_fail_on_severity_decides_found() {
    covers(&[ids::api::jobs::DOCTOR_JOB]);
    let (game, root) = mo2();
    let at_error = done(mo2_target(&game, &root), Severity::Error);
    assert!(matches!(at_error.report, Report::Mo2(_)));
    assert!(!at_error.found, "only warnings: below the default error");
    let at_warning = done(mo2_target(&game, &root), Severity::Warning);
    assert!(at_warning.found, "a warning is found at --fail-on warning");
    assert!(
        at_warning.report.to_text().contains("meta.modid-mismatch"),
        "{}",
        at_warning.report.to_text()
    );
}

#[test]
fn a_base_copy_the_doctor_refuses_is_a_refusal_with_copyable_text() {
    let dir = TempDir::new("doctor-epic");
    BaseBuilder::epic().write(dir.path());
    let error = refused(Target::Base {
        folder: dir.path().to_path_buf(),
    });
    assert_eq!(error.kind, ErrorKind::Refused);
    assert_eq!(error.job, CHECK);
    assert_ne!(error.summary, "");
    assert!(error.copy_text().contains("job: doctor.check"));
}

#[test]
fn a_base_folder_that_is_not_a_folder_is_a_refusal() {
    let dir = TempDir::new("doctor-gone");
    let error = refused(Target::Base {
        folder: dir.path().join("missing"),
    });
    assert_eq!(error.kind, ErrorKind::Refused);
    assert!(error.summary.contains("is not a folder"), "{error}");
}

#[test]
fn an_instance_file_from_a_newer_schema_is_refused_under_the_open_job() {
    let s = Instance::new();
    write_file(
        &s.root(),
        "nvmod-instance.json",
        br#"{"schema_version":3,"base":"/x","storefront":"steam","target":"vanilla"}"#,
    );
    let error = refused(s.target());
    assert_eq!(error.kind, ErrorKind::Refused);
    assert_eq!(error.job, OPEN_REFUSAL);
    assert!(error.summary.contains("newer"), "{error}");
}

#[test]
fn an_instance_file_that_cannot_be_read_is_a_failure_not_a_refusal() {
    let s = Instance::new();
    write_file(&s.root(), "nvmod-instance.json", b"not json");
    let error = run(s.target(), Severity::Error).expect_err("fails");
    assert_eq!(error.kind, ErrorKind::Failed);
    assert_eq!(error.job, CHECK);
}

#[test]
fn a_catalogue_that_cannot_be_read_is_a_refusal_naming_the_file() {
    let s = Instance::new();
    let target = Target::Instance {
        folder: s.root(),
        profile: None,
        game: None,
        masterlist: None,
        catalog: Some(s.inst.path().join("missing.toml")),
    };
    let error = refused(target);
    assert_eq!(error.kind, ErrorKind::Refused);
    assert_eq!(error.job, CHECK);
    assert!(error.summary.contains("missing.toml"), "{error}");
}

#[test]
fn an_instance_profile_it_does_not_have_is_a_refusal() {
    let s = Instance::new();
    let target = Target::Instance {
        folder: s.root(),
        profile: Some("Nope".to_owned()),
        game: None,
        masterlist: None,
        catalog: None,
    };
    let error = refused(target);
    assert_eq!(error.kind, ErrorKind::Refused);
    assert!(error.summary.contains("Nope"), "{error}");
}

#[test]
fn a_folder_that_is_not_a_mod_organizer_instance_is_a_failure() {
    let dir = TempDir::new("doctor-none");
    let error = run(
        Target::Instance {
            folder: dir.path().to_path_buf(),
            profile: None,
            game: None,
            masterlist: None,
            catalog: None,
        },
        Severity::Error,
    )
    .expect_err("fails");
    assert_eq!(error.kind, ErrorKind::Failed);
    assert!(error.summary.contains("Mod Organizer 2"), "{error}");
}

#[test]
fn a_mod_organizer_instance_without_a_selected_profile_is_a_failure() {
    let dir = TempDir::new("doctor-no-profile");
    write_file(dir.path(), "ModOrganizer.ini", b"[General]\r\n");
    let error = run(
        Target::Instance {
            folder: dir.path().to_path_buf(),
            profile: None,
            game: None,
            masterlist: None,
            catalog: None,
        },
        Severity::Error,
    )
    .expect_err("fails");
    assert_eq!(error.kind, ErrorKind::Failed);
    assert!(error.summary.contains("no selected profile"), "{error}");
}

#[test]
fn a_mod_organizer_profile_name_that_is_not_a_folder_name_is_a_failure() {
    let (game, root) = mo2();
    let target = Target::Instance {
        folder: root.path().to_path_buf(),
        profile: Some("../x".to_owned()),
        game: Some(game.path().to_path_buf()),
        masterlist: None,
        catalog: None,
    };
    let error = run(target, Severity::Error).expect_err("fails");
    assert_eq!(error.kind, ErrorKind::Failed);
    assert!(
        error.summary.contains("not a profile folder name"),
        "{error}"
    );
}

#[test]
fn a_check_whose_cancel_is_set_before_the_call_stops_at_once_and_changes_nothing() {
    let s = Instance::new();
    let before = snapshot(s.inst.path());
    let cancel = CancelToken::new();
    cancel.cancel();
    let request = CheckRequest {
        target: s.target(),
        fail_on: Severity::Error,
    };
    let outcome = nvmod_api::doctor::check(&request, &mut NoProgress, &cancel).expect("no error");
    assert!(matches!(outcome, Outcome::Cancelled));
    assert_eq!(snapshot(s.inst.path()), before);
}

#[test]
fn a_check_cancelled_during_its_work_stops_before_the_next_step_and_changes_nothing() {
    let s = Instance::new();
    let before = snapshot(s.inst.path());
    let cancel = CancelToken::new();
    let request = CheckRequest {
        target: s.target(),
        fail_on: Severity::Error,
    };
    // The first step starts the work; the stop is asked for from inside that first event.
    let mut events = Vec::new();
    let mut progress = |event: &nvmod_api::Event| {
        events.push(format!("{event:?}"));
        cancel.cancel();
    };
    let outcome = nvmod_api::doctor::check(&request, &mut progress, &cancel).expect("no error");
    assert!(matches!(outcome, Outcome::Cancelled), "cancelled mid-run");
    assert_eq!(events.len(), 1, "only the first step ran: {events:?}");
    assert_eq!(snapshot(s.inst.path()), before, "nothing was written");
}

#[test]
fn a_request_without_fail_on_takes_the_error_severity() {
    let request: CheckRequest =
        serde_json::from_str(r#"{"target": {"kind": "base", "folder": "/b"}}"#).unwrap();
    assert_eq!(request.fail_on, Severity::Error);
    assert_eq!(
        request.target,
        Target::Base {
            folder: PathBuf::from("/b")
        }
    );
}

#[test]
fn a_check_request_round_trips_through_json() {
    let request = CheckRequest {
        target: Target::Instance {
            folder: PathBuf::from("/x"),
            profile: Some("Default".to_owned()),
            game: Some(PathBuf::from("/g")),
            masterlist: None,
            catalog: Some(PathBuf::from("/c.toml")),
        },
        fail_on: Severity::Warning,
    };
    let text = serde_json::to_string(&request).unwrap();
    let back: CheckRequest = serde_json::from_str(&text).unwrap();
    assert_eq!(back, request);
}

/// The lists, the libraries and the refused paths of an Instance, asked as `raul doctor` asks (`uniform::doctor`).
mod mods_of_an_instance {
    use super::*;
    use nvmod_api::uniform::{self, DoctorOutcome};

    /// A catalogue with everything that the checks of a library look at.
    const CATALOG: &str = r#"
schema = 1
[[plugin]]
id = "needy"
name = "Needy"
dll = "needy.dll"
ini = ["needy.ini"]
requires = ["helper", "script-base"]
conflicts = ["rival"]
provenance = { source = "s", verified_on = "2026-01-01", verified = true }
[[plugin]]
id = "helper"
name = "Helper"
dll = "helper.dll"
provenance = { source = "s", verified_on = "2026-01-01", verified = true }
provided_by = { nv-rs = { kind = "builtin-full", extender = "helper" } }
[[plugin]]
id = "script-base"
name = "Script Base"
dll = "script_base.dll"
role = "extender"
provenance = { source = "s", verified_on = "2026-01-01", verified = true }
[[plugin]]
id = "rival"
name = "Rival"
dll = "rival.dll"
replaced_by = "helper"
provenance = { source = "s", verified_on = "2026-01-01", verified = true }
[[mod]]
name = "Wrong Page"
nexus_mod_id = 7
provenance = { source = "s", verified_on = "2026-01-01", verified = true }
[[mod]]
name = "No Page"
nexus_mod_id = 8
provenance = { source = "s", verified_on = "2026-01-01", verified = true }
"#;

    impl Instance {
        fn file(&self, path: &str, bytes: &[u8]) -> &Self {
            write_file(&self.root(), path, bytes);
            self
        }

        /// Writes the list of the Mods, the highest priority first.
        fn mods(&self, lines: &str) -> &Self {
            self.file("profiles/Default/modlist.txt", lines.as_bytes())
        }

        fn stage(&self) -> &Self {
            nvmod_deploy::stage(&self.open(), "Default", nvmod_deploy::Options::default())
                .expect("stage");
            self
        }

        fn open(&self) -> NvmodInstance {
            NvmodInstance::open(&self.root()).expect("open the Instance")
        }

        fn report(&self) -> DoctorOutcome {
            let catalog = self.root().join("catalog.toml");
            let request = CheckRequest {
                target: Target::Instance {
                    folder: self.root(),
                    profile: Some("Default".to_owned()),
                    game: None,
                    masterlist: None,
                    catalog: catalog.is_file().then_some(catalog),
                },
                fail_on: Severity::Error,
            };
            match uniform::doctor(&request, &mut nvbase_jobs::NoProgress, &CancelToken::new()) {
                nvbase_jobs::Outcome::Completed(done) => done,
                other => panic!("the check does not run: {other:?}"),
            }
        }

        fn codes(&self) -> Vec<String> {
            let found = self.report().summary.findings;
            found.into_iter().map(|f| f.code).collect()
        }

        /// The severity, the subject and the sentence of each finding `code`.
        fn found(&self, code: &str) -> Vec<(String, String, String)> {
            let found = self.report().summary.findings;
            found
                .into_iter()
                .filter(|f| f.code == code)
                .map(|f| (f.severity, f.subject, f.message))
                .collect()
        }

        /// The sentence of the only finding `code`, which has this severity and this subject.
        fn only(&self, code: &str, severity: &str, subject: &str) -> String {
            let found = self.found(code);
            let [(is, about, message)] = found.as_slice() else {
                panic!("{code}: {found:?} in {:?}", self.codes());
            };
            assert_eq!((is.as_str(), about.as_str()), (severity, subject), "{code}");
            message.clone()
        }
    }

    fn dll() -> PeBuilder {
        PeBuilder::nvse_plugin().nvse_version(1, 1)
    }

    /// An Instance with the five faults that a folder of Mod Organizer 2 was always checked for.
    fn five_faults() -> Instance {
        let s = Instance::new();
        s.file("mods/Alpha/nvse/plugins/made_up.dll", b"alpha")
            .file("mods/Beta/nvse/plugins/made_up.dll", b"beta")
            .file("mods/Unlisted/readme.txt", b"x")
            .mods("+Alpha\r\n+Beta\r\n+Gone\r\n");
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            s.masterlist(),
            s.root().join("mods").join("Beta").join("leak.txt"),
        )
        .expect("a link");
        s.stage();
        s
    }

    #[test]
    fn a_listed_mod_without_a_folder_and_a_folder_in_no_list_are_found() {
        let s = five_faults();
        let gone = s.only("profile.mod-folder-missing", "warning", "Gone");
        let unlisted = s.only("profile.mod-unlisted", "info", "Unlisted");
        for sentence in [gone, unlisted] {
            assert!(!sentence.contains("MO2"), "{sentence}");
        }
    }

    #[test]
    fn two_mods_with_the_same_library_and_a_library_that_cannot_be_read_are_found() {
        let s = five_faults();
        let shadowed = s.only("plugin.shadowed", "warning", "made_up.dll");
        assert_eq!(
            shadowed,
            "provided by Beta as well; the copy of Alpha wins and the others are hidden"
        );
        s.only("pe.unreadable", "error", "made_up.dll");
        // The other way round in the list, the other copy wins.
        s.mods("+Beta\r\n+Alpha\r\n");
        assert!(
            s.only("plugin.shadowed", "warning", "made_up.dll")
                .contains("the copy of Beta wins")
        );
        // Overwrite wins over every Mod.
        s.file("overwrite/nvse/plugins/made_up.dll", &dll().build());
        assert!(
            s.only("plugin.shadowed", "warning", "made_up.dll")
                .contains("the copy of Overwrite wins")
        );
        assert_eq!(s.found("pe.unreadable"), []);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_a_mod_or_out_of_overwrite_is_found() {
        let s = five_faults();
        assert!(
            s.only("mod.path-refused", "warning", "Beta")
                .contains("leak.txt")
        );
        s.mods("+Alpha\r\n").file("overwrite/a.txt", b"x");
        let link = s.root().join("overwrite").join("out.txt");
        std::os::unix::fs::symlink(s.masterlist(), link).expect("a link");
        assert!(
            s.only("mod.path-refused", "warning", "Overwrite")
                .contains("out.txt")
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_printed_report_of_an_instance_with_the_five_faults() {
        let s = five_faults();
        let done = s.report();
        assert!(done.found, "a library that cannot be read is an error");
        let base = std::fs::canonicalize(s.base.path()).expect("the base copy");
        let text = done.text.replace(&base.display().to_string(), "<base>");
        assert_eq!(
            text,
            include_str!("../../nvmod-cli/tests/golden/doctor-instance.txt")
        );
    }

    #[test]
    fn an_instance_without_a_fault_gets_no_finding_of_a_mod() {
        let s = Instance::new();
        s.file("mods/Good/NVSE/Plugins/good.dll", &dll().build())
            .file("mods/Good/meta.ini", b"[General]\r\nmodid=5\r\n")
            .file("mods/Off/readme.txt", b"x")
            // None of these three belongs on a list.
            .file("mods/Tools_separator/meta.ini", b"[General]\r\n")
            .file("mods/Good_backup2/readme.txt", b"x")
            .file("mods/Elsewhere/readme.txt", b"x")
            .mods("+Good\r\n-Off\r\n-Tools_separator\r\n*DLC: Made Up\r\n");
        s.open().create_profile("Other").expect("another Profile");
        s.file("profiles/Other/modlist.txt", b"-elsewhere\r\n");
        s.stage();
        assert_eq!(s.codes(), ["extender.version-unknown"]);
        // While the list of the other Profile cannot be read, nobody knows whether it names the folder.
        fs::remove_file(s.root().join("profiles/Other/modlist.txt")).expect("remove");
        assert_eq!(s.codes(), ["extender.version-unknown"]);
        s.file("profiles/Other/modlist.txt", b"");
        s.only("profile.mod-unlisted", "info", "Elsewhere");
    }

    #[test]
    fn a_file_of_the_base_copy_is_there_to_be_replaced_and_meets_a_requirement() {
        let s = Instance::new();
        write_file(s.base.path(), "Data/NVSE/Plugins/needy.dll", &dll().build());
        s.file("catalog.toml", CATALOG.as_bytes())
            .file("mods/A/nvse/plugins/needy.dll", &dll().build())
            .file("mods/A/nvse/plugins/needy.ini", b"[x]")
            .mods("+A\r\n");
        assert_eq!(s.found("plugin.shadowed"), []);
        // Only the helper is missing: `extender.missing` tells about the extender.
        let missing = s.only("plugin.missing-requirement", "error", "needy.dll");
        assert!(missing.starts_with("requires helper.dll"), "{missing}");
        s.only("extender.missing", "error", "script_base.dll");
        write_file(
            s.base.path(),
            "Data/nvse/plugins/helper.dll",
            &dll().build(),
        );
        assert_eq!(s.found("plugin.missing-requirement"), []);
    }

    #[test]
    fn on_nv_rs_a_library_that_is_built_in_is_no_missing_requirement() {
        let s = Instance::new();
        s.file("catalog.toml", CATALOG.as_bytes())
            .file("mods/A/nvse/plugins/needy.dll", &dll().build())
            .mods("+A\r\n");
        s.only("plugin.missing-requirement", "error", "needy.dll");
        let mut instance = s.open();
        instance
            .set_target(nvmod_core::Target::NvRs)
            .expect("the target");
        assert_eq!(s.found("plugin.missing-requirement"), []);
    }

    #[test]
    fn what_the_catalogue_says_about_a_library_is_found() {
        let s = Instance::new();
        s.file("catalog.toml", CATALOG.as_bytes())
            .file("mods/A/nvse/plugins/needy.dll", &dll().build())
            .file("mods/A/nvse/plugins/rival.dll", &dll().build())
            .mods("+A\r\n")
            .stage();
        s.only("plugin.ini-missing", "info", "needy.dll");
        s.only("plugin.conflict", "warning", "needy.dll");
        s.only("plugin.replaced", "info", "rival.dll");
    }

    #[test]
    fn what_is_wrong_with_the_file_of_a_library_is_found() {
        let s = Instance::new();
        let plugins = "mods/A/nvse/plugins";
        let long = dll().machine(0x8664).pe32_plus().build();
        s.file(&format!("{plugins}/long.dll"), &long)
            .file(&format!("{plugins}/helper.dll"), &PeBuilder::dll().build())
            .file(&format!("{plugins}/program.dll"), &PeBuilder::exe().build())
            .file(
                &format!("{plugins}/runtime.dll"),
                &dll().import("MSVCP140.dll").build(),
            )
            .mods("+A\r\n");
        s.only("pe.not-32-bit", "error", "long.dll");
        s.only("pe.not-a-dll", "error", "program.dll");
        s.only("pe.needs-vc-runtime", "info", "runtime.dll");
        let strangers: Vec<String> = s
            .found("pe.not-nvse-plugin")
            .into_iter()
            .map(|(severity, subject, _)| format!("{severity} {subject}"))
            .collect();
        assert_eq!(strangers, ["warning helper.dll", "warning program.dll"]);
    }

    #[test]
    fn a_wrong_or_missing_nexus_id_is_found() {
        let s = Instance::new();
        s.file("catalog.toml", CATALOG.as_bytes())
            .file("mods/Wrong Page/meta.ini", b"[General]\r\nmodid=9\r\n")
            .file("mods/No Page/meta.ini", b"[General]\r\n")
            .mods("+Wrong Page\r\n+No Page\r\n");
        let wrong = s.only("meta.modid-mismatch", "warning", "Wrong Page");
        assert!(!wrong.contains("MO2"), "{wrong}");
        s.only("meta.modid-missing", "info", "No Page");
    }

    #[test]
    fn a_missing_list_is_told_once() {
        let s = Instance::new();
        let profile = s.root().join("profiles").join("Default");
        fs::remove_file(profile.join("loadorder.txt")).expect("remove");
        let order = s.only("profile.list-missing", "warning", "loadorder.txt");
        assert!(order.contains("plugins.txt"), "{order}");
        // Without both, the check of the Load order says so.
        fs::remove_file(profile.join("plugins.txt")).expect("remove");
        s.only("loadorder.lists-missing", "info", "Default");
        assert_eq!(s.found("profile.list-missing"), []);
        // Without the list of the Mods none of them can be checked, and that is not passed over.
        fs::remove_file(profile.join("modlist.txt")).expect("remove");
        s.only("profile.list-missing", "warning", "modlist.txt");
    }

    #[test]
    fn a_read_only_fallout_ini_is_found() {
        let s = Instance::new();
        s.file("profiles/Default/fallout.ini", b"[General]\r\n");
        assert_eq!(s.found("profile.fallout-ini-read-only"), []);
        let ini = s
            .root()
            .join("profiles")
            .join("Default")
            .join("fallout.ini");
        let set = |on: bool| {
            let mut mode = fs::metadata(&ini).expect("metadata").permissions();
            mode.set_readonly(on);
            fs::set_permissions(&ini, mode).expect("permissions");
        };
        set(true);
        let found = s.only("profile.fallout-ini-read-only", "warning", "fallout.ini");
        // Windows does not remove a read-only file with the folder of the test.
        set(false);
        assert!(!found.contains("MO2"), "{found}");
    }
}
