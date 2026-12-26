// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_testkit::{Plugin, Plugins};

use super::*;

const HOURS: &str = "iHoursToRespawnCell";
const LOAD: &str = "fAVDCarryWeightsBase";
const LUCK: &str = "fAVDCritLuckMult";

/// The mark of a deleted record.
const DELETED: u32 = 0x20;

/// The record of a setting with these bytes.
fn record(local: u32, name: &str, value: &[u8]) -> RecordSpec {
    RecordSpec::new(b"GMST", local)
        .sub(b"EDID", &[name.as_bytes(), &[0]].concat())
        .sub(b"DATA", value)
}

fn float(local: u32, name: &str, number: f32) -> RecordSpec {
    record(local, name, &number.to_le_bytes())
}

fn int(local: u32, name: &str, number: i32) -> RecordSpec {
    record(local, name, &number.to_le_bytes())
}

fn deleted(mut record: RecordSpec) -> RecordSpec {
    record.flags |= DELETED;
    record
}

/// What these plugins say over this table, and what is wrong with them.
fn read(table: &[(&'static str, f32)], plugins: &[Plugin<'_>]) -> (Settings, Vec<String>) {
    let plugins = Plugins::new(plugins);
    let mut settings = Settings::of_table(table);
    let mut problems = Vec::new();
    let open = |plugin: &_| plugins.open(plugin);
    settings.read(plugins.order(), plugins.records(), open, &mut problems);
    (settings, problems.iter().map(ToString::to_string).collect())
}

/// The hours and the load that plugins say which have nothing wrong.
fn says(plugins: &[Plugin<'_>]) -> (Option<i32>, Option<f32>) {
    let (settings, problems) = read(&[], plugins);
    assert_eq!(problems, [""; 0]);
    (settings.int(HOURS), settings.float(LOAD))
}

#[test]
fn the_name_says_the_type_and_its_capitals_do_not_count() {
    let records = [
        int(0x10, "IHOURSTORESPAWNCELL", 9),
        float(0x11, "favdcarryweightsbase", 160.5),
        float(0x12, LUCK, -0.0),
        // No rule follows from these, so nobody hears of them, whatever they hold.
        int(0x13, "iMadeUp", 4),
        record(0x14, "sMadeUp", b"made up\0"),
        record(0x15, "fMadeUp", &[1]),
        RecordSpec::new(b"GMST", 0x16),
    ];
    let (settings, problems) = read(&[], &[("Base.esm", &[], &records)]);
    assert_eq!(problems, [""; 0]);
    assert_eq!(settings.0.len(), 3);
    assert_eq!(
        (settings.int(HOURS), settings.float(LOAD)),
        (Some(9), Some(160.5))
    );
    assert_eq!(settings.float(LUCK).unwrap().to_bits(), 0);
    // Nobody gets a number of the other type.
    assert_eq!((settings.float(HOURS), settings.int(LOAD)), (None, None));
}

#[test]
fn the_last_plugin_counts_whichever_record_it_has() {
    let base = [float(0x10, LOAD, 150.0), int(0x11, HOURS, 5)];
    let base = ("Base.esm", &[][..], &base[..]);
    // The same record again, and another one with the same name.
    let again = [float(0x10, LOAD, 160.0)];
    let again = ("Again.esp", &["Base.esm"][..], &again[..]);
    let own = [float(0x0100_0005, LOAD, 170.0)];
    let own = ("Own.esp", &["Base.esm"][..], &own[..]);
    for (plugins, load) in [
        (&[base][..], 150.0),
        (&[base, again], 160.0),
        (&[base, own], 170.0),
        (&[base, again, own], 170.0),
        // The id of the record is lower than that of the other one, and its plugin is later all the same.
        (&[base, own, again], 160.0),
    ] {
        assert_eq!(says(plugins), (Some(5), Some(load)));
    }
    let twice = [float(0x11, LOAD, 1.0), float(0x10, LOAD, 2.0)];
    assert_eq!(says(&[("Base.esm", &[], &twice)]), (None, Some(2.0)));
}

/// By claim C12 of `specs/esm/form-ids.md` many settings have the id 0, which no form can have.
#[test]
fn a_setting_counts_whatever_its_id_is() {
    let zero = [float(0, LOAD, 150.0), int(0, HOURS, 5)];
    let later = [int(0x0100_0005, HOURS, 6)];
    let zero = ("Base.esm", &[][..], &zero[..]);
    let later = ("Later.esp", &["Base.esm"][..], &later[..]);
    assert_eq!(says(&[zero, later]), (Some(6), Some(150.0)));
}

#[test]
fn a_deleted_record_says_nothing() {
    let base = [
        float(0x10, LOAD, 150.0),
        int(0x11, HOURS, 5),
        int(0x12, HOURS, 7),
    ];
    let mod_ = [
        deleted(float(0x10, LOAD, 1.0)),
        deleted(int(0x12, HOURS, 1)),
        deleted(int(0, HOURS, 2)),
    ];
    let base = ("Base.esm", &[][..], &base[..]);
    let mod_ = ("Mod.esp", &["Base.esm"][..], &mod_[..]);
    assert_eq!(says(&[base, mod_]), (Some(5), None));
}

#[test]
fn a_damaged_value_is_left_out_with_a_line_and_the_one_before_it_counts() {
    let base = [float(0x10, LOAD, 150.0), int(0x11, HOURS, 5)];
    let mut no_value = RecordSpec::new(b"GMST", 0x0100_0007);
    no_value = no_value.sub(b"EDID", b"fAVDCritLuckMult\0");
    let damaged = [
        float(0x10, LOAD, f32::INFINITY),
        record(0x0100_0005, LOAD, &[1, 2]),
        int(0x11, HOURS, -5),
        record(0x0100_0006, HOURS, b"\0"),
        no_value,
        int(0, HOURS, -6),
    ];
    let base = ("Base.esm", &[][..], &base[..]);
    let damaged = ("Damaged.esp", &["Base.esm"][..], &damaged[..]);
    let (settings, problems) = read(&[], &[base, damaged]);
    assert_eq!(
        (settings.int(HOURS), settings.float(LOAD)),
        (Some(5), Some(150.0))
    );
    assert_eq!(settings.float(LUCK), None);
    let expected = [
        (
            "Base.esm",
            LOAD,
            "is no number for the setting fAVDCarryWeightsBase",
        ),
        (
            "Damaged.esp",
            LOAD,
            "is no number for the setting fAVDCarryWeightsBase",
        ),
        (
            "Base.esm",
            HOURS,
            "has -5 for the setting iHoursToRespawnCell, and no rule can use that",
        ),
        (
            "Damaged.esp",
            HOURS,
            "is no number for the setting iHoursToRespawnCell",
        ),
        (
            "Damaged.esp",
            LUCK,
            "is no number for the setting fAVDCritLuckMult",
        ),
        (
            "Damaged.esp",
            HOURS,
            "has -6 for the setting iHoursToRespawnCell, and no rule can use that",
        ),
    ];
    assert_eq!(problems.len(), expected.len(), "{problems:#?}");
    for (problem, (owner, setting, told)) in problems.iter().zip(expected) {
        assert!(problem.starts_with("Damaged.esp: GMST "), "{problem}");
        assert!(
            problem.contains(owner) && problem.contains(setting),
            "{problem}"
        );
        assert!(problem.ends_with(&format!("DATA {told}")), "{problem}");
    }
}

#[test]
fn a_plugin_full_of_damaged_settings_does_not_fill_the_report() {
    let records: Vec<_> = (1..=130).map(|local| int(local, HOURS, -1)).collect();
    let (_, problems) = read(&[], &[("Base.esm", &[], &records)]);
    assert_eq!(problems.len(), MOST_TOLD + 1);
    let last = problems.last().unwrap();
    assert!(last.starts_with("Base.esm: 30 more records"), "{last}");
}

#[test]
fn a_file_that_does_not_open_is_told_once() {
    let records = [int(0x10, HOURS, 5), int(0x11, HOURS, 6)];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let open = |_: &_| Err::<io::Cursor<&[u8]>, _>(io::ErrorKind::NotFound.into());
    let mut problems = Vec::new();
    for told in [2, 4] {
        let mut settings = Settings::default();
        settings.read(plugins.order(), plugins.records(), open, &mut problems);
        let [problem] = &problems[..] else {
            panic!("{problems:?}")
        };
        let said = problem.to_string();
        assert!(said.ends_with(&format!("because of it: {told}")), "{said}");
    }
}

#[test]
fn a_plugin_wins_over_the_table_of_the_game() {
    let table = [(HOURS, 72.0), (LOAD, 150.0), (LUCK, 1.0)];
    let records = [int(0x10, HOURS, 5), float(0x11, LUCK, f32::NAN)];
    let (settings, problems) = read(&table, &[("Base.esm", &[], &records)]);
    assert_eq!(settings.int(HOURS), Some(5));
    assert_eq!(settings.float(LOAD), Some(150.0));
    // What is damaged does not take away what the table says.
    assert_eq!((settings.float(LUCK), problems.len()), (Some(1.0), 1));
}

#[test]
fn a_table_gives_only_what_a_rule_can_use() {
    let wrong = [
        ("fMadeUp", 1.0),
        (HOURS, 0.5),
        (HOURS, -1.0),
        (HOURS, 1e9),
        (LOAD, f32::NAN),
    ];
    for entry in wrong {
        assert_eq!(
            Settings::of_table(&[entry]),
            Settings::default(),
            "{entry:?}"
        );
    }
    // Every setting that is used is a number, because no rule can use a text.
    assert!(used().all(|setting| !setting.name.starts_with('s')));
}
