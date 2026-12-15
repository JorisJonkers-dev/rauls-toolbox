// SPDX-License-Identifier: GPL-3.0-only

//! Property tests: documents survive a trip through their text form.

use std::collections::BTreeMap;

use nvplay_contract::describe::SettingValue;
use nvplay_contract::events::{Event, Level, parse_line};
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::Verb;
use proptest::prelude::*;

fn value() -> impl Strategy<Value = SettingValue> {
    prop_oneof![
        any::<bool>().prop_map(SettingValue::Bool),
        any::<i64>().prop_map(SettingValue::Integer),
        ".{0,12}".prop_map(SettingValue::Text),
    ]
}

fn names() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(".{0,16}", 0..5)
}

prop_compose! {
    fn plan()(
        data_folders in names(),
        archives in names(),
        plugins in names(),
        inis in names(),
        saves_folder in ".{0,16}",
        overwrite_folder in ".{0,16}",
        setting_overrides in prop::collection::btree_map("[a-z.]{1,12}", value(), 0..4),
        ownership_record in ".{0,16}",
    ) -> LaunchPlan {
        LaunchPlan {
            data_folders, archives, plugins, inis, saves_folder, overwrite_folder,
            setting_overrides: BTreeMap::from_iter(setting_overrides),
            ownership_record,
            ..LaunchPlan::default()
        }.sealed()
    }
}

fn event() -> impl Strategy<Value = Event> {
    let level = prop_oneof![
        Just(Level::Debug),
        Just(Level::Info),
        Just(Level::Warning),
        Just(Level::Error)
    ];
    prop_oneof![
        prop::sample::select(Verb::ALL.to_vec()).prop_map(Event::started),
        (".{0,12}", any::<u64>(), prop::option::of(any::<u64>()))
            .prop_map(|(phase, done, total)| Event::Progress { phase, done, total }),
        (level, ".{0,40}").prop_map(|(level, message)| Event::Log { level, message }),
        any::<u8>().prop_map(|exit_code| Event::Finished { exit_code }),
    ]
}

proptest! {
    #[test]
    fn a_plan_round_trips_and_keeps_its_digest(plan in plan()) {
        let read = LaunchPlan::from_json(&plan.to_json()).unwrap();
        prop_assert_eq!(read.compute_digest(), plan.digest.clone());
        prop_assert_eq!(read, plan);
    }

    #[test]
    fn an_event_round_trips_through_one_line(event in event()) {
        let line = event.to_line();
        prop_assert_eq!(line.lines().count(), 1);
        prop_assert_eq!(parse_line(&line), Ok(Some(event)));
    }
}
