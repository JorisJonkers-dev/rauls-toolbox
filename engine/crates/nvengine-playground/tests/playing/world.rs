// SPDX-License-Identifier: GPL-3.0-only

//! What a test can do in the room, with a mod and without.

use nvengine_modsdk::guest::{Engine, Mod, News, Value};
use nvengine_modsdk::rows::{mod_data_int, set_mod_data_int, show_message};
use nvengine_playground::{Message, Playground};

/// Keeps how often it was called, and shows a message for each time.
pub const COUNTER: &str = r#"
schema_version = 2
id = "counter"
name = "Counter"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "counter.wasm"
permissions = ["ui.show", "mod_data.read", "mod_data.write"]

[requires]
"nvengine:code-mod" = "0.5"

[[function]]
name = "Count"
summary = "Counts one more, and gives how many there were."
returns = "int"
params = [{ name = "message", type = "form" }]

[data]
schema = 1

[data.values]
count = { kind = "int" }
"#;

pub struct Counter;

impl Mod for Counter {
    fn on_events(engine: &mut dyn Engine, _: News) {
        // It subscribes to nothing, so only the answers to its own calls come here.
        assert_eq!(engine.event_number("activated"), None);
    }

    fn call_function(engine: &mut dyn Engine, _: u32, arguments: Vec<Value>) -> Value {
        let before = mod_data_int(engine, "count", None).unwrap();
        set_mod_data_int(engine, "count", before + 1, None).unwrap();
        let [Value::Form(message)] = arguments[..] else {
            panic!("the row says a form")
        };
        #[expect(clippy::cast_precision_loss, reason = "a test counts to three")]
        let value = before as f64;
        show_message(engine, message, Some(value)).unwrap();
        before.into()
    }
}

/// It has its data before the first tick, and a second call before the next one reads what was there before the first.
#[test]
fn a_function_of_a_mod_is_called_by_its_name_and_its_changes_come_with_the_next_tick() {
    let mut w = Playground::with_mod::<Counter>(COUNTER);
    let message = w.form("message");
    let count = |w: &mut Playground| w.call("counter:Count", &[message.into()]);
    count(&mut w).equals(0);
    count(&mut w).equals(0);
    w.value("count", None).equals(Value::Nothing);
    assert_eq!(w.messages(), []);
    w.tick();
    w.value("count", None).equals(1);
    count(&mut w).equals(1);
    w.tick();
    w.value("count", None).equals(2);
    let shown = |tick, value: f64| Message {
        tick,
        message,
        values: vec![value.into()],
    };
    let all = [shown(1, 0.0), shown(1, 0.0), shown(2, 1.0)];
    assert_eq!(w.messages(), all);
    let why = w.try_call("counter:Sum", &[]).unwrap_err();
    let line = "refused: no mod here has the function `counter:Sum`";
    assert_eq!(why.lines().nth(1), Some(line));
}

#[test]
fn nothing_happens_between_two_ticks_and_a_function_of_the_game_answers_at_once() {
    let mut w = Playground::without_mod();
    let (chest, coin) = (w.place("chest", &[("x", 3.0), ("y", 4.0)]), w.form("coin"));
    let held = [chest.into(), coin.into()];
    w.call("GetItemCount", &held).equals(0);
    w.call("AddItem", &[chest.into(), coin.into(), 5.into()]);
    w.call("GetItemCount", &held).equals(5);
    w.call("GetDistance", &[w.player().into(), chest.into()])
        .equals(5);
    assert_eq!(w.now(), 0);
    w.tick();
    assert_eq!(w.now(), 1);
    // The player is somebody who can be given something too.
    let player = w.player();
    w.call("AddItem", &[player.into(), coin.into(), 2.into()]);
    w.call("GetItemCount", &[player.into(), coin.into()])
        .equals(2);
}

#[test]
fn a_thing_that_is_switched_off_cannot_be_used() {
    let mut w = Playground::without_mod();
    let switch = w.place("switch", &[]);
    w.call("Disable", &[switch.into()]);
    let used = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.activate(switch)));
    assert!(used.is_err());
    w.call("Enable", &[switch.into()]);
    w.activate(switch);
}
