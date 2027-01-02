// SPDX-License-Identifier: GPL-3.0-only

use super::*;

#[test]
fn the_programs_of_the_engines_are_found_under_the_data_folder() {
    let temp = TempDir::new("engine-programs");
    let data = temp.path();
    let at = nvengine_program(data);
    assert!(at.starts_with(data.join("engines")), "{}", at.display());
    assert_eq!(nv_rs_program(data), Ok(None));
    let store = store(data, Product::NvRs);
    let pointer = Pointer {
        active: Some("1.2.0".to_owned()),
        ..Pointer::default()
    };
    write_pointer(&store, &pointer).unwrap();
    assert_eq!(nv_rs_program(data), Ok(None), "the version is gone");
    fs::create_dir_all(store.join("1.2.0")).unwrap();
    fs::write(store.join("1.2.0").join(Product::NvRs.program()), b"x").unwrap();
    assert_eq!(
        nv_rs_program(data),
        Ok(Some(store.join("1.2.0").join(Product::NvRs.program())))
    );
    fs::write(store.join(POINTER_FILE), "{").unwrap();
    assert!(nv_rs_program(data).is_err());
}
use nvbase_fetch::{FetchDone, FetchError, FetchRequest, ScriptedFetcher, Step, TempFile};
use nvbase_jobs::{CancelToken, ProgressSink};
use nvdata_testkit::TempDir;
use std::cell::RefCell;
use std::collections::BTreeMap;

const SYSTEM: &str = "linux";
const PRODUCT: Product = Product::NvEngine;

/// The download address of `name` in the release tagged `tag` of `product`, as [`verify::address_of`] pins it.
fn url(product: Product, tag: &str, name: &str) -> String {
    verify::address_of(product.repo(), tag, name)
}

/// A release list of `JorisJonkers-dev/rauls-toolbox`: nvengine releases beside raul releases, which are skipped.
const LIST: &str = r#"[
  {"tag_name":"nvengine-v0.28.0","draft":false,"html_url":"https://example.invalid/r/0.28.0","assets":[
    {"name":"nvengine-0.28.0-linux-x86_64-dev.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.28.0/nvengine-0.28.0-linux-x86_64-dev.tar.gz"},
    {"name":"SHA256SUMS-linux","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.28.0/SHA256SUMS-linux"}]},
  {"tag_name":"raul-v0.29.0","draft":false,"html_url":"https://example.invalid/r/raul29","assets":[
    {"name":"raul-0.29.0-linux-x86_64.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/raul-v0.29.0/raul-0.29.0-linux-x86_64.tar.gz"},
    {"name":"SHA256SUMS-linux","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/raul-v0.29.0/SHA256SUMS-linux"}]},
  {"tag_name":"nvengine-v0.27.0","draft":false,"html_url":"https://example.invalid/r/0.27.0","assets":[
    {"name":"nvengine-0.27.0-linux-x86_64.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.27.0/nvengine-0.27.0-linux-x86_64.tar.gz"},
    {"name":"SHA256SUMS-linux","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.27.0/SHA256SUMS-linux"}]},
  {"tag_name":"nvengine-v0.26.0","draft":true,"html_url":"","assets":[]},
  {"tag_name":"nightly","draft":false,"html_url":"","assets":[]}
]"#;

/// The same list as nv-rs reads it: only its own `v<version>` tags count.
const LIST_NVRS: &str = r#"[
  {"tag_name":"v0.28.0","draft":false,"html_url":"https://example.invalid/r/0.28.0","assets":[
    {"name":"nv-rs-linux-x86_64-dev.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.28.0/nv-rs-linux-x86_64-dev.tar.gz"},
    {"name":"SHA256SUMS","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.28.0/SHA256SUMS"}]},
  {"tag_name":"v0.27.0","draft":false,"html_url":"https://example.invalid/r/0.27.0","assets":[
    {"name":"nv-rs-linux-x86_64.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.27.0/nv-rs-linux-x86_64.tar.gz"},
    {"name":"SHA256SUMS-linux","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.27.0/SHA256SUMS-linux"}]},
  {"tag_name":"nvengine-v0.29.0","draft":false,"html_url":"https://example.invalid/r/eng","assets":[
    {"name":"nvengine-0.29.0-linux-x86_64.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.29.0/nvengine-0.29.0-linux-x86_64.tar.gz"},
    {"name":"SHA256SUMS-linux","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.29.0/SHA256SUMS-linux"}]}
]"#;

fn describe_json(version: &str, caps: &str) -> String {
    format!(
        r#"{{"contract":"raul-engine","contract_majors":[1],"engine":{{"name":"nvengine","version":"{version}","kind":"release","channels":["stable","rolling"],"target":"x86_64-unknown-linux-gnu","release_notes":["Tells when the LOD is out of date"],"future":1}},"capabilities":{caps},"unknown":true}}"#
    )
}

fn good_describe(version: &str) -> Describe {
    serde_json::from_str(&describe_json(version, r#"["describe","check","play"]"#)).unwrap()
}

#[test]
fn candidates_are_newest_first_for_the_system_and_skip_drafts_non_versions_and_other_products() {
    let all = candidates(LIST, "linux", PRODUCT).unwrap();
    let versions: Vec<&str> = all.iter().map(|c| c.version.as_str()).collect();
    assert_eq!(
        versions,
        ["0.28.0", "0.27.0"],
        "the raul release is skipped"
    );
    assert_eq!(all[0].kind, Kind::Dev);
    assert_eq!(all[1].kind, Kind::Release);
    assert_eq!(
        all[1].sums_url,
        url(PRODUCT, "nvengine-v0.27.0", "SHA256SUMS-linux")
    );
    assert_eq!(candidates(LIST, "windows", PRODUCT).unwrap(), Vec::new());
}

#[test]
fn a_release_with_a_file_at_another_address_is_skipped() {
    let wrong = LIST.replace(
        "https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.27.0/nvengine-0.27.0-linux-x86_64.tar.gz",
        "https://evil.example/nvengine-0.27.0-linux-x86_64.tar.gz",
    );
    let all = candidates(&wrong, "linux", PRODUCT).unwrap();
    let versions: Vec<&str> = all.iter().map(|c| c.version.as_str()).collect();
    assert_eq!(
        versions,
        ["0.28.0"],
        "the release with the wrong address is skipped"
    );
}

#[test]
fn nv_rs_reads_only_its_own_tags() {
    let all = candidates(LIST_NVRS, "linux", Product::NvRs).unwrap();
    let versions: Vec<&str> = all.iter().map(|c| c.version.as_str()).collect();
    assert_eq!(
        versions,
        ["0.28.0", "0.27.0"],
        "the nvengine release is skipped"
    );
    assert_eq!(all[0].kind, Kind::Dev);
    assert_eq!(all[1].kind, Kind::Release);
}

#[test]
fn the_manifest_notes_are_read_and_a_manifest_without_them_has_none() {
    assert_eq!(
        manifest_notes(
            r#"{"version":"0.27.0","release_notes":["Tells when the LOD is out of date"]}"#
        )
        .unwrap(),
        ["Tells when the LOD is out of date"]
    );
    assert_eq!(manifest_notes("{}").unwrap(), Vec::<String>::new());
    assert!(
        manifest_notes("[")
            .unwrap_err()
            .contains("engine release manifest")
    );
    let with = r#"[{"tag_name":"v0.27.0","draft":false,"html_url":"","assets":[
        {"name":"nv-rs-linux-x86_64.tar.gz","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.27.0/nv-rs-linux-x86_64.tar.gz"},
        {"name":"SHA256SUMS","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.27.0/SHA256SUMS"},
        {"name":"release-manifest.json","browser_download_url":"https://github.com/JorisJonkers-dev/nv-rs/releases/download/v0.27.0/release-manifest.json"}]}]"#;
    assert_eq!(
        candidates(with, "linux", Product::NvRs).unwrap()[0]
            .manifest_url
            .as_deref(),
        Some(url(Product::NvRs, "v0.27.0", "release-manifest.json").as_str())
    );
    assert_eq!(
        candidates(LIST, "linux", PRODUCT).unwrap()[0].manifest_url,
        None
    );
}

#[test]
fn a_list_that_is_not_json_is_refused() {
    assert!(
        candidates("{", "linux", PRODUCT)
            .unwrap_err()
            .contains("engine release list")
    );
}

#[test]
fn stable_offers_only_a_tested_release_and_rolling_the_newest() {
    let all = candidates(LIST, "linux", PRODUCT).unwrap();
    assert_eq!(
        offered(&all, Channel::Stable, &["0.27.0"]).unwrap().version,
        "0.27.0"
    );
    assert!(offered(&all, Channel::Stable, &[]).is_none());
    assert!(
        offered(&all, Channel::Stable, &["0.28.0"]).is_none(),
        "a dev build is never on Stable"
    );
    assert_eq!(
        offered(&all, Channel::Rolling, &[]).unwrap().version,
        "0.28.0"
    );
}

#[test]
fn compatibility_needs_major_one_and_the_required_capabilities() {
    assert!(compatible(&good_describe("1.0.0")).is_ok());
    let mut no_major = good_describe("1.0.0");
    no_major.contract_majors = vec![2];
    assert!(compatible(&no_major).unwrap_err().contains("contract 1"));
    let mut other = good_describe("1.0.0");
    other.contract = "something".into();
    assert!(
        compatible(&other)
            .unwrap_err()
            .contains("not a raul engine")
    );
    let short: Describe = serde_json::from_str(&describe_json("1.0.0", r#"["describe"]"#)).unwrap();
    assert_eq!(
        compatible(&short).unwrap_err(),
        "this engine lacks check, play"
    );
}

#[test]
fn channel_names_parse_and_print() {
    assert_eq!(Channel::parse("latest"), Some(Channel::Rolling));
    assert_eq!(Channel::parse("stable"), Some(Channel::Stable));
    assert_eq!(Channel::parse("beta"), None);
    assert_eq!(Channel::Rolling.name(), "rolling");
}

#[test]
fn the_pointer_round_trips_and_a_missing_file_is_the_default() {
    let dir = TempDir::new("engine");
    assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
    let p = Pointer {
        channel: Channel::Rolling,
        active: Some("0.27.0".into()),
        previous: None,
    };
    write_pointer(dir.path(), &p).unwrap();
    assert_eq!(read_pointer(dir.path()).unwrap(), p);
    fs::write(dir.path().join(POINTER_FILE), "{").unwrap();
    assert!(
        read_pointer(dir.path())
            .unwrap_err()
            .contains("not readable")
    );
}

#[test]
fn installed_lists_version_folders_newest_first() {
    let dir = TempDir::new("engine");
    for v in ["0.9.0", "0.10.0", "junk"] {
        fs::create_dir_all(dir.path().join(v)).unwrap();
    }
    fs::write(dir.path().join("0.11.0"), "a file, not an engine").unwrap();
    assert_eq!(installed(dir.path()), ["0.10.0", "0.9.0"]);
    assert_eq!(installed(&dir.path().join("missing")), Vec::<String>::new());
}

#[test]
fn remove_keeps_the_engine_in_use_and_the_one_go_back_returns_to() {
    let dir = TempDir::new("engine");
    for v in ["0.27.0", "0.28.0", "0.26.0"] {
        fs::create_dir_all(dir.path().join(v)).unwrap();
    }
    write_pointer(
        dir.path(),
        &Pointer {
            channel: Channel::Stable,
            active: Some("0.28.0".into()),
            previous: Some("0.27.0".into()),
        },
    )
    .unwrap();
    assert!(remove(dir.path(), "0.28.0").unwrap_err().contains("kept"));
    assert!(remove(dir.path(), "0.27.0").unwrap_err().contains("kept"));
    assert!(
        remove(dir.path(), "0.1.0")
            .unwrap_err()
            .contains("not installed")
    );
    // What an earlier remove could not delete goes with the next one.
    let left = dir.path().join(".removed-0.25.0");
    fs::create_dir_all(left.join("data")).unwrap();
    let after = remove(dir.path(), "0.26.0").unwrap();
    assert_eq!(after.installed, ["0.28.0", "0.27.0"]);
    assert!(!dir.path().join("0.26.0").exists() && !left.exists());
}

#[test]
fn set_channel_and_rollback_swap_the_pointers() {
    let dir = TempDir::new("engine");
    let s = set_channel(dir.path(), Channel::Rolling).unwrap();
    assert_eq!(s.channel, Channel::Rolling);
    assert_eq!(
        rollback(dir.path()).unwrap_err(),
        "there is no earlier engine to roll back to"
    );
    write_pointer(
        dir.path(),
        &Pointer {
            channel: Channel::Rolling,
            active: Some("0.28.0".into()),
            previous: Some("0.27.0".into()),
        },
    )
    .unwrap();
    let why = rollback(dir.path()).unwrap_err();
    assert!(why.ends_with("is not installed any more"), "{why}");
    fs::create_dir_all(dir.path().join("0.27.0")).unwrap();
    let back = rollback(dir.path()).unwrap();
    assert_eq!(
        (back.active.as_deref(), back.previous.as_deref()),
        (Some("0.27.0"), Some("0.28.0"))
    );
    assert_eq!(status(dir.path()).unwrap().channel, Channel::Rolling);
}

struct FakeNet {
    files: BTreeMap<String, Vec<u8>>,
    asked: RefCell<Vec<String>>,
}

impl Fetcher for FakeNet {
    fn fetch(
        &self,
        request: &FetchRequest,
        into: &mut TempFile,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<FetchDone, FetchError> {
        let url = request.url.as_str();
        self.asked.borrow_mut().push(url.to_owned());
        let file = self.files.get(url).cloned();
        let file = file.ok_or(FetchError::Refused(404))?;
        ScriptedFetcher::new([Step::file(file)]).fetch(request, into, progress, cancel)
    }
}

struct FakeProbe(Result<Describe, String>, Result<(), String>);

impl Probe for FakeProbe {
    fn describe(&self, _: &Path) -> Result<Describe, String> {
        self.0.clone()
    }
    fn check(&self, _: &Path, _: &Path) -> Result<(), String> {
        self.1.clone()
    }
}

/// A tar.gz as the release of `product` holds it. The one of nvengine has one folder, made by the packaging scripts,
/// with the program, its texts and the list of its files; the one of nv-rs has the program at its top.
fn archive(program_body: &[u8], product: Product) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let mut add = |name: &str, body: &[u8], mode: u32| {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(mode);
        header.set_cksum();
        builder.append_data(&mut header, name, body).unwrap();
    };
    match product {
        Product::NvRs => add(product.program(), program_body, 0o755),
        Product::NvEngine => {
            use std::fmt::Write as _;
            let top = "nvengine-0.27.0-linux-x86_64";
            let mut list = String::new();
            for (name, body) in [
                ("LICENSE.txt", &b"licence"[..]),
                ("OWNERSHIP.md", b"ownership"),
                ("README.txt", b"read me"),
                ("THIRD-PARTY.txt", b"others"),
                ("install.sh", b"#!/bin/sh\n"),
                ("nvengine", program_body),
            ] {
                add(&format!("{top}/{name}"), body, 0o755);
                let _ = writeln!(list, "{}  {name}", sha(body));
            }
            add(
                &format!("{top}/INSTALLED-FILES.sha256"),
                list.as_bytes(),
                0o644,
            );
        }
    }
    let tar_bytes = builder.into_inner().unwrap();
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut enc, &tar_bytes).unwrap();
    enc.finish().unwrap()
}

fn sha(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

fn net_with(archive_bytes: Vec<u8>, sums_text: String) -> FakeNet {
    let files = BTreeMap::from([
        (PRODUCT.releases_url(), LIST.into()),
        (
            url(
                PRODUCT,
                "nvengine-v0.27.0",
                "nvengine-0.27.0-linux-x86_64.tar.gz",
            ),
            archive_bytes,
        ),
        (
            url(PRODUCT, "nvengine-v0.27.0", "SHA256SUMS-linux"),
            sums_text.into_bytes(),
        ),
    ]);
    FakeNet {
        files,
        asked: RefCell::new(Vec::new()),
    }
}

fn run_update(
    root: &Path,
    net: &FakeNet,
    probe: &FakeProbe,
    tested: &[&str],
    to: Option<&str>,
) -> Result<Installed, String> {
    let mut seen = Vec::new();
    let r = update(
        root,
        net,
        probe,
        SYSTEM,
        tested,
        Some(root),
        to,
        &mut |p| {
            seen.push(p.phase);
        },
        PRODUCT,
    );
    assert!(seen.contains(&"download"));
    r
}

#[test]
fn update_installs_a_tested_release_checks_it_and_switches_to_it() {
    let dir = TempDir::new("engine");
    let bytes = archive(b"#!/bin/sh\n", PRODUCT);
    let sums = format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", sha(&bytes));
    let net = net_with(bytes, sums);
    let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
    // No pointer file: Stable, and the tested 0.27.0 release is the one offered.
    let got = run_update(dir.path(), &net, &probe, &["0.27.0"], None).unwrap();
    assert_eq!(got.active, "0.27.0");
    assert_eq!(got.previous, None);
    assert!(!got.reused);
    assert_eq!(
        read_pointer(dir.path()).unwrap().active.as_deref(),
        Some("0.27.0")
    );
    assert!(dir.path().join("0.27.0").join(PRODUCT.program()).is_file());
    assert!(
        !dir.path().join(".staging-0.27.0").exists(),
        "the staging folder is removed"
    );
    // Asking again finds it already active.
    assert!(
        run_update(dir.path(), &net, &probe, &["0.27.0"], None)
            .unwrap()
            .reused
    );
}

#[test]
fn update_refuses_a_checksum_that_does_not_match_and_leaves_the_store_alone() {
    let dir = TempDir::new("engine");
    let bytes = archive(b"program", PRODUCT);
    let net = net_with(
        bytes,
        format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", "0".repeat(64)),
    );
    let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
    let err = run_update(dir.path(), &net, &probe, &["0.27.0"], None).unwrap_err();
    assert!(err.contains("does not match its checksum"), "{err}");
    assert_eq!(installed(dir.path()), Vec::<String>::new());
    assert!(!dir.path().join(".staging-0.27.0").exists());
    assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
}

#[test]
fn a_name_of_the_release_page_leads_no_file_out_of_the_folder() {
    let dir = TempDir::new("engine");
    let root = dir.path().join("store");
    let bytes = archive(b"program", PRODUCT);
    let mut net = net_with(
        bytes.clone(),
        format!("{}  ../../linux.tar.gz\n", sha(&bytes)),
    );
    let list = LIST.replace("nvengine-0.27.0-linux-x86_64.tar.gz", "../../linux.tar.gz");
    net.files.insert(PRODUCT.releases_url(), list.into());
    // The pinned address of the renamed asset answers too.
    net.files.insert(
        url(PRODUCT, "nvengine-v0.27.0", "../../linux.tar.gz"),
        bytes.clone(),
    );
    let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
    run_update(&root, &net, &probe, &["0.27.0"], None).unwrap();
    let names = |folder: &Path| {
        let entries = fs::read_dir(folder).unwrap();
        let mut names: Vec<_> = entries.map(|e| e.unwrap().file_name()).collect();
        names.sort();
        names
    };
    assert_eq!(names(dir.path()), ["store"]);
    assert_eq!(names(&root), ["0.27.0", POINTER_FILE]);
}

#[test]
fn a_channel_that_is_set_while_an_update_runs_is_kept() {
    struct Sets<'a>(&'a Path, FakeProbe);
    impl Probe for Sets<'_> {
        fn describe(&self, binary: &Path) -> Result<Describe, String> {
            self.1.describe(binary)
        }
        fn check(&self, binary: &Path, instance: &Path) -> Result<(), String> {
            set_channel(self.0, Channel::Rolling)?;
            self.1.check(binary, instance)
        }
    }
    let dir = TempDir::new("engine");
    let root = dir.path();
    let bytes = archive(b"program", PRODUCT);
    let sums = format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", sha(&bytes));
    let net = net_with(bytes, sums);
    let probe = Sets(root, FakeProbe(Ok(good_describe("0.27.0")), Ok(())));
    let tested = &["0.27.0"];
    update(
        root,
        &net,
        &probe,
        SYSTEM,
        tested,
        Some(root),
        None,
        &mut |_| {},
        PRODUCT,
    )
    .unwrap();
    assert_eq!(status(root).unwrap().channel, Channel::Rolling);
}

#[test]
fn what_is_wanted_has_its_notes_and_an_error_has_its_kind() {
    let dir = TempDir::new("engine");
    let mut net = net_with(b"program".to_vec(), format!("{}  other\n", "0".repeat(64)));
    let manifest_url = url(PRODUCT, "nvengine-v0.27.0", "release-manifest.json");
    let manifest = format!(
        r#""assets":[{{"name":"release-manifest.json","browser_download_url":"{manifest_url}"}},"#
    );
    let list = LIST.replace(r#"0.27.0","assets":["#, &format!("0.27.0\",{manifest}"));
    net.files.insert(PRODUCT.releases_url(), list.into());
    let ask =
        |net: &FakeNet, tested: &[&str]| wanted(dir.path(), net, SYSTEM, tested, None, PRODUCT);
    let chosen = ask(&net, &["0.27.0"]).unwrap();
    assert_eq!(chosen.version, "0.27.0");
    assert_eq!(notes(&net, &chosen), Vec::<String>::new(), "no manifest");
    let new = r#"{"release_notes":["Made up"]}"#;
    net.files.insert(manifest_url, new.into());
    assert_eq!(notes(&net, &chosen), ["Made up"]);
    assert!(matches!(ask(&net, &[]), Err(UpdateError::NotOffered(_))));
    let root = dir.path();
    let probe = FakeProbe(Err("unused".into()), Ok(()));
    let get = |net: &FakeNet| {
        let tested = &["0.27.0"];
        install(
            root,
            net,
            &probe,
            SYSTEM,
            tested,
            Some(root),
            None,
            &mut |_| {},
            PRODUCT,
        )
    };
    let bad = get(&net).unwrap_err();
    assert!(matches!(bad, UpdateError::Bad(_)), "{bad:?}");
    net.files.remove(&PRODUCT.releases_url());
    assert!(matches!(get(&net), Err(UpdateError::Failed(_))));
}

#[test]
fn update_refuses_an_engine_that_fails_the_describe_check() {
    let dir = TempDir::new("engine");
    let bytes = archive(b"program", PRODUCT);
    let sums = format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", sha(&bytes));
    let net = net_with(bytes, sums);
    let probe = FakeProbe(Ok(good_describe("0.99.0")), Ok(()));
    let err = run_update(dir.path(), &net, &probe, &["0.27.0"], None).unwrap_err();
    assert!(err.contains("says 0.99.0"), "{err}");
    assert_eq!(installed(dir.path()), Vec::<String>::new());
}

#[test]
fn update_refuses_an_untested_release_on_stable_when_named_and_an_unknown_one() {
    let dir = TempDir::new("engine");
    let net = net_with(Vec::new(), String::new());
    let probe = FakeProbe(Err("unused".into()), Ok(()));
    assert!(
        run_update(dir.path(), &net, &probe, &[], Some("0.27.0"))
            .unwrap_err()
            .contains("not tested")
    );
    assert!(
        run_update(dir.path(), &net, &probe, &["0.27.0"], Some("0.1.0"))
            .unwrap_err()
            .contains("not published")
    );
    assert!(
        run_update(dir.path(), &net, &probe, &[], None)
            .unwrap_err()
            .contains("no engine is offered")
    );
}

#[test]
fn an_empty_stable_channel_says_that_no_build_has_been_tested_and_that_rolling_exists() {
    assert_eq!(
        none_offered(Channel::Stable),
        "no engine is offered on the stable channel: no engine build has been tested and listed yet. The rolling channel offers the newest build"
    );
    assert_eq!(
        none_offered(Channel::Rolling),
        "no engine is offered on the rolling channel"
    );
}

#[test]
fn update_reports_a_probe_that_cannot_answer_and_a_release_list_it_cannot_read() {
    let dir = TempDir::new("engine");
    let bytes = archive(b"program", PRODUCT);
    let sums = format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", sha(&bytes));
    let net = net_with(bytes, sums);
    let probe = FakeProbe(
        Err("the engine did not describe itself: eof".into()),
        Ok(()),
    );
    assert!(
        run_update(dir.path(), &net, &probe, &["0.27.0"], None)
            .unwrap_err()
            .contains("did not describe")
    );
    let broken = FakeNet {
        files: BTreeMap::new(),
        asked: RefCell::new(Vec::new()),
    };
    assert!(
        run_update(dir.path(), &broken, &probe, &["0.27.0"], None)
            .unwrap_err()
            .contains("HTTP 404")
    );
}

#[test]
fn find_program_looks_only_at_the_top_of_the_archive() {
    let dir = TempDir::new("engine");
    assert!(find_program(dir.path(), PRODUCT).is_none());
    fs::create_dir_all(dir.path().join("inner")).unwrap();
    fs::write(dir.path().join("inner").join(PRODUCT.program()), "x").unwrap();
    assert!(
        find_program(dir.path(), PRODUCT).is_none(),
        "a program one folder down is not the engine"
    );
    fs::write(dir.path().join(PRODUCT.program()), "x").unwrap();
    assert_eq!(
        find_program(dir.path(), PRODUCT),
        Some(dir.path().join(PRODUCT.program()))
    );
}

const LIST_WINDOWS: &str = r#"[
  {"tag_name":"nvengine-v0.28.0","draft":false,"html_url":"https://example.invalid/r/w28","assets":[
    {"name":"nvengine-0.28.0-windows-x86_64-preview.zip","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.28.0/nvengine-0.28.0-windows-x86_64-preview.zip"},
    {"name":"nvengine-0.28.0-windows-x86_64.exe","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.28.0/nvengine-0.28.0-windows-x86_64.exe"},
    {"name":"SHA256SUMS-windows","browser_download_url":"https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.28.0/SHA256SUMS-windows"}]}
]"#;

/// A zip that holds `entries` (name and body) as they are, so a test can give it a path that leaves the folder.
fn zip_archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write as _;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, body) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(body).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn windows_net(archive_bytes: Vec<u8>, sums_text: String) -> FakeNet {
    FakeNet {
        files: BTreeMap::from([
            (PRODUCT.releases_url(), LIST_WINDOWS.into()),
            (
                url(
                    PRODUCT,
                    "nvengine-v0.28.0",
                    "nvengine-0.28.0-windows-x86_64-preview.zip",
                ),
                archive_bytes,
            ),
            (
                url(PRODUCT, "nvengine-v0.28.0", "SHA256SUMS-windows"),
                sums_text.into_bytes(),
            ),
        ]),
        asked: RefCell::new(Vec::new()),
    }
}

#[test]
fn a_windows_system_is_offered_its_zip_archive_with_its_kind() {
    let all = candidates(LIST_WINDOWS, "windows", PRODUCT).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(
        all[0].archive_name,
        "nvengine-0.28.0-windows-x86_64-preview.zip"
    );
    assert_eq!(all[0].kind, Kind::Preview);
    assert_eq!(
        all[0].sums_url,
        url(PRODUCT, "nvengine-v0.28.0", "SHA256SUMS-windows")
    );
    assert_eq!(
        offered(&all, Channel::Stable, &["0.28.0"]),
        None,
        "a preview is Rolling only"
    );
}

#[test]
fn update_unpacks_a_windows_zip_and_the_program_runs_from_it() {
    let dir = TempDir::new("engine");
    let bytes = zip_archive(&[("nvengine-0.28.0-windows-x86_64/nvengine.exe", b"exe body")]);
    let sums = format!(
        "{}  nvengine-0.28.0-windows-x86_64-preview.zip\n",
        sha(&bytes)
    );
    let net = windows_net(bytes, sums);
    let probe = FakeProbe(Ok(good_describe("0.28.0")), Ok(()));
    let got = update(
        dir.path(),
        &net,
        &probe,
        "windows",
        &["0.28.0"],
        Some(dir.path()),
        Some("0.28.0"),
        &mut |_| {},
        PRODUCT,
    )
    .unwrap();
    assert_eq!(got.active, "0.28.0");
    assert!(dir.path().join("0.28.0").join("nvengine.exe").is_file());
    assert!(!dir.path().join(".staging-0.28.0").exists());
}

#[test]
fn a_zip_with_a_path_that_leaves_the_folder_is_refused_and_nothing_is_kept() {
    let dir = TempDir::new("engine");
    let bytes = zip_archive(&[("../escape.exe", b"x")]);
    let sums = format!(
        "{}  nvengine-0.28.0-windows-x86_64-preview.zip\n",
        sha(&bytes)
    );
    let net = windows_net(bytes, sums);
    let probe = FakeProbe(Ok(good_describe("0.28.0")), Ok(()));
    let err = update(
        dir.path(),
        &net,
        &probe,
        "windows",
        &["0.28.0"],
        Some(dir.path()),
        Some("0.28.0"),
        &mut |_| {},
        PRODUCT,
    )
    .unwrap_err();
    assert!(err.contains("not allowed"), "{err}");
    assert_eq!(installed(dir.path()), Vec::<String>::new());
    assert!(!dir.path().join("escape.exe").exists());
    assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
}

#[test]
fn a_failed_engine_check_keeps_the_previous_engine_and_says_why() {
    let dir = TempDir::new("engine");
    let previous = Pointer {
        channel: Channel::Rolling,
        active: Some("0.26.0".into()),
        previous: None,
    };
    write_pointer(dir.path(), &previous).unwrap();
    let bytes = archive(b"program", PRODUCT);
    let sums = format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", sha(&bytes));
    let net = net_with(bytes, sums);
    let probe = FakeProbe(
        Ok(good_describe("0.27.0")),
        Err("the engine check failed: the Instance has no game data".into()),
    );
    let err = run_update(dir.path(), &net, &probe, &["0.27.0"], Some("0.27.0")).unwrap_err();
    assert!(err.contains("has no game data"), "{err}");
    assert_eq!(read_pointer(dir.path()).unwrap(), previous);
    assert_eq!(installed(dir.path()), Vec::<String>::new());
}

#[test]
fn an_engine_already_installed_is_checked_before_it_becomes_the_active_one() {
    let dir = TempDir::new("engine");
    fs::create_dir_all(dir.path().join("0.27.0")).unwrap();
    fs::write(dir.path().join("0.27.0").join(PRODUCT.program()), "x").unwrap();
    let net = net_with(Vec::new(), String::new());
    let probe = FakeProbe(
        Ok(good_describe("0.27.0")),
        Err("the engine check failed: lod stale".into()),
    );
    let err = run_update(dir.path(), &net, &probe, &["0.27.0"], Some("0.27.0")).unwrap_err();
    assert!(err.contains("lod stale"), "{err}");
    assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
    let ok = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
    let got = run_update(dir.path(), &net, &ok, &["0.27.0"], Some("0.27.0")).unwrap();
    assert!(got.reused);
    assert_eq!(got.active, "0.27.0");
}

#[test]
fn an_update_needs_an_instance_to_check_against_and_downloads_nothing_without_one() {
    let dir = TempDir::new("engine");
    let net = net_with(Vec::new(), String::new());
    let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
    let err = update(
        dir.path(),
        &net,
        &probe,
        SYSTEM,
        &["0.27.0"],
        None,
        None,
        &mut |_| {},
        PRODUCT,
    )
    .unwrap_err();
    assert!(err.contains("`raul instance init`"), "{err}");
    assert!(net.asked.borrow().is_empty(), "nothing is fetched");
}

#[test]
fn the_status_names_the_engine_built_in_with_its_real_version() {
    let dir = TempDir::new("engine");
    let built_in = status(dir.path()).unwrap().built_in;
    assert_eq!(built_in, BUILT_IN_VERSION);
    assert!(
        Version::parse(&built_in).is_ok(),
        "{built_in} is a version, not a label"
    );
}

#[test]
fn find_program_takes_the_windows_program_name_too() {
    let dir = TempDir::new("engine");
    fs::write(dir.path().join("nvengine.exe"), "x").unwrap();
    assert_eq!(
        find_program(dir.path(), PRODUCT),
        Some(dir.path().join("nvengine.exe"))
    );
}

#[cfg(unix)]
fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let folder = dir.join(name);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(PRODUCT.program());
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(unix)]
#[test]
fn the_program_check_passes_an_engine_that_says_ok_and_names_the_reason_of_one_that_does_not() {
    let dir = TempDir::new("engine");
    let good = script(dir.path(), "good", "echo '{\"ok\":true}'");
    assert!(Program.check(&good, dir.path()).is_ok());
    let bad = script(
        dir.path(),
        "bad",
        "echo '{\"ok\":false,\"error\":\"lod is stale\"}'",
    );
    assert_eq!(
        Program.check(&bad, dir.path()).unwrap_err(),
        "the engine check failed: lod is stale"
    );
    let silent = script(dir.path(), "silent", "echo 'not json'");
    assert!(
        Program
            .check(&silent, dir.path())
            .unwrap_err()
            .contains("did not answer")
    );
    let exits = script(dir.path(), "exits", "exit 3");
    assert!(
        Program
            .check(&exits, dir.path())
            .unwrap_err()
            .contains("did not run")
    );
}

#[cfg(unix)]
#[test]
fn the_program_describes_itself_through_the_same_call_shape() {
    let dir = TempDir::new("engine");
    let json = describe_json("0.27.0", r#"["describe","check","play"]"#);
    let path = script(dir.path(), "describe", &format!("echo '{json}'"));
    let described = Program.describe(&path).unwrap();
    assert_eq!(described.engine.version, "0.27.0");
    assert!(compatible(&described).is_ok());
}

/// A full page of the shared release list that holds releases of Raul only.
fn page_of_raul() -> String {
    let releases: Vec<serde_json::Value> = (0..crate::selfupdate::fetch::PER_PAGE)
        .map(|i| serde_json::json!({"tag_name": format!("raul-v1.{i}.0")}))
        .collect();
    serde_json::to_string(&releases).unwrap()
}

#[test]
fn a_release_of_the_engine_is_looked_for_page_by_page_and_no_further() {
    let second = format!("{}&page=2", PRODUCT.releases_url());
    let net = FakeNet {
        files: BTreeMap::from([
            (PRODUCT.releases_url(), page_of_raul().into_bytes()),
            (second.clone(), LIST.into()),
        ]),
        asked: RefCell::new(Vec::new()),
    };
    let found = newest(&net, SYSTEM, None, PRODUCT).unwrap();
    assert_eq!(found.version, "0.27.0", "the dev build is not for players");
    assert_eq!(*net.asked.borrow(), [PRODUCT.releases_url(), second]);
}

#[test]
fn a_release_whose_files_lie_elsewhere_is_said_to_be_found_and_not_used() {
    // The release of 0.27.0 has its files at another address than the release's own, so it is skipped; the
    // dev build of 0.28.0 is not for players.
    let wrong = LIST.replace(
        "https://github.com/JorisJonkers-dev/rauls-toolbox/releases/download/nvengine-v0.27.0/",
        "https://evil.example/",
    );
    let net = |list: &str| FakeNet {
        files: BTreeMap::from([(PRODUCT.releases_url(), list.as_bytes().to_vec())]),
        asked: RefCell::new(Vec::new()),
    };
    let said = newest(&net(&wrong), SYSTEM, None, PRODUCT)
        .unwrap_err()
        .to_string();
    assert!(
        said.contains(
            "a release of the engine was found whose files do not lie where they belong, and it is not used"
        ),
        "{said}"
    );
    assert!(
        !said.contains("no release of the engine is published"),
        "{said}"
    );
    let said = newest(&net(&wrong), SYSTEM, Some("0.27.0"), PRODUCT)
        .unwrap_err()
        .to_string();
    assert!(said.contains("engine 0.27.0 is not offered"), "{said}");
    assert!(said.contains("do not lie where they belong"), "{said}");
    // When no release was skipped, the old words stay.
    assert_eq!(
        newest(&net("[]"), SYSTEM, None, PRODUCT).unwrap_err(),
        UpdateError::NotOffered("no release of the engine is published for this system".to_owned())
    );
    assert_eq!(
        newest(&net("[]"), SYSTEM, Some("0.27.0"), PRODUCT).unwrap_err(),
        UpdateError::NotOffered("engine 0.27.0 is not published for this system".to_owned())
    );
}

#[test]
fn a_release_is_installed_without_a_channel_when_the_program_says_its_version() {
    let dir = TempDir::new("engine-release");
    let bytes = archive(b"#!/bin/sh\n", PRODUCT);
    let sums = format!("{}  nvengine-0.27.0-linux-x86_64.tar.gz\n", sha(&bytes));
    let net = net_with(bytes, sums);
    let install = |says: &str| {
        install_release(
            dir.path(),
            &net,
            SYSTEM,
            None,
            &|_| Ok(says.to_owned()),
            &mut |_| {},
            PRODUCT,
        )
    };
    let wrong = install("0.1.0").unwrap_err();
    assert!(matches!(wrong, UpdateError::Bad(_)), "{wrong}");
    assert_eq!(installed(dir.path()), Vec::<String>::new());
    assert_eq!(read_pointer(dir.path()).unwrap().active, None);
    let got = install("0.27.0").unwrap();
    assert_eq!((got.active.as_str(), got.reused), ("0.27.0", false));
    assert!(dir.path().join("0.27.0").join(PRODUCT.program()).is_file());
    assert!(install("0.27.0").unwrap().reused);
}
