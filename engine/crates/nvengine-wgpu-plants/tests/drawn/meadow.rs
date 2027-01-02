// SPDX-License-Identifier: GPL-3.0-only

//! A place with nothing but the plants that a test puts into it.

use std::sync::Arc;
use std::time::Duration;

use bevy::app::App;
use bevy::camera::Exposure;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::world::Mut;
use bevy::image::Image;
use bevy::light::PointLight;
use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::render::RenderApp;
use bevy::render::render_resource::PollType;
use bevy::render::renderer::RenderDevice;
use bevy::transform::components::Transform;
use nvdata_nif::model::{Alpha, Model as ModelFile, ModelPart};
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::{AssetSource, GameFiles, Layers, Loads, Model};
use nvengine_render::place::{
    GrassId, GrassState, LampState, Place, Shared, TreeState, TreesId, TreesState, TuftState,
    WindState,
};
use nvengine_render::{CameraState, CellId, LightState};
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_plants::{Field, PlantsPlugins};
use nvengine_wgpu_seam::SceneCamera;
use nvengine_wgpu_seam::alone::{self, SIDE};

/// The light around, as a white thing shows it in the picture.
pub const AROUND: f32 = 0.8;

/// The models: a white card that is one metre high and half a metre wide, one whose upper half has holes, and one whose
/// file gives normals that point up, as a file of grass usually does to light it softly.
pub const CARD: &str = "Meshes\\Made\\card.NIF";
pub const HOLES: &str = "meshes\\made\\holes.nif";
/// The same card whose file says that its normals point up.
pub const CARD_UP: &str = "Meshes\\Made\\card_up.NIF";
/// The picture of the trees: red on the left, green on the right, and at its lower edge nothing.
pub const TREES: &str = "textures/made/trees.dds";
/// The picture of a crown in red that goes up to the right by one point for each two.
pub const SLOPE: &str = "textures/made/slope.dds";
/// The picture of a tree in red whose middle half is no higher than three eighths of it, while both sides go up to its edge.
pub const CLEFT: &str = "textures/made/cleft.dds";
/// The picture of a tree in red that gets wider from its top down, by one point to each side for each two.
pub const CONE: &str = "textures/made/cone.dds";

pub struct Meadow {
    pub app: App,
    _folder: TempDir,
}

/// The place in a cell.
pub fn cell(number: u32) -> CellId {
    CellId(FormId::from_parts(0, number).unwrap())
}

/// A tuft that stands there as in its file.
pub fn tuft(place: Vec3) -> TuftState {
    TuftState {
        place,
        rotation: Quat::IDENTITY,
        width: 1.0,
        height: 1.0,
        colour: Vec3::ONE,
    }
}

fn card(picture: &str, normal: [f32; 3]) -> Vec<u8> {
    let half = 0.25 * 70.0;
    let part = ModelPart {
        // In a file, z is up and y is to the back.
        positions: vec![
            [-half, 0.0, 0.0],
            [half, 0.0, 0.0],
            [half, 0.0, 70.0],
            [-half, 0.0, 70.0],
        ],
        normals: Some(vec![normal; 4]),
        uv: Some(vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        textures: vec![format!("textures\\made\\{picture}.dds")],
        double_sided: true,
        alpha: Alpha::default(),
        ..ModelPart::default()
    };
    let model = ModelFile {
        parts: vec![part],
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.expect("the model is sound")
}

fn files(folder: &TempDir) -> AssetSource {
    let picture = |pixel: fn(u32, u32) -> u32| {
        masked_file(16, 16, 5, &Layout::ARGB8888, move |level, x, y| {
            pixel(x << level, y << level)
        })
    };
    let folder = ModFolder::new(folder.path().join("Data"))
        .file("meshes/made/card.nif", &card("white", [0.0, -1.0, 0.0]))
        .file("meshes/made/holes.nif", &card("holes", [0.0, -1.0, 0.0]))
        .file("meshes/made/card_up.nif", &card("white", [0.0, 0.0, 1.0]))
        .file("textures/made/white.dds", &picture(|_, _| 0xffff_ffff))
        .file(
            "textures/made/holes.dds",
            &picture(|_, y| if y < 8 { 0x00ff_ffff } else { 0xffff_ffff }),
        )
        .file(
            TREES,
            &picture(|x, y| match (x < 8, y < 14) {
                (_, false) => 0,
                (true, true) => 0xffff_0000,
                (false, true) => 0xff00_ff00,
            }),
        )
        .file(
            SLOPE,
            &picture(|x, y| if y + x / 2 < 8 { 0 } else { 0xffff_0000 }),
        )
        .file(
            CONE,
            &picture(|x, y| {
                let from_middle = if x < 8 { 7 - x } else { x - 8 };
                if from_middle > y / 2 { 0 } else { 0xffff_0000 }
            }),
        )
        .file(
            CLEFT,
            &picture(|x, y| {
                if y < 10 && (4..12).contains(&x) {
                    0
                } else {
                    0xffff_0000
                }
            }),
        );
    AssetSource::mount(&Layers {
        folders: vec![("Made".to_owned(), folder.write())],
        ..Layers::default()
    })
}

impl Meadow {
    /// Nothing grows yet, and there is no wind.
    pub fn new() -> Self {
        Self::build(|_| ())
    }

    /// The same with the effects of the screen, so that a test can switch one of them on.
    pub fn with_screen() -> Self {
        Self::build(|app| {
            app.add_plugins(nvengine_wgpu_screen::ScreenPlugins);
        })
    }

    fn build(after: impl FnOnce(&mut App)) -> Self {
        let folder = TempDir::new("meadow");
        let mut app = alone::app();
        app.add_plugins(PlantsPlugins);
        after(&mut app);
        app.insert_resource(GameFiles(Arc::new(files(&folder))));
        app.finish();
        app.cleanup();
        app.insert_resource(Place {
            light: Some(LightState {
                from: Vec3::Y,
                direct: Vec3::ZERO,
                around: Vec3::splat(AROUND / Exposure::default().exposure()),
            }),
            ..Place::default()
        });
        Self {
            app,
            _folder: folder,
        }
    }

    pub fn place(&mut self) -> Mut<'_, Place> {
        self.app.world_mut().resource_mut::<Place>()
    }

    /// The camera, which is there from the first frame on.
    pub fn camera(&mut self) -> Entity {
        self.app.update();
        let world = self.app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        cameras.single(world).unwrap()
    }

    /// Grass with this model in a cell.
    pub fn grass(&mut self, number: u32, model: &str, tufts: Vec<TuftState>) {
        let kind = FormId::from_parts(0, 1).unwrap();
        let id = GrassId {
            cell: cell(number),
            kind,
        };
        let state = GrassState {
            model: model.into(),
            period: 2.0,
            tufts: Shared(tufts.into()),
        };
        self.place().grasses.insert(id, state);
    }

    /// A tree 4 metres wide and high, 8 metres ahead, with this part of the picture.
    pub fn tree(&mut self, part: Rect) {
        self.tree_with(TREES, 1.0, part, 0.0);
    }

    /// A tree with this picture, so many times as bright, and so far to the right. Where it stands says how it is turned.
    pub fn tree_with(&mut self, picture: &str, bright: f32, part: Rect, right: f32) {
        let tree = TreeState {
            place: Vec3::new(right, -2.0, -8.0),
            size: Vec2::splat(4.0),
            part,
        };
        let state = TreesState {
            picture: picture.into(),
            bright,
            trees: Shared(vec![tree].into()),
        };
        let id = TreesId {
            cell: cell(1),
            kind: FormId::from_parts(0, 2).unwrap(),
        };
        self.place().trees.insert(id, state);
    }

    /// A white lamp that reaches 20 metres, as the backend hands one over: the exponent is where Bevy has its size.
    pub fn lamp(&mut self, place: Vec3) {
        let lamp = PointLight {
            intensity: LampState::WHITE * 4.0 * std::f32::consts::PI,
            range: 20.0,
            radius: 1.0,
            ..PointLight::default()
        };
        let place = Transform::from_translation(place);
        self.app.world_mut().spawn((lamp, place));
    }

    /// The wind of the weather, at this moment.
    pub fn blow(&mut self, direction: Vec2, strength: f32, time: Duration) {
        let mut place = self.place();
        place.wind = Some(WindState {
            direction,
            strength,
        });
        place.time = time;
    }

    pub fn set(&mut self, name: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
    }

    /// What is seen from there, looking to the north, when everything has grown.
    pub fn picture(&mut self, from: Vec3) -> Vec<[u8; 4]> {
        self.app.world_mut().resource_mut::<CameraState>().place = from;
        loop {
            self.frame();
            let world = self.app.world();
            let files = world.resource::<Loads<Model>>().pending()
                + world.resource::<Loads<Image>>().pending();
            if files == 0 && world.resource::<Field>().is_settled() {
                break;
            }
            std::thread::yield_now();
        }
        // What was laid in the last frame is seen from the next one on.
        self.frame();
        alone::picture(&mut self.app)
    }

    /// One frame, and the graphics card is done with it when this returns. The card works out how far away the lamps are, and Bevy sets
    /// up their light with that two frames later. With a driver that is behind, a new lamp has no light in the picture.
    fn frame(&mut self) {
        self.app.update();
        let device = self
            .app
            .sub_app(RenderApp)
            .world()
            .resource::<RenderDevice>();
        device.poll(PollType::wait_indefinitely()).unwrap();
    }
}

/// The pixel in this column and this row.
pub fn at(picture: &[[u8; 4]], column: u32, row: u32) -> [u8; 3] {
    let [red, green, blue, _] = picture[(row * SIDE + column) as usize];
    [red, green, blue]
}

/// Where something is seen: the first and the last column, and the first and the last row.
pub fn seen(picture: &[[u8; 4]]) -> Option<([u32; 2], [u32; 2])> {
    let is_seen = |(_, pixel): &(u32, &[u8; 4])| pixel[..3] != [0, 0, 0];
    let there: Vec<[u32; 2]> = (0..)
        .zip(picture)
        .filter(is_seen)
        .map(|(n, _)| [n % SIDE, n / SIDE])
        .collect();
    let ends = |axis: usize| {
        let along = there.iter().map(|at| at[axis]);
        Some([along.clone().min()?, along.max()?])
    };
    Some((ends(0)?, ends(1)?))
}
