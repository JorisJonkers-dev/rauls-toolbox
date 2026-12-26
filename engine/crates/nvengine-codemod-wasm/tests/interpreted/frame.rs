// SPDX-License-Identifier: GPL-3.0-only

//! Interpreters for the tests, made from the frame of a mod: a mod whose module exports `read` too.

/// The start of the function by which the engine asks for room.
const REALLOC: &str = r#"(func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32)
      (local $at i32)"#;

/// How an interpreter takes its picture. The engine asks for room for a piece, and gets the place where
/// the piece belongs. What `take` gives stands at `TAKEN`.
const MEMORY: &str = r#"(global $place (mut i32) (i32.const 0))
    (global $placing (mut i32) (i32.const 0))
    (func (export "place") (param $pages i32) (param $at i32)
      (local.set $pages (i32.sub (local.get $pages) (memory.size)))
      (if (i32.gt_s (local.get $pages) (i32.const 0)) (then
        (if (i32.lt_s (memory.grow (local.get $pages)) (i32.const 0)) (then (unreachable)))))
      (global.set $place (local.get $at))
      (global.set $placing (i32.const 1)))
    (func (export "lay") (param i32 i32)
      (global.set $placing (i32.const 0)))
    (func (export "take") (result i32)
      (i32.store (i32.const {TAKEN}) (i32.const 0))
      (i32.store offset=4 (i32.const {TAKEN}) (i32.mul (memory.size) (i32.const 65536)))
      (i32.const {TAKEN}))
    (func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32)
      (local $at i32)
      (if (global.get $placing) (then (return (global.get $place))))"#;

/// A place that no program of the tests uses.
const TAKEN: &str = "240";

/// What stands behind the functions of a mod.
const PICTURE: &str = r#"(func $read (param "files" (list (tuple string (list u8)))) (result (result (error string)))
    (canon lift (core func $program "read") (memory $m) (realloc $realloc)))
  (func $take (result (list u8)) (canon lift (core func $memory "take") (memory $m)))
  (func $place (param "pages" u32) (param "at" u32) (canon lift (core func $memory "place")))
  (func $lay (param "piece" (list u8))
    (canon lift (core func $memory "lay") (memory $m) (realloc $realloc)))
  (instance $picture
    (export "read" (func $read)) (export "take" (func $take))
    (export "place" (func $place)) (export "lay" (func $lay)))
  (export "nvengine:interpreter/picture@0.1.0" (instance $picture))
  (instance $guest
"#;

/// Makes the text of a mod into that of an interpreter.
pub fn interpreter(frame: &str) -> String {
    let once = |text: &str, old: &str, new: &str| {
        assert_eq!(text.matches(old).count(), 1, "{old}");
        text.replace(old, new)
    };
    let text = once(frame, REALLOC, &MEMORY.replace("{TAKEN}", TAKEN));
    once(&text, "(instance $guest\n", PICTURE)
}
