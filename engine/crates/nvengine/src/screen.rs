// SPDX-License-Identifier: GPL-3.0-only

//! The screen that a player sees whose game does not start, because nobody can say that they own it: what is wrong, and what
//! to do about it in Raul. It ends when the player leaves it.
//!
//! It is a menu of `nvengine-ui` in the look of the game that the plan names, with letters and pictures of this project. No
//! file of the game is opened for it.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, AppExit, Update};
use bevy::asset::Assets;
use bevy::ecs::change_detection::Mut;
use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::ecs::schedule::IntoScheduleConfigs as _;
use bevy::image::Image;
use bevy::window::Window;
use bevy::winit::WinitPlugin;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_render_wgpu::{Target, WgpuPlugins, adapter};
use nvengine_settings::Settings;
use nvengine_ui::parts::{button, column, text};
use nvengine_ui::{
    Arrangement, Asked, Cut, Decor, Drawn, Faces, Font, GameLook, Letters, Look, MenuId, Owner,
    Paint, Picture, Placed, PlayerId, Rect, Side, Source, StandIns, Texts, Tint, UiAction, UiModel,
};
use nvengine_ui_bevy::{
    Answered, MenuSystems, Menus, MenusPlugin, Pictures, Playing, UiPlugins, open,
};
use nvplay_contract::plan::LaunchPlan;
use nvplay_ownership::Refused;

/// This variable keeps every window of the program away when it has a value. Tests and servers set it.
pub const NO_WINDOW: &str = "NVENGINE_NO_WINDOW";

/// The action of the button and of a step back.
const LEAVE: &str = "ownership.leave";

/// What stands above the reason.
const TITLE: &str = "This game cannot start yet";
/// What stands below the commands of Raul.
const IN_THE_WINDOW: &str = "The window of Raul does the same, in Settings under Your stores.";
/// What stands at the end.
const AFTER: &str = "Then start the game again. Your saves and settings stay as they are.";

/// The name of the menu.
#[must_use]
pub fn id() -> MenuId {
    "ownership".into()
}

/// A reason of `nvplay-ownership` as a sentence of its own.
fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

/// The menu: the game, what is wrong, what to do, and the way out.
#[must_use]
pub fn menu(texts: &Texts, game: &str, refused: &Refused) -> UiModel {
    let help = refused.help();
    let has_commands = !help.commands.is_empty();
    let why = format!("{}.", sentence(&refused.to_string()));
    let what = format!("{}{}", help.what, if has_commands { ":" } else { "." });
    let head = column(
        "head",
        [
            text("game", Look::Quiet, game),
            text("title", Look::Title, TITLE),
            text("why", Look::Plain, &why),
            text("what", Look::Plain, &what),
        ],
    );
    let commands = help.commands.iter().enumerate();
    let commands = commands.map(|(at, line)| text(&format!("command {at}"), Look::Plain, line));
    let commands = has_commands.then(|| column("commands", commands));
    let after = [("window", IN_THE_WINDOW), ("after", AFTER)];
    let after = after.into_iter().skip(usize::from(!has_commands));
    let foot = column(
        "foot",
        after.map(|(id, words)| text(id, Look::Plain, words)),
    );
    let leave = button("leave", texts.end, UiAction::new(LEAVE)).starts();
    let all = [head].into_iter().chain(commands).chain([foot, leave]);
    UiModel::new(id(), column("all", all).does(UiAction::new(LEAVE)))
}

/// Where the parts of this menu stand in the look of a game. Every other menu stands as always.
#[derive(Debug, Default)]
struct Places(StandIns);

impl Faces for Places {
    fn arrange(&self, menu: &Asked<'_>) -> Option<Arrangement> {
        /// On a smaller screen, which is one with very large letters, the parts stand in a box that scrolls.
        const LEAST: [f32; 2] = [1000.0, 620.0];
        let is_it = *menu.menu == id() && *menu.owner == Owner::Engine;
        let has_room = menu.screen[0] >= LEAST[0] && menu.screen[1] >= LEAST[1];
        if is_it && has_room && menu.theme.look != GameLook::Plain {
            Some(places(menu))
        } else {
            self.0.arrange(menu)
        }
    }
}

/// Reading goes from the upper left to the way out at the lower right. The words end where the commands begin, and those are
/// in the letters of a computer, because the player types them in one.
fn places(menu: &Asked<'_>) -> Arrangement {
    /// How high a line with a command is, and its letters.
    const LINE: f32 = 46.0;
    const COMMAND: f32 = 34.0;
    /// The room inside the panel around the commands, and that below it.
    const ROOM: f32 = 24.0;
    let [wide, high] = menu.screen;
    let (side, end) = (0.07 * wide, 0.075 * high);
    let rect = |left: f32, top: f32, width: f32, height: f32| Rect {
        left,
        top,
        width,
        height,
    };
    let letters = |font: Font, size: f32, light: u8, set: Side| Letters {
        font,
        size,
        paint: Paint::new(Tint::FirstScreen, light),
        set,
        lines: 0,
    };
    let mut all = Arrangement {
        units: menu.screen,
        decor: behind(menu),
        ..Arrangement::default()
    };
    let width = (0.62 * wide).min(980.0);
    let middle = 0.56 * high;
    let plain = letters(Font::Display, 30.0, 92, Side::Start);
    let head = Placed::at(rect(side, end, width, middle - end));
    let head = head.with(plain).snug(Side::End);
    all.placed.insert("head".into(), head);

    let parts = menu.tree.parts().iter();
    let lines = parts.filter(|part| part.id.as_str().starts_with("command "));
    let lines = u8::try_from(lines.count()).unwrap_or(u8::MAX);
    let mut below = middle + ROOM;
    if lines > 0 {
        let height = f32::from(lines) * LINE + ROOM;
        let panel = rect(side, below, width, height);
        let line = Rect {
            width: 4.0,
            ..panel
        };
        all.decor.extend([
            Decor::below(panel, Drawn::Fill(Paint::dark(170))),
            Decor::below(line, Drawn::Fill(Paint::new(Tint::FirstScreen, 90))),
        ]);
        let inside = rect(side + ROOM, below + ROOM / 2.0, width - 2.0 * ROOM, height);
        let computer = letters(Font::Computer, COMMAND, 100, Side::Start);
        let commands = Placed::at(inside).with(computer);
        all.placed.insert("commands".into(), commands);
        below += height + ROOM;
    }
    let small = letters(Font::Display, 24.0, 82, Side::Start);
    let foot = Placed::at(rect(side, below, width, high - end - below));
    all.placed.insert("foot".into(), foot.with(small));
    let leave = rect(0.72 * wide, high - end - 56.0, 0.28 * wide - side, 56.0);
    let entry = letters(Font::Display, 32.0, 100, Side::End);
    let leave = Placed::at(leave).with(entry).snug(Side::End);
    all.placed.insert("leave".into(), leave);
    all
}

/// The picture of the first screen of the game, darker where the words stand. Without a picture there is a light over a dark
/// plain.
fn behind(menu: &Asked<'_>) -> Vec<Decor> {
    let [width, height] = menu.screen;
    let whole = Rect {
        left: 0.0,
        top: 0.0,
        width,
        height,
    };
    let light = |light: u8| Paint::new(Tint::FirstScreen, light);
    let fade = |from: Paint, to: Paint, across: bool| {
        Decor::below(whole, Drawn::Fade { from, to, across })
    };
    let picture = menu.theme.look.first_screen().first().map(|role| {
        let picture = Picture {
            from: Source::Free((*role).to_owned()),
            cut: Cut::Cover([0.5, 0.5]),
            tint: Some(light(80)),
            solid: 255,
        };
        Decor::below(whole, Drawn::Picture(picture))
    });
    let mut all = vec![fade(light(3), light(22), false)];
    all.extend(picture);
    all.push(fade(Paint::dark(225), Paint::dark(70), true));
    all.push(fade(Paint::dark(60), Paint::dark(130), false));
    all
}

/// The folder with the pictures of this project: beside the program, or in the repository for a program that a developer
/// built.
fn pictures() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let beside = program.parent()?.join("pictures");
    if beside.is_dir() {
        return Some(beside);
    }
    let of_a_developer = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("nvengine-ui-bevy")
        .join("assets")
        .join("pictures");
    (cfg!(debug_assertions) && of_a_developer.is_dir()).then_some(of_a_developer)
}

/// The program that shows the screen on `target`. Without one nothing is drawn, and everything else is the same.
pub fn app(plan: &LaunchPlan, refused: &Refused, target: Option<Target>) -> App {
    let player = PlayerId(0);
    let mut app = App::new();
    if matches!(target, Some(Target::Window(_))) {
        app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
    }
    app.add_plugins((EnginePlugins, AssetPlugins));
    if let Some(target) = target {
        app.add_plugins(WgpuPlugins(target))
            .add_plugins(UiPlugins { player });
    } else {
        app.add_plugins(MenusPlugin { player });
    }
    app.add_systems(Update, leave.in_set(MenuSystems::Follow));
    let world = app.world_mut();
    // The look and the size of the menus can be among them. One that is no setting is told when a game starts.
    let mut settings = world.resource_mut::<Settings>();
    for (name, value) in &plan.setting_overrides {
        let _ = settings.set(name, value.clone());
    }
    if let Some(folder) = pictures()
        && world.contains_resource::<Pictures>()
    {
        world.resource_scope(|world, mut roles: Mut<'_, Pictures>| {
            roles.read(&folder, &mut world.resource_mut::<Assets<Image>>());
        });
    }
    let mut playing = Playing::default();
    if let Some(played) = plan.played() {
        playing.game = played.runs();
        played.name.clone_into(&mut playing.name);
    }
    let mut menus = world.resource_mut::<Menus>();
    menus.0.use_faces(Arc::new(Places::default()));
    let texts = menus.0.texts();
    open(&mut menus, menu(texts, &playing.name, refused));
    world.insert_resource(playing);
    app
}

/// Ends the program when the player leaves the screen. There is nothing else in it.
fn leave(mut answers: MessageReader<'_, '_, Answered>, mut exit: MessageWriter<'_, AppExit>) {
    if answers
        .read()
        .any(|Answered(answer)| answer.menu == id() && answer.owner == Owner::Engine)
    {
        exit.write(AppExit::Success);
    }
}

/// Why nobody would see a window of this program, or nothing when somebody would.
fn why_no_window() -> Option<&'static str> {
    let is_set = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    // The windows of this engine are those of X11 there, which a desktop with Wayland has too.
    let needs_a_display = cfg!(all(unix, not(target_os = "macos")));
    if is_set(NO_WINDOW) {
        Some("the environment asks for none")
    } else if needs_a_display && !is_set("DISPLAY") {
        Some("there is no display")
    } else if adapter().is_none() {
        Some("there is no graphics driver")
    } else {
        None
    }
}

/// Shows the screen in a window until the player leaves it. Where nobody would see one, nothing happens: whoever started the
/// engine has the reason in the events already.
pub fn show(plan: &LaunchPlan, refused: &Refused) {
    if let Some(why) = why_no_window() {
        tracing::info!(why, "no window is opened");
        return;
    }
    let name = plan.played().map_or("nvengine", |played| played.name);
    let window = Window {
        title: name.to_owned(),
        ..Window::default()
    };
    let target = Some(Target::Window(Box::new(window)));
    // A display that is named and gone stops Bevy. The exit code still has to say what is wrong with the start.
    let shown = catch_unwind(AssertUnwindSafe(|| app(plan, refused, target).run()));
    if shown.is_err() {
        tracing::error!("the window with the reason could not be shown");
    }
}

#[cfg(test)]
mod tests;
