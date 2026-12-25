// SPDX-License-Identifier: GPL-3.0-only

//! The layout of the sound record against the public page on it, <https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html>:
//! claims C1 to C6 of `specs/records/sound.md`. The bytes are made up, and every number stands at the place that the page
//! gives its field.

use nvdata_records::decode::decode_type;
use nvdata_records::{Game, Schema, Value};
use nvdata_testkit::{covers, ids};

fn schema() -> Schema {
    Schema::builtin(Game::FalloutNewVegas).expect("the shipped layouts load")
}

fn read(schema: &Schema, sub: [u8; 4], bytes: &[u8]) -> Value {
    let layout = schema.lookup(*b"SOUN", sub).expect("there is a layout");
    let (value, used) = decode_type(schema, &layout.ty, bytes, None).expect("the bytes fit");
    assert_eq!(used, bytes.len(), "the layout is as long as on the page");
    value
}

/// The first twelve bytes, which the two subrecords share.
fn shared() -> Vec<u8> {
    let mut bytes = vec![7, 200, 0xF6, 0];
    bytes.extend(0x1171_u32.to_le_bytes());
    bytes.extend((-250_i16).to_le_bytes());
    bytes.extend([21, 9]);
    bytes
}

fn check_shared(value: &Value) {
    let is = |field: &str, expected: Value| {
        assert_eq!(value.field(field), Some(&expected), "{field}");
    };
    is("min_attenuation_distance", Value::Unsigned(7));
    is("max_attenuation_distance", Value::Unsigned(200));
    is("frequency_adjustment_percent", Value::Signed(-10));
    is("static_attenuation_cdb", Value::Signed(-250));
    is("stop_time", Value::Unsigned(21));
    is("start_time", Value::Unsigned(9));
    let Some(Value::Flags {
        set, unknown_bits, ..
    }) = value.field("flags")
    else {
        panic!("the flags are flags");
    };
    let names = [
        "Random Frequency Shift",
        "Loop",
        "Menu Sound",
        "2D",
        "Dialogue Sound",
        "Mute When Submerged",
    ];
    assert_eq!((&**set, *unknown_bits), (&names.map(String::from)[..], 0));
}

fn curve() -> Vec<u8> {
    [100_i16, 60, 30, 10, -1].map(i16::to_le_bytes).concat()
}

fn is_curve(value: Option<&Value>) {
    let points = [100, 60, 30, 10, -1].map(Value::Signed);
    assert_eq!(value, Some(&Value::Array(points.to_vec())));
}

#[test]
fn the_fields_of_a_sound_are_where_the_public_page_has_them() {
    covers(&[ids::formats::record_layouts::BUILTIN_LAYOUTS]);
    let schema = schema();
    let mut bytes = shared();
    bytes.extend(curve());
    bytes.extend((-3_i16).to_le_bytes());
    bytes.extend(70_000_i32.to_le_bytes());
    // The page does not know what the last eight bytes are, and only xEdit names them.
    bytes.extend([0; 8]);
    let value = read(&schema, *b"SNDD", &bytes);
    check_shared(&value);
    is_curve(value.field("attenuation_curve"));
    let reverb = value.field("reverb_attenuation_control");
    assert_eq!(reverb, Some(&Value::Signed(-3)));
    assert_eq!(value.field("priority"), Some(&Value::Signed(70_000)));
}

#[test]
fn the_older_sound_has_the_same_fields_in_four_subrecords() {
    let schema = schema();
    check_shared(&read(&schema, *b"SNDX", &shared()));
    is_curve(Some(&read(&schema, *b"ANAM", &curve())));
    let reverb = read(&schema, *b"GNAM", &(-3_i16).to_le_bytes());
    assert_eq!(reverb, Value::Signed(-3));
    let priority = read(&schema, *b"HNAM", &70_000_i32.to_le_bytes());
    assert_eq!(priority, Value::Signed(70_000));
    let file = read(&schema, *b"FNAM", b"made\\up.wav\0");
    assert_eq!(file, Value::Text("made\\up.wav".to_owned()));
}
