// SPDX-License-Identifier: GPL-3.0-only

//! What a mod is told, what it can call, and what becomes of what it sends.

use nvengine_codemod::{EventKind, FunctionId, Happened, News, RowKind};
use nvsim_core::{
    Answer, Answered, CommandEnvelope, CommandSource, EventRecord, EventSeq, Inbox, Origin,
    ProjectionDelta, SystemId, Tick,
};
use nvsim_script::Value;

use crate::made_up::{Doubles, Running, SetCount, asks_for_all, id, manifest, notes};

pub fn counted(seq: u64) -> EventRecord<Happened> {
    EventRecord {
        tick: Tick(1),
        seq: EventSeq(seq),
        cause: None,
        origin: Origin::System(SystemId("a test")),
        event: Happened {
            kind: EventKind(0),
            about: None,
            values: vec![Value::Int(i64::try_from(seq).unwrap())],
        },
    }
}

pub fn sent(id: &str, seq: u64, tick: u64, which: i64, count: i64) -> CommandEnvelope<SetCount> {
    CommandEnvelope {
        source: CommandSource::CodeMod(crate::made_up::id(id)),
        seq,
        tick: Tick(tick),
        command: SetCount { which, count },
    }
}

#[test]
fn a_row_that_reads_is_answered_at_once_and_one_that_writes_gives_a_ticket() {
    let program = b"call CountOf 21\ncall SetCount 21 last\ncall CountOf 21\ncall SetCount 1 1";
    let mut running = Running::new(&[(asks_for_all("made-up", ""), program)]);
    let event = [counted(0)];
    let news = News {
        events: &event,
        ..News::default()
    };
    let turn = running.deliver(&news);
    assert_eq!(
        running.saw(),
        [
            "made-up: tick 1; event [Int(0)]",
            "made-up: CountOf = Int(42)",
            "made-up: SetCount = ticket 1",
            // Nothing is changed yet.
            "made-up: CountOf = Int(42)",
            "made-up: SetCount = ticket 2",
        ]
    );
    let commands = [sent("made-up", 1, 2, 21, 42), sent("made-up", 2, 2, 1, 1)];
    assert_eq!(turn.commands, commands);
}

#[test]
fn each_answer_goes_to_the_mod_that_has_the_ticket_and_to_no_other() {
    let program = b"call SetCount 1 1";
    let profile = [
        (asks_for_all("one", ""), &program[..]),
        (asks_for_all("two", ""), program),
    ];
    let mut running = Running::new(&profile);
    let answer = |id: &str, seq, answer| Answered {
        source: CommandSource::CodeMod(crate::made_up::id(id)),
        seq,
        answer,
    };
    let created = None;
    let tick = Tick(1);
    let answers = [
        answer("one", 7, Answer::Applied { tick, created }),
        answer("two", 7, Answer::Dropped),
    ];
    let news = News {
        answers: &answers,
        ..News::default()
    };
    let turn = running.deliver(&news);
    assert_eq!(
        running.saw(),
        [
            "one: tick 1; ticket 7 applied in 1",
            "one: SetCount = ticket 1",
            "two: tick 1; ticket 7 dropped",
            "two: SetCount = ticket 1",
        ]
    );
    // Each mod sends in its own name, in the order of the mods.
    assert_eq!(
        turn.commands,
        [sent("one", 1, 2, 1, 1), sent("two", 1, 2, 1, 1)]
    );
}

#[test]
fn a_mod_is_not_called_without_news_and_gets_no_more_than_fits() {
    let mut running = Running::new(&[
        (asks_for_all("listens", ""), b""),
        (manifest("wants-nothing", ""), b""),
    ]);
    running.deliver(&News::default());
    assert_eq!(running.saw(), [""; 0]);
    let events: Vec<_> = (0..3).map(counted).collect();
    let rows = |rows: &[i64]| -> Vec<_> {
        let form = |local| nvdata_resolve::FormId::from_parts(0, local).unwrap();
        let rows = rows.iter().zip(1..);
        rows.map(|(count, local)| (form(local), vec![Value::Int(*count)]))
            .collect()
    };
    let delta = ProjectionDelta {
        tick: Tick(2),
        events: EventSeq(3),
        full: true,
        added: rows(&[5, 6]),
        changed: Vec::new(),
        removed: Vec::new(),
    };
    let changes = [(RowKind(0), delta)];
    let news = News {
        events: &events,
        changes: &changes,
        answers: &[],
    };
    running.deliver(&news);
    running.deliver(&News::default());
    assert_eq!(
        running.saw(),
        [
            "listens: tick 2; event [Int(0)]; event [Int(1)]; row Added([Int(5)]); \
             row Added([Int(6)]); more",
            "listens: tick 3; event [Int(2)]",
        ]
    );
}

/// Every way in which a call can be refused. The mod gets the reason and goes on.
#[test]
fn a_call_that_the_host_does_not_let_through_is_refused_with_a_reason() {
    let cases = [
        (
            "world.read",
            "call SetCount 1 1",
            "the permission `world.write` is missing",
        ),
        (
            "world.write",
            "call CountOf 1",
            "the permission `world.read` is missing",
        ),
        (
            "world.read",
            "log a line",
            "the permission `log.write` is missing",
        ),
        (
            "world.write",
            "call TakeCount",
            "no code mod can call this function",
        ),
        (
            "world.write",
            "call Unsorted",
            "no code mod can call this function",
        ),
        (
            "world.write",
            "call Careless",
            "no code mod can call this function",
        ),
        (
            "world.read",
            "call Nobody",
            "no function `number 4294967295`",
        ),
        (
            "world.read",
            "call CountOf",
            "`CountOf` takes 1 to 1 arguments, not 0",
        ),
        (
            "world.read",
            "call CountOf 1.5",
            "`CountOf`: `which` is Int, not Float",
        ),
        (
            "world.read",
            "call Broken nan",
            "a value is not a number (NaN)",
        ),
        (
            "world.read",
            "call Broken long",
            "a text is longer than 65536 bytes",
        ),
        // What the engine gives crosses the same border.
        ("world.read", "call Broken", "a value is not a number (NaN)"),
        ("world.write", "call SetCount -1 1", "there is no such form"),
    ];
    for (permission, step, reason) in cases {
        let more = format!(
            "permissions = [\"world.read\", \"{permission}\"]\n[[subscription]]\nkind = \"counted\"\n"
        );
        let more = more.replace("\"world.read\", \"world.read\"", "\"world.read\"");
        // A mod that may not read cannot listen, so this one is reached by a ticket.
        let more = if permission == "world.write" {
            "permissions = [\"world.write\"]\n".to_owned()
        } else {
            more
        };
        let mut running = Running::new(&[(manifest("made-up", &more), step.as_bytes())]);
        let events = [counted(0)];
        let answers = [Answered {
            source: CommandSource::CodeMod(id("made-up")),
            seq: 1,
            answer: Answer::Dropped,
        }];
        let news = News {
            events: &events,
            answers: &answers,
            changes: &[],
        };
        let turn = running.deliver(&news);
        let saw = running.saw();
        assert_eq!(saw[1..], [format!("made-up: refused: {reason}")], "{step}");
        assert_eq!((turn.commands.len(), notes(&turn).len()), (0, 0), "{step}");
    }
}

#[test]
fn a_hook_goes_through_the_mods_in_their_order_and_can_only_read() {
    let program = b"[hook]\ncall CountOf 4\ncall SetCount 1 1\ngive 1.5";
    let mut running = Running::new(&[
        (asks_for_all("first", ""), program),
        (
            asks_for_all("second", ""),
            b"[hook]\ncall Broken input\ngive input",
        ),
        (manifest("no-hook", ""), b"[hook]\nfail"),
    ]);
    let result = running.hook(9.0);
    assert_eq!((result.value, result.failed), (Value::Float(1.5), vec![]));
    assert_eq!(
        running.saw(),
        [
            "first: CountOf = Int(8)",
            "first: refused: a function that changes something cannot run here",
            // The second one was given what the first one made of it, and the row it called is
            // answered with a value that does not cross.
            "second: refused: a value is not a number (NaN)",
        ]
    );
    let turn = running.deliver(&News::default());
    assert_eq!((turn.commands, turn.notes), (vec![], vec![]));
}

#[test]
fn no_mod_and_no_rule_can_tell_the_two_zeros_apart() {
    let mut running = Running::new(&[(asks_for_all("made-up", ""), b"[hook]\ngive -0.0")]);
    let zero = |value| match value {
        Value::Float(zero) => zero.to_bits(),
        other => panic!("{other:?}"),
    };
    assert_eq!(zero(running.hook(1.0).value), 0.0_f64.to_bits());
    let mut nobody = Running::new(&[]);
    assert_eq!(zero(nobody.hook(-0.0).value), 0.0_f64.to_bits());
    // The rule keeps what cannot be shown to a mod, and no mod is asked.
    let result = running.hook(f64::NAN);
    assert!(matches!(result.value, Value::Float(nan) if nan.is_nan()));
    assert_eq!(result.failed, []);
}

#[test]
fn a_function_gives_a_script_its_value_and_sends_what_it_changes_as_the_mod() {
    let program = b"[Half]\ncall SetCount 3 4\ngive 2.5";
    let mut running = Running::new(&[(asks_for_all("made-up", ""), program)]);
    assert_eq!(running.function("made-up:Half", 5.0), Ok(Value::Float(2.5)));
    let turn = running.deliver(&News::default());
    assert_eq!(turn.commands, [sent("made-up", 1, 2, 3, 4)]);
}

#[test]
fn a_function_of_a_mod_that_does_not_run_gives_an_empty_value_and_a_note() {
    let all = |id| asks_for_all(id, "");
    let profile = [(all("made-up"), &b""[..]), (all("absent"), &[0xFF])];
    let runtime = &mut crate::made_up::MadeUpRuntime::default();
    let agreed = crate::made_up::agreed(&profile);
    let started = crate::made_up::start(runtime, &agreed, &profile);
    let journal = runtime.journal.clone();
    let host = started.host;
    let mut running = Running { host, journal };
    assert_eq!(running.function("absent:Half", 5.0), Ok(Value::Float(0.0)));
    let turn = running.deliver(&News::default());
    let words = "[absent] `absent:Half` was called and its mod does not run; the caller got an \
                 empty value";
    assert_eq!(notes(&turn), [words]);
}

#[test]
fn a_script_that_calls_wrongly_gets_an_error_and_the_mod_does_not_run() {
    let mut running = Running::new(&[(asks_for_all("made-up", ""), b"[Half]\nfail")]);
    let nan = running.function("made-up:Half", f64::NAN).unwrap_err();
    assert_eq!(
        nan.to_string(),
        "`made-up:Half`: a value is not a number (NaN)"
    );
    let host = &mut running.host;
    let functions = host.functions().count();
    let half = FunctionId(u32::try_from(functions).unwrap() - 1);
    let one_too_many = [Value::Float(1.0), Value::Float(1.0)];
    for (function, args) in [
        (half, &one_too_many[..]),
        (half, &[Value::Int(1)]),
        // A row of the engine, and a number that no row has.
        (FunctionId(0), &[Value::Int(1)]),
        (FunctionId(99), &[]),
    ] {
        assert!(host.call_function(&mut Doubles, function, args).is_err());
    }
    assert_eq!(notes(&running.deliver(&News::default())), [""; 0]);
}

#[test]
fn a_subscription_to_a_form_of_a_plugin_that_is_not_there_is_named() {
    let more = "permissions = [\"world.read\"]\n[[subscription]]\nkind = \"counted\"\n\
                scope = \"Other.esp:000801\"\n";
    let mut running = Running::new(&[(manifest("made-up", more), b"")]);
    let words = "[made-up] the mod wants to know about `Other.esp:000801`, and that plugin is not in \
                 the load order";
    assert_eq!(notes(&running.deliver(&News::default())), [words]);
}

#[test]
fn after_a_load_the_numbers_go_on_and_the_mod_hears_that_it_missed_something() {
    let mut running = Running::new(&[(asks_for_all("made-up", ""), b"call SetCount 1 1")]);
    let events: Vec<_> = (0..6).map(counted).collect();
    let news = News {
        events: &events,
        ..News::default()
    };
    running.deliver(&news);
    let mut inbox = Inbox::new(Tick(40));
    inbox.take_in(sent("made-up", 17, 40, 1, 1)).unwrap();
    running.host.go_on_from(Tick(40), inbox.highest());
    running.saw();
    let turn = running.deliver(&News::default());
    // Two events still waited, and they belong to the game before the load.
    assert_eq!(running.saw()[0], "made-up: tick 40; missing");
    // The inbox takes the command, which it would not with a number that it had before.
    assert_eq!(turn.commands, [sent("made-up", 18, 41, 1, 1)]);
    for command in turn.commands {
        inbox.take_in(command).unwrap();
    }
}
