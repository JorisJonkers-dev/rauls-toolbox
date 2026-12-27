// SPDX-License-Identifier: GPL-3.0-only

//! Writes pictures of what turns on the loading screen, beside each other and at several moments, for whoever draws one.
//!
//! Run it in `engine/`: `cargo run -p nvengine-ui-bevy --example spinners -- <folder> <look> <how high in pixels> <word>…`. The
//! look is `new-vegas` or `fallout-3`, and the words are those of the setting; without any there are all of them.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::IsDefaultUiCamera;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::screens::loading::spinner::Spinner;
use nvengine_ui::{
    Arrangement, Asked, Colour, Decor, Drawn, Faces, Paint, Placed, PlayerId, Rect, Tint,
};
use nvengine_ui_bevy::{LOOK, Menus, Playing, UiPlugins, open_pause};

/// When a picture is taken, in seconds, and how much is loaded then.
const MOMENTS: [(f32, f32); 6] = [
    (0.7, 0.1),
    (1.6, 0.3),
    (2.5, 0.5),
    (3.4, 0.7),
    (4.6, 0.85),
    (5.4, 1.0),
];
const PICTURES: f32 = 60.0;

/// So many of them beside each other on something dark.
#[derive(Debug)]
struct Sheet {
    size: [f32; 2],
    high: f32,
    all: Vec<Spinner>,
    share: f32,
}

impl Sheet {
    fn new(all: Vec<Spinner>, high: f32) -> Self {
        let wide: f32 = all.iter().map(|one| one.shape() * high + 0.15 * high).sum();
        Self {
            size: [(wide + 0.15 * high).ceil(), (1.3 * high).ceil()],
            high,
            all,
            share: 0.0,
        }
    }
}

impl Faces for Sheet {
    fn arrange(&self, _: &Asked<'_>) -> Option<Arrangement> {
        let mut all = Arrangement {
            units: self.size,
            ..Arrangement::default()
        };
        let whole = Rect {
            left: 0.0,
            top: 0.0,
            width: self.size[0],
            height: self.size[1],
        };
        let dark = Paint::new(Tint::Own(Colour::solid(0x24_1C_14)), 100);
        all.decor.push(Decor::below(whole, Drawn::Fill(dark)));
        all.placed
            .insert("all".into(), Placed::shown_by_decor(whole));
        let mut left = 0.15 * self.high;
        for spinner in &self.all {
            let rect = Rect {
                left,
                top: 0.15 * self.high,
                width: spinner.shape() * self.high,
                height: self.high,
            };
            left = rect.right() + 0.15 * self.high;
            all.decor
                .push(Decor::among(rect, Drawn::Spinner(*spinner, self.share)));
        }
        Some(all)
    }
}

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let (Some(folder), Some(look), Some(high)) = (words.next(), words.next(), words.next()) else {
        eprintln!("spinners <folder> <look> <how high in pixels> <word>…");
        return ExitCode::FAILURE;
    };
    let high: u16 = high.parse().expect("the height is a number");
    let words: Vec<String> = words.collect();
    let all = Spinner::ALL.into_iter();
    let all = all.filter(|(word, _)| words.is_empty() || words.iter().any(|one| one == word));
    let all: Vec<Spinner> = all.map(|(_, spinner)| spinner).collect();
    println!("Drawing with {}.", adapter().expect("a graphics driver"));
    let sheet = Sheet::new(all.clone(), f32::from(high));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is the size of a picture"
    )]
    let [width, height] = sheet.size.map(|length| length as u32);
    let mut app = App::new();
    app.add_plugins((EnginePlugins, AssetPlugins))
        .add_plugins(WgpuPlugins(Target::Memory { width, height }))
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / PICTURES,
        )));
    app.world_mut()
        .resource_mut::<Settings>()
        .set(LOOK.name(), SettingValue::Text(look.clone()))
        .expect("it is a look");
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world()).expect("there is one camera");
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    let playing = app.world().resource::<Playing>().clone();
    // The shaders are made beside the frames, and only then the time begins.
    for _ in 0..2 {
        put(&mut app, &all, high, 0.0);
        open_pause(&mut app.world_mut().resource_mut::<Menus>(), &playing);
        for _ in 0..60 {
            app.update();
            std::thread::sleep(Duration::from_millis(10));
        }
        let menus = &mut app.world_mut().resource_mut::<Menus>().0;
        menus.back();
        app.update();
        app.update();
    }
    put(&mut app, &all, high, 0.0);
    open_pause(&mut app.world_mut().resource_mut::<Menus>(), &playing);
    let mut now = 0.0;
    for (number, (moment, share)) in MOMENTS.into_iter().enumerate() {
        put(&mut app, &all, high, share);
        while now < moment {
            app.update();
            now += 1.0 / PICTURES;
        }
        let file = Path::new(&folder).join(format!("spinners-{look}-{high}-{number}.ppm"));
        save(&mut app, [width, height], &file).expect("the picture can be written");
    }
    ExitCode::SUCCESS
}

fn put(app: &mut App, all: &[Spinner], high: u16, share: f32) {
    let sheet = Sheet {
        share,
        ..Sheet::new(all.to_vec(), f32::from(high))
    };
    let mut menus = app.world_mut().resource_mut::<Menus>();
    menus.0.use_faces(Arc::new(sheet));
}

fn save(app: &mut App, [width, height]: [u32; 2], path: &Path) -> std::io::Result<()> {
    let picture = Picture::of(app);
    let mut file = format!("P6 {width} {height} 255\n").into_bytes();
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.extend([red, green, blue]);
    }
    std::fs::File::create(path)?.write_all(&file)
}
