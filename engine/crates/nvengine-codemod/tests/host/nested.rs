// SPDX-License-Identifier: GPL-3.0-only

//! Mods that call each other's functions.

use nvengine_codemod::{Cost, News, Usage};
use nvsim_script::Value;

use crate::made_up::{Files, Running, asks_for_all, id, manifest, notes, rows};
use crate::runtime::UNITS;

fn needs(other: &str) -> String {
    format!("[depends]\n{other} = \"1.0\"\n")
}

/// Two mods, of which `user` calls the function of `library` with these programs, and what they saw.
fn call(user: (String, &str), library: (String, &str)) -> (Result<Value, String>, Vec<String>) {
    let profile: [Files<'_>; 2] = [
        (library.0, library.1.as_bytes()),
        (user.0, user.1.as_bytes()),
    ];
    let mut running = Running::new(&profile);
    let value = running.function("user:Half", 5.0);
    (value.map_err(|error| error.to_string()), running.saw())
}

#[test]
fn a_mod_calls_a_function_of_one_that_it_needs_and_pays_for_it() {
    let mut running = Running::new(&[
        (
            asks_for_all("library", ""),
            b"[Half]\nwork 2\nhold 60\ncall CountOf 1\ngive 2.5",
        ),
        (
            asks_for_all("user", &needs("library")),
            b"[Half]\nhold 60\ncall library:Half input\ngive last",
        ),
    ]);
    assert_eq!(running.function("user:Half", 5.0), Ok(Value::Float(2.5)));
    let spent = |name: &str| UNITS.usage(running.host.get(&id(name)).unwrap().spent());
    let usage = Usage {
        // Each mod has its own memory, and the steps add up.
        cost: Cost {
            steps: 3 + 6,
            memory_bytes: 60,
        },
        commands: 0,
        calls: 2,
    };
    assert_eq!((spent("user"), spent("library")), (usage, Usage::default()));
}

#[test]
fn a_function_of_another_mod_has_only_what_is_left_and_takes_its_caller_along() {
    let mut running = Running::new(&[
        (asks_for_all("library", ""), b"[Half]\nwork 5\ngive 2.5"),
        (
            asks_for_all("user", &needs("library")),
            b"[Half]\nwork 3\ncall library:Half input\ngive 1.0",
        ),
    ]);
    // The user took five steps, and five are left. The library needs six.
    assert_eq!(running.function("user:Half", 5.0), Ok(Value::Float(0.0)));
    let turn = running.deliver(&News::default());
    let over = "the mod went over its budget: it did more than";
    let words = [
        format!("[library] library:Half: {over} 5 steps of work"),
        format!("[user] user:Half: {over} 10 steps of work"),
    ];
    assert_eq!(notes(&turn), words);
}

#[test]
fn a_function_of_another_mod_only_reads() {
    let (value, saw) = call(
        (
            asks_for_all("user", &needs("library")),
            "[Half]\ncall library:Half input\ncall SetCount 1 1\ngive last",
        ),
        (
            asks_for_all("library", ""),
            "[Half]\ncall SetCount 1 1\ngive 2.5",
        ),
    );
    assert_eq!(value, Ok(Value::Float(2.5)));
    assert_eq!(
        saw,
        [
            "library: refused: a function that changes something cannot run here",
            "user: library:Half = Float(2.5)",
            // The one that called may still write.
            "user: SetCount = ticket 1",
        ]
    );
}

/// What a function gives can hold everything that its mod read or was told in this tick, also when
/// the function itself reads nothing.
#[test]
fn a_mod_borrows_no_permission_from_the_one_it_calls() {
    let function = "[[function]]\nname = \"Half\"\nsummary = \"\"\nreturns = \"float\"\n\
                    params = [{ name = \"of\", type = \"float\" }]\n";
    let user = |permissions: &str| {
        let needs = needs("library");
        let more = format!("permissions = [{permissions}]\n{function}{needs}");
        let program = "[Half]\ncall library:Half input\ngive 1.0";
        let library = (asks_for_all("library", ""), "[Half]\ngive 2.5");
        call((manifest("user", &more), program), library).1
    };
    // The library reads the world, and answers a hook that needs the permission to change it.
    let refused = |permission| format!("user: refused: the permission `{permission}` is missing");
    assert_eq!(user("\"world.write\""), [refused("world.read")]);
    assert_eq!(user("\"world.read\""), [refused("world.write")]);
    // It writes to the log too, which tells nobody anything.
    let both = user("\"world.read\", \"world.write\"");
    assert_eq!(both, ["user: library:Half = Float(2.5)"]);
}

/// The one in the middle can hand on what it was given.
#[test]
fn a_chain_of_mods_borrows_no_permission_either() {
    let function = "[[function]]\nname = \"Half\"\nsummary = \"\"\nreturns = \"float\"\n\
                    params = [{ name = \"of\", type = \"float\" }]\n";
    let more = |permissions: &str, other: &str| {
        let needs = needs(other);
        format!("permissions = [{permissions}]\n{function}{needs}")
    };
    let middle = more("\"world.read\", \"world.write\"", "hooked");
    let mut running = Running::new(&[
        (asks_for_all("hooked", ""), b""),
        (manifest("middle", &middle), b"[Half]\ngive 2.5"),
        (
            manifest("user", &more("\"world.read\"", "middle")),
            b"[Half]\ncall middle:Half input\ngive 1.0",
        ),
    ]);
    running.function("user:Half", 5.0).unwrap();
    let refused = "user: refused: the permission `world.write` is missing";
    assert_eq!(running.saw(), [refused]);
}

#[test]
fn a_mod_reaches_only_functions_of_mods_that_it_needs() {
    // The rows of the engine come first, then those of the mods in their order.
    let of_library = rows().len();
    let program = format!(
        "[Half]\ncall #{of_library} 1.0\ncall library:Half 1.0\ncall user:Half 1.0\ngive 1.0"
    );
    let (_, saw) = call(
        (asks_for_all("user", ""), &program),
        (asks_for_all("library", ""), "[Half]\nfail"),
    );
    assert_eq!(
        saw,
        [
            "user: refused: no code mod can call this function",
            "user: refused: no function `number 4294967295`",
            "user: refused: the mod of this function is running already",
        ]
    );
}

#[test]
fn functions_stand_inside_each_other_only_so_often() {
    let mut running = Running::new(&[
        (asks_for_all("a", ""), b"[Half]\ngive 1.0"),
        (
            asks_for_all("b", &needs("a")),
            b"[Half]\ncall a:Half 1.0\ngive 2.0",
        ),
        (
            asks_for_all("c", &needs("b")),
            b"[Half]\ncall b:Half 1.0\ngive last",
        ),
    ]);
    assert_eq!(running.function("c:Half", 1.0), Ok(Value::Float(2.0)));
    assert_eq!(
        running.saw()[0],
        "b: refused: too many functions of mods call each other"
    );
    // From its own start the second one is still allowed.
    assert_eq!(running.function("b:Half", 1.0), Ok(Value::Float(2.0)));
    assert_eq!(running.saw(), ["b: a:Half = Float(1.0)"]);
}
