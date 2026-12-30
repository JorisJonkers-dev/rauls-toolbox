// SPDX-License-Identifier: GPL-3.0-only

//! A launch plan starts a game through the same function as the made-up village.
//!
//! It joins `nvplay-contract` and the plugin files of `nvengine-loop` with [`nvengine_app::play`]. The plugins on the disk are
//! made up; that an original game starts this way too is shown where its files are, by the tests of `nvdev-systest`.

#[path = "../examples/first_walk/hands.rs"]
#[expect(dead_code, reason = "this test only walks a little")]
mod hands;
#[path = "../examples/first_walk/walk.rs"]
#[expect(dead_code, reason = "this test only walks a little")]
mod walk;

use std::io::Read as _;

use bevy::math::Vec3;
use nvdata_testkit::TempDir;
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvengine_actors::MOUSE_SPEED;
use nvengine_app::{Enters, Play};
use nvengine_assets::AssetSource;
use nvengine_loop::PluginFilesError;
use nvengine_render::DefaultGround;
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::village::{TESSA, VISITOR};
use nvengine_testkit::places::{Hills, Place, Village};
use nvengine_ui::{Colour, Game};
use nvengine_ui_bevy::{ColoursOfTheGame, FontsOfTheGame};
use nvengine_world::axes::to_plugin;
use nvplay_contract::plan::LaunchPlan;
use nvsim_testkit::id;

use hands::Hands;

#[test]
fn a_launch_plan_starts_a_game() {
    let folder = TempDir::new("walk-plan");
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let plugins = MadeUpWorld::of(&[&Hills, &Village]).plugins();
    for plugin in plugins.order().iter() {
        let mut bytes = Vec::new();
        let mut file = plugins.open(plugin).unwrap();
        file.read_to_end(&mut bytes).unwrap();
        std::fs::write(path(plugin.as_str()), bytes).unwrap();
    }
    let speed = MOUSE_SPEED.name().to_owned();
    for (name, text) in [("weak.bsa", "weak"), ("strong.bsa", "strong")] {
        let archive = BsaBuilder::new().file("textures\\sign.dds", text.as_bytes());
        std::fs::write(path(name), archive.build()).unwrap();
    }
    let said = "[Interface]\nuHUDColor=1086390271\n\
                [Fonts]\nsFontFile_3=Textures\\Fonts\\Made_Up.fnt\n\
                [Landscape]\nSDefaultLandDiffuseTexture=made.dds\nSDefaultLandNormalTexture=made_n.dds\n";
    std::fs::write(path("made up.ini"), said).unwrap();
    let plan = LaunchPlan {
        archives: vec![path("weak.bsa"), path("strong.bsa")],
        data_folders: vec![folder.path().to_string_lossy().into_owned()],
        plugins: vec![MadeUpWorld::PLUGIN.to_owned()],
        // Whatever a settings file says or lacks, the game starts.
        inis: vec![path("made up.ini"), path("nowhere.ini")],
        saves_folder: path("saves"),
        overwrite_folder: path("overwrite"),
        setting_overrides: [(speed, SettingValue::Integer(59))].into(),
        ..LaunchPlan::default()
    };
    let gate = Village::gate();
    let enters = Enters {
        base: id(0, VISITOR),
        space: Village.space(),
        at: to_plugin(gate.feet),
        around: gate.look.around(),
    };
    let missing = LaunchPlan {
        plugins: vec!["Nowhere.esm".to_owned()],
        ..plan.clone()
    };
    let error = Play::of_plan(&missing.sealed(), enters).unwrap_err();
    assert!(matches!(error, PluginFilesError::Missing(_)), "{error}");

    let village = Play::of_plan(&plan.sealed(), enters).unwrap();
    assert_eq!(village.game, Game::NewVegas);
    // The plan has the weakest archive first, for what is drawn as for what is simulated.
    let sign = AssetSource::mount(&village.files).open("textures/sign.dds");
    assert_eq!(sign.unwrap(), b"strong");
    let mut hands = Hands::on(village, None);
    let settings = hands.app.world().resource::<Settings>();
    assert_eq!(settings.get(MOUSE_SPEED), 59);
    // The menus have the colour and the fonts that the settings files of the game say.
    let colours = hands.app.world().resource::<ColoursOfTheGame>();
    let main = colours.0.map(|palette| palette.main);
    assert_eq!(main, Some(Colour::solid(0x40_C0_FF)));
    let fonts = hands.app.world().resource::<FontsOfTheGame>();
    let third = fonts.0.iter().find(|(number, _)| *number == 3);
    assert_eq!(third, Some((3, "Textures/Fonts/Made_Up.fnt")));
    // So has the ground that has no texture of its own.
    let DefaultGround(ground) = hands.app.world().resource();
    let ground = ground.as_ref().unwrap();
    assert_eq!(&*ground.colours, "textures\\landscape\\made.dds");
    let directions = ground.directions.as_ref().unwrap();
    assert_eq!(&*directions.file, "textures\\landscape\\made_n.dds");
    walk::begins(&mut hands, "new-game");
    assert!(hands.feet().distance(gate.feet) < 0.1);
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    walk::speaks_to(&mut hands, TESSA);
    walk::listens(&mut hands);
}
