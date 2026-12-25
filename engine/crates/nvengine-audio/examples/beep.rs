// SPDX-License-Identifier: GPL-3.0-only

//! Plays a quiet tone on the sound device of the machine, which goes from the left to the right in
//! two seconds. It needs the feature `device`:
//!
//! ```text
//! cargo run -p nvengine-audio --features device --example beep
//! ```

use std::f32::consts::TAU;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use bevy::app::App;
use bevy::math::Vec3;
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_audio::{AudioPlugins, Ear, Group, Place, SoundRequest, Sounds, Speaker};
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_world::WorldPlugins;

const RATE: u32 = 44_100;

/// A second of a tone with 441 waves, as a WAV file with one channel.
fn tone() -> Vec<u8> {
    let mut file = b"RIFF".to_vec();
    file.extend((RATE * 2 + 36).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    file.extend(RATE.to_le_bytes());
    file.extend((RATE * 2).to_le_bytes());
    file.extend(b"\x02\0\x10\0data");
    file.extend((RATE * 2).to_le_bytes());
    for at in 0..RATE {
        let wave = f32::from(u8::try_from(at % 100).expect("it is below 100")) / 100.0;
        #[allow(clippy::cast_possible_truncation, reason = "it is far below the limit")]
        let sample = ((wave * TAU).sin() * 16_000.0) as i16;
        file.extend(sample.to_le_bytes());
    }
    file
}

fn main() {
    let dir = TempDir::new("audio-beep");
    let folder = ModFolder::new(dir.path().join("Made up")).file("sound/tone.wav", &tone());
    let source = AssetSource::mount(&Layers {
        folders: vec![("Made up".to_owned(), folder.write())],
        ..Layers::default()
    });
    let mut app = App::new();
    app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins))
        .add_plugins((AssetPlugins, AudioPlugins))
        .insert_resource(GameFiles(Arc::new(source)));
    app.update();
    if !app.world().resource::<Speaker>().is_on() {
        println!("There is no sound device, so nothing is heard.");
        return;
    }
    let tone = SoundRequest {
        loudness: 0.05,
        place: Place::At(Vec3::ZERO),
        repeats: true,
        ..SoundRequest::new("sound/tone.wav", Group::Effects)
    };
    let id = app.world_mut().resource_mut::<Sounds>().play(tone);
    let begun = Instant::now();
    while begun.elapsed() < Duration::from_secs(2) {
        let way = begun.elapsed().as_secs_f32() - 1.0;
        app.world_mut().resource_mut::<Ear>().place = Vec3::new(-way, 0.0, 0.2);
        app.update();
        thread::sleep(Duration::from_millis(16));
    }
    let on = app.world().resource::<Sounds>().is_on(id);
    println!("The tone was played: {on}");
}
