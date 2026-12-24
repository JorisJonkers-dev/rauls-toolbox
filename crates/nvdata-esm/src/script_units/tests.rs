// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::script_blob::{local_variable, script_header};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::Plugin;

fn units_of(records: Vec<RecordSpec>) -> (Vec<ScriptUnit<RawFormId>>, ReadIssues) {
    let mut group = GroupSpec::top(b"SCPT");
    for record in records {
        group = group.record(record);
    }
    let bytes = PluginFile::new().group(group).build();
    let plugin = Plugin::parse(&bytes).expect("a plugin");
    let mut issues = ReadIssues::default();
    let units = read_nodes(plugin.nodes(), &mut issues);
    (units, issues)
}

fn one(record: RecordSpec) -> ScriptUnit<RawFormId> {
    let (mut units, issues) = units_of(vec![record]);
    assert!(issues.is_empty(), "{:?}", issues.iter().collect::<Vec<_>>());
    assert_eq!(units.len(), 1);
    units.remove(0)
}

fn id(bits: u32) -> RawFormId {
    RawFormId::new(bits)
}

fn unit_subs(record: RecordSpec, compiled: &[u8]) -> RecordSpec {
    record
        .sub(
            b"SCHR",
            &script_header(2, u32::try_from(compiled.len()).unwrap(), 1, 0, 0),
        )
        .sub(b"SCDA", compiled)
        .sub(b"SCTX", b"Made up caf\xe9")
        .sub(b"SLSD", &local_variable(3, 1))
        .sub(b"SCVR", b"counter\0")
        .sub(b"SCRO", &0x0100_0010_u32.to_le_bytes())
        .sub(b"SCRV", &1_u32.to_le_bytes())
}

#[test]
fn a_script_record_gives_one_unit_with_everything_its_subrecords_hold() {
    covers(&[ids::formats::script_bytecode::SCRIPT_UNITS]);
    let unit = one(unit_subs(RecordSpec::new(b"SCPT", 0x0100_0001), &[1, 2, 3]));
    assert_eq!(
        unit.owner,
        UnitOwner::Script {
            form: id(0x0100_0001)
        }
    );
    assert_eq!(unit.kind, ScriptKind::Object);
    assert_eq!(unit.header.ref_count, 2);
    assert_eq!(unit.header.compiled_size, 3);
    assert_eq!(unit.header.variable_count, 1);
    assert!(unit.has_compiled);
    assert_eq!(unit.bytes, [1, 2, 3]);
    assert_eq!(unit.source.as_deref(), Some("Made up caf\u{e9}"));
    assert_eq!(
        unit.variables,
        [VarDecl {
            index: 3,
            name: "counter".into(),
            ty: VarType::Integer
        }]
    );
    assert_eq!(
        unit.refs,
        [RefSlot::Form(id(0x0100_0010)), RefSlot::Local(1)]
    );
}

#[test]
fn a_record_with_no_header_has_no_units_and_a_unit_without_compiled_bytes_says_so() {
    let (units, issues) = units_of(vec![RecordSpec::new(b"SCPT", 1).sub(b"EDID", b"x\0")]);
    assert_eq!(units, []);
    assert!(issues.is_empty());
    let unit = one(RecordSpec::new(b"SCPT", 1).sub(b"SCHR", &script_header(0, 0, 0, 1, 0)));
    assert!(!unit.has_compiled);
    assert_eq!(unit.kind, ScriptKind::Quest);
}

#[test]
fn quest_stages_number_their_units_per_stage() {
    covers(&[ids::formats::script_bytecode::SCRIPT_UNITS]);
    let mut record = RecordSpec::new(b"QUST", 5);
    for (stage, units) in [(10_i16, 2), (-3, 1)] {
        record = record.sub(b"INDX", &stage.to_le_bytes());
        for _ in 0..units {
            record = unit_subs(record, &[1]);
        }
    }
    let (units, issues) = units_of(vec![record]);
    assert!(issues.is_empty());
    let owners: Vec<_> = units.iter().map(|u| u.owner.clone()).collect();
    assert_eq!(
        owners,
        [
            UnitOwner::QuestStage {
                form: id(5),
                stage: 10,
                entry: 0
            },
            UnitOwner::QuestStage {
                form: id(5),
                stage: 10,
                entry: 1
            },
            UnitOwner::QuestStage {
                form: id(5),
                stage: -3,
                entry: 0
            },
        ]
    );
}

#[test]
fn a_quest_unit_before_any_stage_and_a_short_stage_index_are_other_units() {
    let record = unit_subs(RecordSpec::new(b"QUST", 5), &[1]);
    assert!(matches!(one(record).owner, UnitOwner::Other { sig, .. } if &sig == b"QUST"));
    let record = unit_subs(RecordSpec::new(b"QUST", 5).sub(b"INDX", &[1]), &[1]);
    let (units, issues) = units_of(vec![record]);
    assert_eq!(issues.count(ReadIssueKind::StageShort), 1);
    assert!(matches!(units[0].owner, UnitOwner::Other { .. }));
}

#[test]
fn a_dialogue_line_has_a_begin_unit_then_an_end_unit_after_next() {
    covers(&[ids::formats::script_bytecode::SCRIPT_UNITS]);
    let record = unit_subs(RecordSpec::new(b"INFO", 7), &[1]).sub(b"NEXT", &[]);
    let record = unit_subs(record, &[2]);
    let (units, _) = units_of(vec![record]);
    assert_eq!(
        units[0].owner,
        UnitOwner::Info {
            form: id(7),
            end: false
        }
    );
    assert_eq!(
        units[1].owner,
        UnitOwner::Info {
            form: id(7),
            end: true
        }
    );
}

#[test]
fn a_package_names_its_event_from_the_marker_before_the_unit() {
    let mut record = RecordSpec::new(b"PACK", 8);
    for marker in [b"POBA", b"POEA", b"POCA"] {
        record = unit_subs(record.sub(marker, &[]), &[1]);
    }
    let (units, _) = units_of(vec![record]);
    let events: Vec<_> = units
        .iter()
        .map(|u| match u.owner {
            UnitOwner::Package { event, .. } => event,
            ref other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        events,
        [PackageEvent::Begin, PackageEvent::End, PackageEvent::Change]
    );
    let (units, _) = units_of(vec![unit_subs(RecordSpec::new(b"PACK", 8), &[1])]);
    assert!(matches!(units[0].owner, UnitOwner::Other { .. }));
}

#[test]
fn terminal_items_perk_entries_and_patrols_own_the_unit_after_their_marker() {
    let term = unit_subs(
        RecordSpec::new(b"TERM", 1)
            .sub(b"ITXT", b"a\0")
            .sub(b"ITXT", b"b\0"),
        &[1],
    );
    let perk = unit_subs(RecordSpec::new(b"PERK", 2).sub(b"PRKE", &[0; 3]), &[1]);
    let patrol = unit_subs(RecordSpec::new(b"REFR", 3).sub(b"XPPA", &[]), &[1]);
    let plain = unit_subs(RecordSpec::new(b"REFR", 4), &[1]);
    let (units, _) = units_of(vec![term, perk, patrol, plain]);
    assert_eq!(
        units[0].owner,
        UnitOwner::Terminal {
            form: id(1),
            item: 1
        }
    );
    assert_eq!(
        units[1].owner,
        UnitOwner::Perk {
            form: id(2),
            entry: 0
        }
    );
    assert_eq!(units[2].owner, UnitOwner::Patrol { form: id(3) });
    assert_eq!(
        units[3].owner,
        UnitOwner::Other {
            sig: *b"REFR",
            form: id(4),
            ordinal: 0
        }
    );
}

#[test]
fn short_subrecords_are_counted_by_kind_and_the_unit_is_kept() {
    covers(&[ids::formats::script_bytecode::SCRIPT_UNITS]);
    let record = RecordSpec::new(b"SCPT", 1)
        .sub(b"SCHR", &[0; 5])
        .sub(b"SLSD", &[0; 5])
        .sub(b"SCVR", b"orphan\0")
        .sub(b"SCRO", &[1, 2])
        .sub(b"SCRV", &[1]);
    let (units, issues) = units_of(vec![record]);
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].kind, ScriptKind::Other(0xFFFF));
    assert_eq!(issues.count(ReadIssueKind::HeaderShort), 1);
    assert_eq!(issues.count(ReadIssueKind::VariableShort), 1);
    assert_eq!(issues.count(ReadIssueKind::NameWithoutVariable), 1);
    assert_eq!(issues.count(ReadIssueKind::ReferenceShort), 2);
    assert_eq!(issues.iter().count(), 4);
    assert!(!issues.is_empty());
}

#[test]
fn a_second_name_for_one_variable_is_counted() {
    let record = RecordSpec::new(b"SCPT", 1)
        .sub(b"SCHR", &script_header(0, 0, 1, 0, 0))
        .sub(b"SLSD", &local_variable(1, 0))
        .sub(b"SCVR", b"a\0")
        .sub(b"SCVR", b"b\0");
    let (units, issues) = units_of(vec![record]);
    assert_eq!(units[0].variables[0].name, "a");
    assert_eq!(issues.count(ReadIssueKind::NameWithoutVariable), 1);
}

#[test]
fn issues_merge_and_every_kind_has_a_name() {
    let mut a = ReadIssues::default();
    a.note(ReadIssueKind::HeaderShort);
    let mut b = ReadIssues::default();
    b.note(ReadIssueKind::HeaderShort);
    b.note(ReadIssueKind::StageShort);
    a.merge(&b);
    assert_eq!(a.count(ReadIssueKind::HeaderShort), 2);
    assert_eq!(a.count(ReadIssueKind::StageShort), 1);
    assert_eq!(a.count(ReadIssueKind::RecordUnreadable), 0);
    let mut names: Vec<_> = [
        ReadIssueKind::RecordUnreadable,
        ReadIssueKind::HeaderShort,
        ReadIssueKind::VariableShort,
        ReadIssueKind::NameWithoutVariable,
        ReadIssueKind::ReferenceShort,
        ReadIssueKind::StageShort,
        ReadIssueKind::OverLimit,
    ]
    .map(ReadIssueKind::name)
    .to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 7);
}

#[test]
fn a_record_whose_subrecords_cannot_be_read_is_counted() {
    // The compressed flag on data that is not a zlib stream.
    let mut record = RecordSpec::new(b"SCPT", 1).sub(b"SCHR", &script_header(0, 0, 0, 0, 0));
    record.flags = 0x0004_0000;
    let (units, issues) = units_of(vec![record]);
    assert_eq!(units, []);
    assert_eq!(issues.count(ReadIssueKind::RecordUnreadable), 1);
}

#[test]
fn a_record_that_breaks_off_after_its_script_gives_no_unit() {
    let bytes = PluginFile::new()
        .group(
            GroupSpec::top(b"SCPT")
                .record(unit_subs(RecordSpec::new(b"SCPT", 1), &[1, 2]).sub(b"EDID", b"made up\0")),
        )
        .build();
    let at = bytes.windows(4).position(|w| w == b"EDID").unwrap();
    let mut damaged = bytes;
    damaged[at + 5] = 1;
    let plugin = Plugin::parse(&damaged).expect("the groups are sound");
    let mut issues = ReadIssues::default();
    assert_eq!(read_nodes(plugin.nodes(), &mut issues), []);
    assert_eq!(issues.count(ReadIssueKind::RecordUnreadable), 1);
}

/// The units a plugin of four script records gives under `limits`, and the records that were left out.
fn under(limits: ScanLimits, body: Body) -> (usize, u64) {
    // 6 + 20 bytes of header, 6 + 1000 of compiled code: 1032 bytes for each unit, two units in a record.
    let record = |id| {
        (0..2).fold(RecordSpec::new(b"SCPT", id).body(body), |record, _| {
            record
                .sub(b"SCHR", &script_header(0, 1000, 0, 0, 0))
                .sub(b"SCDA", &[0; 1000])
        })
    };
    let group = (1..=4).fold(GroupSpec::top(b"SCPT"), |g, id| g.record(record(id)));
    let bytes = PluginFile::new().group(group).build();
    let plugin = Plugin::parse(&bytes).expect("a plugin");
    let (mut units, mut issues) = (0, ReadIssues::default());
    visit_units(plugin.nodes(), &limits, &mut issues, |unit| {
        assert_eq!(
            unit.bytes.len(),
            1000,
            "a unit is given whole or not at all"
        );
        units += 1;
    });
    assert_eq!(issues.iter().count(), usize::from(!issues.is_empty()));
    (units, issues.count(ReadIssueKind::OverLimit))
}

#[test]
fn the_units_of_a_plugin_have_limits_and_the_records_left_out_are_counted() {
    covers(&[ids::formats::script_bytecode::SCRIPT_UNITS]);
    let all = ScanLimits::DEFAULT;
    assert_eq!(under(all, Body::Zlib), (8, 0));
    // A limit in the middle of the second record: its first unit is given, and the record counts as left out.
    let scripts = ScanLimits { scripts: 3, ..all };
    assert_eq!(under(scripts, Body::Plain), (3, 3));
    let bytes = ScanLimits {
        script_bytes: 3 * 1032,
        ..all
    };
    assert_eq!(under(bytes, Body::Plain), (3, 3));
    let bytes = ScanLimits {
        script_bytes: 4 * 1032 - 1,
        ..all
    };
    assert_eq!(under(bytes, Body::Plain), (3, 3));
    // Two records of 2064 bytes fit; the third is not inflated.
    let inflated = ScanLimits {
        inflated_total: 3 * 2064 - 1,
        ..all
    };
    assert_eq!(under(inflated, Body::Zlib), (4, 2));
    assert_eq!(under(inflated, Body::Plain), (8, 0));
}

fn def_of(record: RecordSpec, plugin: usize) -> FormDef<RawFormId> {
    let sig = record.sig;
    let bytes = PluginFile::new()
        .group(GroupSpec::top(&sig).record(record))
        .build();
    let parsed = Plugin::parse(&bytes).expect("a plugin");
    let mut out = None;
    visit_records(parsed.nodes(), &mut |record, _| {
        out = Some(read_form_def(record, plugin));
    });
    out.expect("a record")
}

#[test]
fn a_form_definition_reads_script_base_template_and_the_flag() {
    covers(&[ids::formats::script_bytecode::REMOTE_SCRIPT_INDEX]);
    let mut acbs = vec![0; 24];
    acbs[22..24].copy_from_slice(&(1_u16 << 9).to_le_bytes());
    let def = def_of(
        RecordSpec::new(b"NPC_", 9)
            .sub(b"ACBS", &acbs)
            .sub(b"SCRI", &0x20_u32.to_le_bytes())
            .sub(b"TPLT", &0x30_u32.to_le_bytes()),
        2,
    );
    assert_eq!(def.plugin, 2);
    assert_eq!(def.sig, *b"NPC_");
    assert_eq!(def.script, Some(id(0x20)));
    assert_eq!(def.template, Some(id(0x30)));
    assert_eq!(def.base, None);
    assert!(def.template_script);
}

#[test]
fn only_actors_read_templates_and_flags_and_the_first_script_and_base_win() {
    let def = def_of(
        RecordSpec::new(b"REFR", 9)
            .sub(b"NAME", &1_u32.to_le_bytes())
            .sub(b"NAME", &2_u32.to_le_bytes())
            .sub(b"SCRI", &3_u32.to_le_bytes())
            .sub(b"SCRI", &4_u32.to_le_bytes())
            .sub(b"TPLT", &5_u32.to_le_bytes())
            .sub(b"ACBS", &[0xFF; 24]),
        0,
    );
    assert_eq!(def.base, Some(id(1)));
    assert_eq!(def.script, Some(id(3)));
    assert_eq!(def.template, None);
    assert!(!def.template_script);
    // Short subrecords give nothing and do not fail.
    let def = def_of(
        RecordSpec::new(b"NPC_", 9)
            .sub(b"SCRI", &[1])
            .sub(b"ACBS", &[0; 4]),
        0,
    );
    assert_eq!(def.script, None);
    assert!(!def.template_script);
}
