// SPDX-License-Identifier: GPL-3.0-only

//! Loads what the pause needs while the player sees a loading screen.
//!
//! With the menu files of a game the pause has some dozen pictures. Without this they are read, and their bytes go to the card,
//! in the moment in which the player opens it for the first time. Its letters are drawn then too, in a picture of their own for
//! each font and size, so they are written once where nobody sees them.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeSet;
use std::sync::Arc;

use bevy::asset::Handle;
use bevy::camera::visibility::Visibility;
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Res, ResMut, SystemParam};
use bevy::image::Image;
use bevy::ui::{Node, PositionType};
use nvengine_assets::{AssetLoader, TextureKind};
use nvengine_ui::screens::pause;
use nvengine_ui::tiles::FileMenus;
use nvengine_ui::{Owner, Places, Shown, Source, Theme, UiHost, UiRenderer, UiRequest};

use crate::art::{Shows, What};
use crate::draw::{Drawing, text};
use crate::engine_menus::{self, Playing};
use crate::free::Fonts;
use crate::letters::Written;
use crate::loading::LoadingScreen;
use crate::menus::{Menus, ThemeOfMenus};
use crate::pieces::{Words, pieces};

/// The pictures of the pause. They stay for as long as the player plays with these files.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Kept {
    /// The menus that they are of, and the size of the screen: a menu can have others on another one.
    of: Option<(Arc<FileMenus>, [f32; 2])>,
    images: Vec<Handle<Image>>,
    /// Its texts, for as long as the loading screen is there. Bevy keeps the letters that it drew for them.
    texts: Option<Entity>,
}

impl Kept {
    /// Whether nothing is to be done for these menus on this screen.
    fn is_of(&self, menus: &Arc<FileMenus>, screen: [f32; 2]) -> bool {
        self.of.as_ref().is_some_and(|(known, size)| {
            Arc::ptr_eq(known, menus) && size.map(f32::to_bits) == screen.map(f32::to_bits)
        })
    }
}

/// Draws nothing, and writes down which files of the game a menu shows and what is written in it.
struct Asks {
    screen: [f32; 2],
    files: BTreeSet<String>,
    texts: Vec<Words>,
    /// The texts in letters of the game. Their letters are parts of a picture that has them all.
    written: Vec<Written>,
}

impl UiRenderer for Asks {
    fn screen(&self) -> Option<[f32; 2]> {
        Some(self.screen)
    }

    fn draw(&mut self, shown: Option<&Shown<'_>>, theme: &Theme) {
        let pieces = shown.map(|shown| pieces(shown, theme, self.screen));
        for piece in pieces.into_iter().flatten() {
            self.texts.extend(piece.words);
            self.written.extend(piece.written);
            if let Some(Shows {
                what: What::File(Source::Game(file)),
                ..
            }) = piece.shows
            {
                self.files.insert(file);
            }
        }
    }

    fn places(&mut self) -> Option<Places> {
        None
    }
}

/// What the pause shows on a screen of this size.
fn of_the_pause(menus: &Menus, playing: &Playing, theme: &Theme, screen: [f32; 2]) -> Asks {
    let mut asks = Asks {
        screen,
        files: BTreeSet::new(),
        texts: Vec::new(),
        written: Vec::new(),
    };
    let Some(own) = &menus.1 else {
        return asks;
    };
    let player = menus.0.player();
    let mut host = UiHost::new(player);
    host.use_faces(Arc::clone(own) as _);
    let menu = menus.begins(engine_menus::pause_menu(host.texts(), playing));
    if host
        .handle(&Owner::Engine, UiRequest::Open(player, menu))
        .is_ok()
    {
        host.show(&mut asks, theme);
    }
    asks
}

/// What the look of the pause depends on.
#[derive(SystemParam)]
pub struct Look<'w> {
    menus: Res<'w, Menus>,
    playing: Res<'w, Playing>,
    theme: Res<'w, ThemeOfMenus>,
    fonts: Res<'w, Fonts>,
}

/// Loads its pictures and writes its texts once, when nobody sees that the frame takes longer.
pub fn load(
    look: Look<'_>,
    screen: Res<'_, LoadingScreen>,
    drawing: Res<'_, Drawing>,
    mut files: AssetLoader<'_, Image>,
    mut kept: ResMut<'_, Kept>,
    mut commands: Commands<'_, '_>,
) {
    let Look {
        menus,
        playing,
        theme,
        fonts,
    } = look;
    if !screen.covers()
        && let Some(texts) = kept.texts.take()
    {
        commands.entity(texts).despawn();
    }
    let (Some(own), Some(size)) = (&menus.1, drawing.screen) else {
        return;
    };
    let is_open = menus.0.has(&Owner::Engine, &pause::id());
    if !screen.covers() || is_open || kept.is_of(own, size) {
        return;
    }
    let wanted = of_the_pause(&menus, &playing, &theme.0, size);
    let images = wanted
        .files
        .iter()
        .map(|path| files.load(path, TextureKind::Colour));
    kept.images = images.collect();
    kept.of = Some((Arc::clone(own), size));
    let unseen = Node {
        position_type: PositionType::Absolute,
        ..Node::default()
    };
    let around = commands.spawn((unseen, Visibility::Hidden)).id();
    for words in &wanted.texts {
        commands.spawn((text(words, &fonts), ChildOf(around)));
    }
    for written in wanted.written {
        commands.spawn((Node::default(), written, ChildOf(around)));
    }
    if let Some(old) = kept.texts.replace(around) {
        commands.entity(old).despawn();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::time::{Duration, Instant};

    use bevy::app::{App, Update};
    use bevy::asset::Assets;
    use bevy::ecs::schedule::IntoScheduleConfigs;
    use bevy::ecs::schedule::common_conditions::resource_exists;
    use bevy::text::Font as File;
    use nvdata_testkit::TempDir;
    use nvdata_testkit::menu::screens::{self, Hand};
    use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers, Loads};
    use nvengine_input::InputPlugins;
    use nvengine_loop::LoopPlugins;
    use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
    use nvengine_ui::PlayerId;
    use nvengine_ui::bindings::{Binding, Bindings};

    use super::*;
    use crate::loading::Coming;
    use crate::menus::MenusPlugin;
    use crate::{BindingsOfMenus, MENU_FILES};

    /// Puts the menus of a made-up game with files into the app, which uses them.
    pub(crate) fn use_made_up_files(app: &mut App, folder: &TempDir) {
        let mut bindings = Bindings::default();
        let mut files = screens::pictures();
        for menu in screens::screens(Hand::Right) {
            files.push((menu.file, menu.part.bytes()));
            bindings = bindings.with(menu.menu.into(), Binding::read(&menu.binding).unwrap());
        }
        for (path, bytes) in files {
            let file = folder.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, bytes).unwrap();
        }
        let source = AssetSource::mount(&Layers {
            folders: vec![("Game".to_owned(), folder.path().to_owned())],
            ..Layers::default()
        });
        app.insert_resource(GameFiles(Arc::new(source)))
            .insert_resource(BindingsOfMenus(Some(bindings)));
        let files = SettingValue::Text("files".to_owned());
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings.set(MENU_FILES.name(), files).unwrap();
    }

    /// The menus of that game, which are not drawn.
    fn app(folder: &TempDir) -> App {
        let mut app = App::new();
        app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins, AssetPlugins))
            .add_plugins(MenusPlugin {
                player: PlayerId(1),
            })
            .init_resource::<Assets<File>>()
            .init_resource::<Drawing>()
            .init_resource::<Kept>()
            .add_systems(Update, load.run_if(resource_exists::<Loads<Image>>));
        crate::free::add(&mut app);
        app.world_mut().resource_mut::<Drawing>().screen = Some([1920.0, 1080.0]);
        use_made_up_files(&mut app, folder);
        app
    }

    #[test]
    fn the_pictures_of_the_pause_are_there_before_the_player_opens_it() {
        let folder = TempDir::new("menus-beforehand");
        let mut app = app(&folder);
        let kept = |app: &App| app.world().resource::<Kept>().images.clone();
        (0..5).for_each(|_| app.update());
        assert!(kept(&app).is_empty(), "nobody sees a loading screen");

        app.world_mut().resource_mut::<LoadingScreen>().coming = Some(Coming::default());
        let begun = Instant::now();
        while kept(&app).is_empty() || app.world().resource::<Loads<Image>>().pending() > 0 {
            app.update();
            assert!(begun.elapsed() < Duration::from_secs(60), "it never comes");
        }
        let images = kept(&app);
        // The next frames ask for nothing.
        (0..5).for_each(|_| app.update());
        assert_eq!(kept(&app), images);
        // Whoever opens the pause asks for these files and for no other.
        let world = app.world();
        let wanted = of_the_pause(
            world.resource::<Menus>(),
            world.resource::<Playing>(),
            &world.resource::<ThemeOfMenus>().0,
            [1920.0, 1080.0],
        );
        let files = wanted.files;
        assert_eq!(files.len(), images.len());
        assert!(files.iter().any(|file| file.contains("made up/plates0")));
    }
}
