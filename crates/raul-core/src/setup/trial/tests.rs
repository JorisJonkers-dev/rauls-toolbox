// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::TempDir;
use nvdata_testkit::plugin_builder::PluginBuilder;
use nvmod_testkit::{BaseBuilder, ZipBuilder, snapshot};

use super::super::Ttw;
use super::*;

/// A made-up installer that takes one file when the plugin `One.esp` is active, and must have an answer when it is not.
const LOOKS_FOR_ONE: &str = r#"<config><moduleName>Looks</moduleName>
  <requiredInstallFiles><file source="a.txt" destination="a.txt"/></requiredInstallFiles>
  <installSteps order="Explicit">
    <installStep name="Look">
      <visible><fileDependency file="One.esp" state="Missing"/></visible>
      <optionalFileGroups order="Explicit">
        <group name="Style" type="SelectExactlyOne"><plugins order="Explicit">
          <plugin name="Red"><files><file source="a.txt" destination="red.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
          <plugin name="Blue"><files><file source="a.txt" destination="blue.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        </plugins></group>
      </optionalFileGroups></installStep>
  </installSteps></config>"#;

fn request(dir: &TempDir) -> Request {
    let base = dir.path().join("game");
    BaseBuilder::steam().write(&base);
    Request {
        base,
        instance: dir.path().join("fnv"),
        masterlist: PathBuf::new(),
        profile: None,
        import_mo2: None,
        copy: false,
        engine: true,
        ttw: None,
        mods: Vec::new(),
        answers: None,
        sort: false,
        catalog: None,
        done: Vec::new(),
    }
}

fn zip(dir: &TempDir, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let path = dir.path().join(name);
    files
        .iter()
        .fold(ZipBuilder::new(), |zip, (file, bytes)| {
            zip.file(file, bytes)
        })
        .write(&path);
    path
}

fn tried(request: &Request, done: &[String], before: &Before) -> Result<Vec<Tried>, Stopped> {
    let ran = run(request, done, before, &mut NoProgress, &CancelToken::new());
    ran.map(|outcome| outcome.done().unwrap())
}

#[test]
fn a_trial_reads_each_archive_and_writes_nothing_where_the_setup_goes() {
    let dir = TempDir::new("trial-reads");
    let mut request = request(&dir);
    request.mods = vec![
        zip(&dir, "One.zip", &[("One.esp", b"made up"), ("a.txt", b"a")]),
        zip(&dir, "Two.zip", &[("Two.esp", b"made up")]),
    ];
    let before = snapshot(dir.path());
    let found = tried(&request, &[], &Before::default()).unwrap();
    assert_eq!(snapshot(dir.path()), before);
    assert_eq!(found[0].report.r#mod, "One");
    assert_eq!(found[0].report.plugins, ["One.esp"]);
    assert_eq!(found[0].bytes, Some(size_of(&request.mods[0])));
    // A step that ended is not tried again.
    let done = [Step::Mod(request.mods[0].clone()).id()];
    let left = tried(&request, &done, &Before::default()).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].archive, request.mods[1]);
}

fn size_of(path: &Path) -> u64 {
    fs::metadata(path).unwrap().len()
}

#[test]
fn an_installer_sees_the_plugins_that_come_before_it() {
    let dir = TempDir::new("trial-plugins");
    let looks = zip(
        &dir,
        "Looks.zip",
        &[
            ("fomod/ModuleConfig.xml", LOOKS_FOR_ONE.as_bytes()),
            ("a.txt", b"a"),
        ],
    );
    let one = zip(&dir, "One.zip", &[("One.esp", b"made up")]);
    let mut request = request(&dir);
    request.mods = vec![looks.clone()];
    let Err(Stopped::Asks(archive, questions)) = tried(&request, &[], &Before::default()) else {
        panic!("it asks nothing");
    };
    assert_eq!((archive, questions.len()), (looks.clone(), 1));
    // Of an archive before it in this setup, and of what is there already.
    request.mods = vec![one, looks.clone()];
    assert_eq!(tried(&request, &[], &Before::default()).unwrap().len(), 2);
    request.mods = vec![looks];
    let there = Before {
        plugins: Some([b"One.esp\r\n".to_vec(), b"One.esp\r\n".to_vec()]),
        ..Before::default()
    };
    assert_eq!(tried(&request, &[], &there).unwrap().len(), 1);
}

#[test]
fn a_mod_of_the_other_game_stops_a_setup_unless_tale_of_two_wastelands_comes_with_it() {
    let dir = TempDir::new("trial-other-game");
    let mut request = request(&dir);
    let lamps = PluginBuilder::new().requires("Fallout3.esm").build();
    request.mods = vec![zip(&dir, "Lamps.zip", &[("Lamps.esp", &lamps)])];
    let Err(Stopped::Refused(_, why)) = tried(&request, &[], &Before::default()) else {
        panic!("a mod of Fallout 3 is taken");
    };
    assert!(why.summary.contains("Fallout 3"), "{}", why.summary);
    request.ttw = Some(Ttw {
        fallout3: dir.path().join("fallout3"),
        newvegas: None,
        package: None,
        resume: false,
        timeout: None,
    });
    assert_eq!(tried(&request, &[], &Before::default()).unwrap().len(), 1);
    // It has no FOSE, so a Mod for that alone is refused here and not half way through the setup.
    request.mods.push(zip(
        &dir,
        "Library.zip",
        &[("fose/plugins/a.dll", b"made up")],
    ));
    let Err(Stopped::Refused(Some(archive), _)) = tried(&request, &[], &Before::default()) else {
        panic!("a mod for FOSE is taken");
    };
    assert_eq!(archive, request.mods[1]);
}

#[test]
fn what_no_step_can_do_is_said_with_the_archive_it_is_about() {
    let dir = TempDir::new("trial-refused");
    let mut request = request(&dir);
    let bad = dir.path().join("Bad.zip");
    fs::write(&bad, b"this is no archive").unwrap();
    request.mods = vec![bad.clone()];
    let Err(Stopped::Refused(Some(archive), _)) = tried(&request, &[], &Before::default()) else {
        panic!("a bad archive is taken");
    };
    assert_eq!(archive, bad);

    let one = zip(&dir, "One.zip", &[("One.esp", b"made up")]);
    request.mods = vec![one.clone()];
    let there = Before {
        mods: vec!["ONE".to_owned()],
        ..Before::default()
    };
    let ran = tried(&request, &[], &there).unwrap_err();
    assert!(matches!(&ran, Stopped::Twice(archive, name) if *archive == one && name == "One"));

    let named = Before {
        profile: Some("no/name".to_owned()),
        ..Before::default()
    };
    let ran = tried(&request, &[], &named).unwrap_err();
    assert!(matches!(ran, Stopped::Refused(None, _)), "{ran:?}");
    request.catalog = Some(bad);
    let ran = tried(&request, &[], &Before::default()).unwrap_err();
    assert!(matches!(ran, Stopped::Refused(None, _)), "{ran:?}");
}
