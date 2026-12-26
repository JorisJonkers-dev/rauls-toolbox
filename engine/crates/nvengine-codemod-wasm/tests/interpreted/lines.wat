;; SPDX-License-Identifier: GPL-3.0-only
;;
;; An interpreter for the lines of the suite. A mod is two files. The first one has a table of five
;; places, where the lines for each occasion start, and behind it the lines: 40 bytes for each, which
;; are the turns of the loop that takes time, the number of what it does, four numbers and one of 64
;; bits. The second file has the texts. `lines.rs` writes both.
(global $function (mut i32) (i32.const 0))
(global $called (mut i32) (i32.const 0))
(global $old (mut i32) (i32.const 0))
(global $count (mut i32) (i32.const 0))
(func $run (param $occasion i32)
  (local $at i32) (local $does i32) (local $a i32) (local $b i32) (local $c i32) (local $d i32)
  (local.set $at (i32.load (i32.add (i32.const {LINES}) (i32.mul (local.get $occasion) (i32.const 4)))))
  (loop $line
    (local.set $does (i32.load offset=8 (local.get $at)))
    (local.set $a (i32.load offset=12 (local.get $at)))
    (local.set $b (i32.load offset=16 (local.get $at)))
    (local.set $c (i32.load offset=20 (local.get $at)))
    (local.set $d (i32.load offset=24 (local.get $at)))
    (if (i64.gt_s (i64.load (local.get $at)) (i64.const 0)) (then
      (call $take-time (i64.load (local.get $at)))))
    (if (i32.eqz (local.get $does)) (then (return)))
    (if (i32.eq (local.get $does) (i32.const 2)) (then (drop (memory.grow (local.get $a)))))
    (if (i32.eq (local.get $does) (i32.const 3)) (then (unreachable)))
    (if (i32.eq (local.get $does) (i32.const 4)) (then
      (i32.store8 (local.get $a) (local.get $b))
      (i64.store offset=8 (local.get $a) (i64.load offset=32 (local.get $at)))))
    (if (i32.eq (local.get $does) (i32.const 5)) (then
      (call $copy (local.get $a) (local.get $b))))
    (if (i32.eq (local.get $does) (i32.const 6)) (then
      (call $log (local.get $a) (local.get $b) (i32.const {REPLY}))))
    (if (i32.eq (local.get $does) (i32.const 7)) (then
      (if (i32.eqz (local.get $b)) (then
        (local.set $a (i32.load offset=8 (i32.const {LAST})))
        (local.set $b (i32.load offset=12 (i32.const {LAST})))))
      (call $form-named (local.get $a) (local.get $b) (i32.const {REPLY}))
      (if (i32.eqz (i32.load8_u (i32.const {REPLY}))) (then
        (i32.store8 (i32.const {LAST}) (i32.const 4))
        (i64.store offset=8 (i32.const {LAST}) (i64.load offset=8 (i32.const {REPLY})))))))
    (if (i32.eq (local.get $does) (i32.const 8)) (then
      (call $form-name (i64.load offset=8 (i32.const {ARGS})) (i32.const {REPLY}))
      (if (i32.eqz (i32.load8_u (i32.const {REPLY}))) (then
        (i32.store8 (i32.const {LAST}) (i32.const 3))
        (i64.store offset=8 (i32.const {LAST}) (i64.load offset=4 align=4 (i32.const {REPLY})))))))
    (if (i32.eq (local.get $does) (i32.const 9)) (then
      (call $remember (local.get $a) (local.get $b))))
    (if (i32.eq (local.get $does) (i32.const 10)) (then
      (global.set $function (call $number (local.get $a) (local.get $b)))))
    (if (i32.eq (local.get $does) (i32.const 11)) (then
      (global.set $function (local.get $a))))
    (if (i32.eq (local.get $does) (i32.const 12)) (then
      (call $call-row (global.get $function) (local.get $a))))
    (if (i32.eq (local.get $does) (i32.const 13)) (then
      (call $take (global.get $old) (global.get $count)
        (local.get $a) (local.get $b) (local.get $c) (local.get $d))))
    (if (i32.eq (local.get $does) (i32.const 14)) (then
      (call $give-new (local.get $a) (local.get $b) (local.get $c) (local.get $d) (i32.const {ARGS}))))
    ;; The lines of a function, which are so many, only run when it is the one that was called.
    (if (i32.eq (local.get $does) (i32.const 15)) (then
      (if (i32.ne (call $number (local.get $a) (local.get $b)) (global.get $called)) (then
        (local.set $at (i32.add (local.get $at) (i32.mul (local.get $c) (i32.const 40))))))))
    (if (i32.eq (local.get $does) (i32.const 16)) (then
      (i32.store8 (i32.const {RESULT}) (i32.const 1))
      (i32.store offset=4 (i32.const {RESULT}) (local.get $a))
      (i32.store offset=8 (i32.const {RESULT}) (local.get $b))))
    (local.set $at (i32.add (local.get $at) (i32.const 40)))
    (br $line)))
(func $nothing-yet
  (i32.store8 (i32.const {RESULT}) (i32.const 0))
  (i32.store8 (i32.const {LAST}) (i32.const 0)))
(func (export "read") (param $files i32) (param i32) (result i32)
  (memory.copy (i32.const {LINES})
    (i32.load offset=8 (local.get $files)) (i32.load offset=12 (local.get $files)))
  (memory.copy (i32.const {TEXTS})
    (i32.load offset=24 (local.get $files)) (i32.load offset=28 (local.get $files)))
  (call $nothing-yet)
  (call $run (i32.const 4))
  (i32.const {RESULT}))
(func (export "on-events") (param i64 i32 i32 i32 i32 i32 i32 i32 i32)
  (call $nothing-yet)
  (call $run (i32.const 0)))
(func (export "on-hook") (param i32) (param $case i32) (param $bits i64) (param $more i32) (result i32)
  (call $nothing-yet)
  (i32.store8 (i32.const {INPUT}) (local.get $case))
  (i64.store offset=8 (i32.const {INPUT})
    (i64.or (local.get $bits) (i64.shl (i64.extend_i32_u (local.get $more)) (i64.const 32))))
  (call $run (i32.const 1))
  (i32.const {RESULT}))
(func (export "call-function") (param $which i32) (param $args i32) (param $count i32) (result i32)
  (call $nothing-yet)
  (i32.store8 (i32.const {INPUT}) (i32.const 0))
  (if (local.get $count) (then (call $copy (i32.const {INPUT}) (local.get $args))))
  (global.set $called (local.get $which))
  (call $run (i32.const 2))
  (i32.const {RESULT}))
(func (export "migrate") (param i32) (param $kept i32) (param $many i32) (result i32)
  (call $nothing-yet)
  (global.set $new (i32.const 0))
  (global.set $old (local.get $kept))
  (global.set $count (local.get $many))
  (call $run (i32.const 3))
  (i32.store (i32.const {GIVEN}) (i32.const {NEW}))
  (i32.store offset=4 (i32.const {GIVEN}) (global.get $new))
  (i32.const {GIVEN}))
