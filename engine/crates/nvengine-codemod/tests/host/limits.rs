// SPDX-License-Identifier: GPL-3.0-only

//! What a mod may cost in one tick, and that the cost is the same every time.

use nvengine_codemod::{Budget, Cost, ModStatus, News, Usage};
use nvsim_core::Tick;
use nvsim_script::Value;

use crate::calls::{counted, sent};
use crate::made_up::{Running, SMALL, asks_for_all, id, notes};
use crate::runtime::UNITS;

#[test]
fn many_small_calls_in_one_tick_are_stopped_and_the_next_tick_begins_anew() {
    let program = b"[Half]\nwork 8\ngive 1.0\n[hook]\ngive 9.0";
    let mut running = Running::new(&[(asks_for_all("busy", ""), program)]);
    let call = |running: &mut Running| running.function("busy:Half", 1.0).unwrap();
    // Each call takes ten steps, and there are thirty.
    for _ in 0..3 {
        assert_eq!(call(&mut running), Value::Float(1.0));
    }
    assert_eq!(call(&mut running), Value::Float(0.0));
    let result = running.hook(1.0);
    assert_eq!((result.value, result.failed), (Value::Float(1.0), vec![]));
    let events = [counted(0)];
    let news = News {
        events: &events,
        ..News::default()
    };
    let turn = running.deliver(&news);
    let words = [
        "[busy] the mod used up what it may do in one tick, and is not called again before the next",
        "[busy] `busy:Half` was called and its mod does not run; the caller got an empty value",
    ];
    assert_eq!(notes(&turn), words);
    // What it was not told waits, and that is no failure.
    assert_eq!(running.saw(), [""; 0]);
    assert_eq!(call(&mut running), Value::Float(1.0));
    running.deliver(&News::default());
    assert_eq!(running.saw(), ["busy: tick 2; event [Int(0)]"]);
}

/// So it never depends on others, such as a script that calls its functions, whether a call fails.
#[test]
fn a_call_only_starts_when_everything_that_it_may_use_is_left() {
    let program = b"[Half]\nwork 7\ngive 1.0";
    let mut running = Running::new(&[(asks_for_all("busy", ""), program)]);
    for _ in 0..3 {
        assert_eq!(running.function("busy:Half", 1.0), Ok(Value::Float(1.0)));
    }
    // Three steps are left. It would need nine, and may use ten.
    assert_eq!(running.function("busy:Half", 1.0), Ok(Value::Float(0.0)));
    let busy = running.host.get(&id("busy")).unwrap();
    assert_eq!(
        (UNITS.usage(busy.spent()).cost.steps, busy.status()),
        (27, ModStatus::Running)
    );
}

/// A mod may keep what it likes within a tick, and nothing longer.
#[test]
fn a_mod_remembers_nothing_from_one_tick_to_the_next() {
    let program = b"[Half]\nremember\ngive 1.0";
    let mut running = Running::new(&[(asks_for_all("made-up", ""), program)]);
    for tick in 1..3 {
        running.host.begin(Tick(tick));
        running.function("made-up:Half", 1.0).unwrap();
        running.function("made-up:Half", 1.0).unwrap();
    }
    let twice = ["made-up: remembers 1", "made-up: remembers 2"];
    assert_eq!(running.saw(), [twice, twice].concat());
}

#[test]
fn a_command_over_the_limit_of_the_tick_is_dropped_and_the_mod_is_told() {
    let program = b"[Half]\ncall SetCount 1 1\ncall SetCount 2 2\ngive 1.0";
    let mut running = Running::new(&[(asks_for_all("busy", ""), program)]);
    for _ in 0..2 {
        assert_eq!(running.function("busy:Half", 1.0), Ok(Value::Float(1.0)));
    }
    running.host.begin(Tick(2));
    let turn = running.deliver(&News::default());
    let commands = [
        sent("busy", 1, 2, 1, 1),
        sent("busy", 2, 2, 2, 2),
        sent("busy", 3, 2, 1, 1),
    ];
    assert_eq!((turn.commands, turn.notes), (commands.to_vec(), vec![]));
    assert_eq!(
        running.saw().pop().unwrap(),
        "busy: tick 2; ticket 4 dropped"
    );
}

#[test]
fn lines_over_the_limit_are_counted_and_are_no_failure() {
    let program = b"[Half]\nlog a\x1b[31m\tline\nlog b\nlog c\ngive 1.0";
    let mut running = Running::new(&[(asks_for_all("chatty", ""), program)]);
    for _ in 0..2 {
        assert_eq!(running.function("chatty:Half", 1.0), Ok(Value::Float(1.0)));
    }
    let turn = running.deliver(&News::default());
    assert_eq!(
        notes(&turn),
        [
            "[chatty] a\u{FFFD}[31m line",
            "[chatty] b",
            "[chatty] c",
            "[chatty] a\u{FFFD}[31m line",
            "[chatty] 2 more lines did not fit into the log",
        ]
    );
}

/// A session with everything in it: reads, commands, logs, failures and a mod that is disabled.
/// Gives all that comes out of it, with the cost of every mod in every tick.
fn session() -> Vec<String> {
    let needs = "[depends]\none = \"1.0\"\n";
    let mut running = Running::new(&[
        (
            asks_for_all("two", needs),
            b"call one:Half 4.0\ncall SetCount 1 1\n[hook]\ncall one:Half input\ngive last",
        ),
        (
            asks_for_all("one", ""),
            b"call CountOf 3\ncall SetCount 2 last\nlog said\n[Half]\ncall CountOf 2\ngive 0.5",
        ),
        (asks_for_all("three", ""), b"work 3\nfail\n[hook]\ngive nan"),
    ]);
    let mut out = Vec::new();
    for tick in 0..6 {
        out.push(format!("{:?}", running.hook(1.0)));
        let events: Vec<_> = (0..tick).map(counted).collect();
        let news = News {
            events: &events,
            ..News::default()
        };
        let turn = running.host.deliver(&mut crate::made_up::Doubles, &news);
        out.push(format!("{turn:?}"));
        let ids: Vec<_> = running.host.ids().cloned().collect();
        for id in ids {
            let loaded = running.host.get(&id).unwrap();
            out.push(format!("{id}: {:?}, {:?}", loaded.spent(), loaded.status()));
        }
        running.host.begin(Tick(tick + 2));
    }
    out.extend(running.saw());
    out
}

/// There is no clock, no address and no order of a hash map in what the host does. The exact cost
/// stands here so that a machine on which it is another one fails.
#[test]
fn the_same_calls_give_the_same_commands_answers_and_costs() {
    let first = session();
    assert!(first.len() > 30);
    for _ in 0..3 {
        assert_eq!(session(), first);
    }

    let program = b"call CountOf 3\nhold 40\ncall SetCount 1 last\nwork 2";
    let mut running = Running::new(&[(asks_for_all("made-up", ""), program)]);
    let events = [counted(0)];
    let news = News {
        events: &events,
        ..News::default()
    };
    running.host.deliver(&mut crate::made_up::Doubles, &news);
    let usage = Usage {
        cost: Cost {
            steps: 6,
            memory_bytes: 40,
        },
        commands: 1,
        calls: 2,
    };
    let spent = running.host.get(&id("made-up")).unwrap().spent();
    assert_eq!(UNITS.usage(spent), usage);
    let limit = Budget {
        calls: 1,
        ..SMALL.call
    };
    assert!(spent.over(limit).is_some() && spent.over(SMALL.call).is_none());
}
