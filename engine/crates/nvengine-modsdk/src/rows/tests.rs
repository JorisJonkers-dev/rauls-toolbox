// SPDX-License-Identifier: GPL-3.0-only

use super::*;

/// The made-up rows of the table.
mod example {
    use super::*;

    include!(concat!(env!("OUT_DIR"), "/example_rows.rs"));
}

/// An engine that writes down what it is called with, and always gives the same.
struct Fake {
    reply: Result<Reply, String>,
    calls: Vec<(u32, Vec<Value>)>,
}

impl Fake {
    fn gives(reply: Reply) -> Self {
        Self {
            reply: Ok(reply),
            calls: Vec::new(),
        }
    }
}

impl Engine for Fake {
    fn call(&mut self, function: u32, arguments: &[Value]) -> Result<Reply, String> {
        self.calls.push((function, arguments.to_vec()));
        self.reply.clone()
    }

    fn log(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }

    /// Knows the names without a `Text` in them. The number is that of its letters.
    fn function_number(&mut self, name: &str) -> Option<u32> {
        let known = !name.contains("Text");
        known.then(|| u32::try_from(name.len()).unwrap())
    }

    fn event_number(&mut self, _: &str) -> Option<u32> {
        None
    }

    fn row_number(&mut self, _: &str) -> Option<u32> {
        None
    }

    fn hook_number(&mut self, _: &str) -> Option<u32> {
        None
    }

    fn form_named(&mut self, _: &str) -> Result<FormId, String> {
        Ok(LAMP)
    }

    fn form_name(&mut self, form: FormId) -> Result<String, String> {
        Ok(form.to_string())
    }
}

/// The form of these tests.
const LAMP: FormId = FormId(12);

#[test]
fn a_row_that_reads_gives_its_value_and_one_that_writes_a_ticket() {
    let mut engine = Fake::gives(Reply::Value(Value::Int(7)));
    assert_eq!(mod_data_int(&mut engine, "visits", None), Ok(7));
    assert_eq!(mod_data_int(&mut engine, "mood", Some(LAMP)), Ok(7));
    assert_eq!(example::example_add(&mut engine, 1, 2), Ok(7));
    let (visits, mood) = (Value::from("visits"), Value::from("mood"));
    let numbers = vec![Value::Int(1), Value::Int(2)];
    let calls = [
        (10, vec![visits.clone()]),
        (10, vec![mood.clone(), Value::Form(LAMP)]),
        (10, numbers),
    ];
    assert_eq!(engine.calls, calls);

    let mut engine = Fake::gives(Reply::Ticket(Ticket(3)));
    let kept = set_mod_data_float(&mut engine, "mood", 0.5, Some(LAMP));
    assert_eq!(kept, Ok(Ticket(3)));
    let given = vec![mood, Value::Float(0.5), Value::Form(LAMP)];
    assert_eq!(engine.calls, [(15, given)]);
}

/// A row that gives a form has none to give now and then. That is a value, and no reason.
#[test]
fn a_form_is_a_value_of_its_own_and_so_is_none() {
    assert_eq!(<Option<FormId>>::of(Value::Form(LAMP)), Some(Some(LAMP)));
    assert_eq!(<Option<FormId>>::of(Value::Nothing), Some(None));
    assert_eq!(<Option<FormId>>::of(Value::Int(12)), None);
    assert_eq!(i64::of(Value::Form(LAMP)), None);
    assert_eq!(LAMP.to_string(), "0000000C");
}

/// The functions of the game that work on a form are the ones that a mod is for.
#[test]
fn a_row_that_takes_a_form_has_a_function() {
    let mut engine = Fake::gives(Reply::Value(Value::Float(100.0)));
    assert_eq!(get_radius(&mut engine, Some(LAMP)), Ok(100.0));
    let mut writes = Fake::gives(Reply::Ticket(Ticket(1)));
    assert_eq!(set_radius(&mut writes, 150.0, Some(LAMP)), Ok(Ticket(1)));
    assert_eq!(engine.calls, [(9, vec![Value::Form(LAMP)])]);
    let given = vec![Value::Float(150.0), Value::Form(LAMP)];
    assert_eq!(writes.calls, [(9, given)]);
}

#[test]
fn an_engine_without_the_row_or_with_another_one_is_a_reason_and_no_panic() {
    let mut engine = Fake::gives(Reply::Value(Value::Int(7)));
    let none = "this engine has no `ModDataText`".to_owned();
    assert_eq!(mod_data_text(&mut engine, "words", None), Err(none));
    let other =
        |row| format!("this engine has another `{row}` than the one that the mod was built for");
    let float = mod_data_float(&mut engine, "visits", None);
    assert_eq!(float, Err(other("ModDataFloat")));
    let kept = set_mod_data_int(&mut engine, "visits", 1, None);
    assert_eq!(kept, Err(other("SetModDataInt")));
    engine.reply = Ok(Reply::Ticket(Ticket(3)));
    assert_eq!(
        mod_data_int(&mut engine, "visits", None),
        Err(other("ModDataInt"))
    );
    engine.reply = Err("no".to_owned());
    assert_eq!(
        mod_data_int(&mut engine, "visits", None),
        Err("no".to_owned())
    );
}

#[test]
fn an_argument_cannot_be_left_out_before_another_one() {
    let mut engine = Fake::gives(Reply::Value(Value::Nothing));
    let maybe = [None, Some(Value::Int(1))];
    let why = "an argument of `Row` is left out before another one".to_owned();
    assert_eq!(call(&mut engine, "Row", Vec::new(), &maybe), Err(why));
    assert_eq!(engine.calls, []);
}

/// A row that does both, that nobody sorted or that has no body would only be refused.
#[test]
fn a_row_that_no_mod_can_call_has_no_function() {
    let example = include_str!(concat!(env!("OUT_DIR"), "/example_rows.rs"));
    assert!(example.contains("pub fn example_add("));
    assert!(!example.contains("ExampleClientBeep"));
    let rows = include_str!(concat!(env!("OUT_DIR"), "/rows.rs"));
    assert!(!rows.contains("Example"));
}
