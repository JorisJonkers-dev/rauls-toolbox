// SPDX-License-Identifier: GPL-3.0-only

//! People or creatures of a game beside each other, as the engine puts them together from the records and the files of a player.
//!
//! The folder of the game is only read. The example makes a small plugin of its own, in a folder that is gone afterwards: flat
//! ground, and one reference to each of them on it. So they come the same way as everybody in the game does.
//!
//! Run it in `engine/`: `mise exec -- cargo run --release -p nvengine-app --example people_of_a_game -- <words>`. [`HELP`] has the
//! words. A picture of a game stays with whoever made it: rule 1 of `LEGAL.md`.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_4, PI};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::image::Image;
use bevy::math::{Mat3, Quat, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::figure::Figure;
use nvdata_nif::model::{ModelPart, Transform};
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::tempdir::write_file;
use nvengine_actors::{Bystanders, files_of};
use nvengine_app::{Enters, LetFallPlugin, Play, play};
use nvengine_assets::{
    Animation, AssetSource, EngineAsset, FaceColours, FaceShapes, Layers, Loads, Model, Skeleton,
    SkinnedModel,
};
use nvengine_input::send;
use nvengine_loop::{PluginFiles, RunningGame, Stage};
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_testkit::solid_model;
use nvengine_ui::screens::start;
use nvengine_ui::{Did, Owner, UiAction, UiAnswer};
use nvengine_ui_bevy::{Answered, Menus};
use nvengine_world::CameraSystems;
use nvengine_world::axes::{to_bevy, to_plugin};
use nvplay_contract::plan::LaunchPlan;
use nvsim_actors::forms::looks::{CreatureLook, Look, PersonLook};
use nvsim_core::{Forms, Grants};
use nvsim_physics::PhysicsCommand;
use nvsim_physics::commands::fall;
use nvsim_physics::limp::Hit;
use nvsim_physics::stores::fallen::FALLEN;
use nvsim_testkit::{CellSpec, worldspace};
use nvsim_world::Space;

#[path = "town_walk/game.rs"]
mod game;

const HELP: &str = "\
<folder of a game> <folder for the pictures> [--fall] [--mods <folder> ...] [creatures | <FormID> ...]
Without a FormID the example takes people of different races, men and women. With `creatures` it takes one creature of each
kind, the small ones first. A FormID can be that of a person or of a creature. `--mods` puts the folder of a mod over the game,
and the last one wins. With --fall each of them is pushed over, and there is one row of pictures of it.";

#[path = "first_walk/falls/row.rs"]
mod row;

/// The size of one picture of a fall, and how many ticks after the push it is taken. The last one is taken when everybody lies.
const FALLS: [u32; 2] = [640, 560];
const MOMENTS: [usize; 5] = [0, 12, 24, 42, 72];
/// After so many ticks everybody has to lie.
const LONGEST: usize = 1200;
/// How hard and how high above the feet they are pushed: in kilograms times metres a second, and in metres.
const PUSH: f32 = 120.0;
const HIGH: f32 = 1.2;

const PLUGIN: &str = "People beside each other.esm";
const SIZE: [u32; 2] = [2560, 1440];
/// The word for one creature of each kind.
const CREATURES: &str = "creatures";
/// How many are beside each other.
const MANY: usize = 8;
/// How much room a person has to each side, and how high the picture of one is, in metres.
const PERSON: Reach = Reach {
    aside: 0.475,
    high: 1.86,
};
const FRAME: Duration = Duration::from_nanos(16_666_667);
/// So many frames in a row nothing may be on its way, because a file can ask for another one.
const QUIET: usize = 20;
/// The record of the player and the variable with the hour, in the first plugin of both games.
const PLAYER: u32 = 0x07;
const HOUR: u32 = 0x38;
/// The number of the reference to the first of the people, in the plugin of the example.
const PEOPLE: u32 = 0x20;

/// How far somebody reaches from the place where they stand, in metres.
#[derive(Debug, Clone, Copy)]
struct Reach {
    aside: f32,
    high: f32,
}

/// Somebody who gets a place.
#[derive(Debug, Clone, Copy)]
struct Somebody {
    id: FormId,
    is_creature: bool,
    reach: Reach,
}

/// From where a picture is taken. The camera of the player does not count.
#[derive(Resource)]
struct View(CameraState);

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let (Some(game), Some(folder)) = (words.next(), words.next()) else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    let mut words: Vec<_> = words.collect();
    let is_falling = words.iter().any(|word| word == "--fall");
    words.retain(|word| word != "--fall");
    let mut mods = Vec::new();
    while let Some(at) = words.iter().position(|word| word == "--mods") {
        let mut two = words.drain(at..words.len().min(at + 2)).skip(1);
        mods.extend(two.next().map(PathBuf::from));
    }
    let who = if words == [CREATURES] {
        Some(Who::Creatures)
    } else {
        let ids = words.iter().map(|word| form_id(word));
        ids.collect::<Option<_>>().map(Who::These)
    };
    let Some(who) = who else {
        eprintln!("One of the FormIDs is none.\n{HELP}");
        return ExitCode::FAILURE;
    };
    let game = Files {
        game: game.into(),
        mods,
        is_falling,
    };
    match everybody(&game, Path::new(&folder), who) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// What is played.
struct Files {
    /// The folder of the game, which is only read.
    game: PathBuf,
    /// The folders of the mods over it.
    mods: Vec<PathBuf>,
    /// Whether they are pushed over.
    is_falling: bool,
}

impl Files {
    fn plan(&self, own: &Path) -> Result<LaunchPlan, String> {
        game::plan_of(&self.game, &self.mods, own)
    }
}

/// Who is drawn.
enum Who {
    /// These, and without any of them some people.
    These(Vec<FormId>),
    /// One creature for each skeleton.
    Creatures,
}

/// A `FormID` as the program prints it: the number of the plugin and six digits.
fn form_id(word: &str) -> Option<FormId> {
    let number = u32::from_str_radix(word, 16).ok()?;
    FormId::from_parts(number >> 24, number & 0x00FF_FFFF).ok()
}

/// One person of each race and sex, who has hair and clothes, and then of these as many as fit into a picture.
fn choose(forms: Forms<'_>) -> Vec<FormId> {
    let mut all = BTreeMap::new();
    for id in forms.ids_of::<PersonLook>() {
        let Some(look) = Look::of(forms, id, id.as_u64()) else {
            continue;
        };
        let person = look.person;
        if person.hair.is_some() && !look.things(forms).is_empty() {
            all.entry((person.is_female, person.race)).or_insert(id);
        }
    }
    let step = all.len().div_ceil(MANY).max(1);
    all.into_values().step_by(step).collect()
}

/// One creature for each skeleton that has models.
fn kinds(forms: Forms<'_>) -> Vec<FormId> {
    let mut all = BTreeMap::new();
    for id in CreatureLook::all(forms) {
        let look = CreatureLook::of(forms, id, id.as_u64());
        let Some(look) = look.filter(|look| !look.models.is_empty()) else {
            continue;
        };
        let skeleton = look.skeleton.map(|path| path.to_lowercase());
        all.entry(skeleton).or_insert(id);
    }
    all.into_values().collect()
}

/// How far a creature reaches: its bones, and the corners of its models as their files have them.
fn reach_of(forms: Forms<'_>, files: &AssetSource, id: FormId) -> Option<Reach> {
    let all = files_of(forms, files, id, id.as_u64())?;
    let mut reach = Reach {
        aside: 0.15,
        high: 0.15,
    };
    let models = all.models.iter().map(|model| &*model.path);
    for path in models.chain([&*all.moves.skeleton]) {
        let figure = files.open(path).ok();
        let Some(figure) = figure.and_then(|bytes| Figure::read(&bytes).ok()) else {
            continue;
        };
        let mut places: Vec<Transform> = Vec::new();
        for node in &figure.nodes {
            let above = node.parent.and_then(|above| places.get(above));
            let place = above.map_or(node.transform, |above| above.after(&node.transform));
            places.push(place);
        }
        let corners = figure.parts.iter().flat_map(|part| {
            let node = part.node.and_then(|node| places.get(node));
            let place = node.copied().unwrap_or_default();
            let place = place.after(&part.part.transform);
            part.part.positions.iter().map(move |at| place.point(*at))
        });
        for at in places.iter().map(|place| place.translation).chain(corners) {
            let at = to_bevy(at) * all.size;
            if at.is_finite() {
                reach.aside = reach.aside.max(at.x.hypot(at.z));
                reach.high = reach.high.max(at.y);
            }
        }
    }
    Some(reach)
}

/// From a row that looks south to one that looks to the south-east, where the sun is low in the morning.
fn to_the_sun() -> Quat {
    Quat::from_rotation_y(FRAC_PI_4)
}

/// How long the row is, in metres.
fn wide(people: &[Somebody]) -> f32 {
    people.iter().map(|one| 2.0 * one.reach.aside).sum()
}

/// Where somebody stands, and to where they look, from the north to the east. They are in one row, and those at its ends look a
/// little to the middle.
fn stands(number: usize, people: &[Somebody]) -> (Vec3, f32) {
    let before = wide(&people[..number]) + people[number].reach.aside;
    let aside = before - wide(people) / 2.0;
    let turn = PI - FRAC_PI_4 + aside / wide(people) * 0.4;
    (to_the_sun() * Vec3::X * aside, turn)
}

/// The plugin with the place and the people, and the files of the ground.
fn make(own: &Path, slot: u32, plugins: &[String], people: &[Somebody]) -> Result<Space, String> {
    let mine = |local: u32| (slot << 24) | local;
    let raw = |id: FormId| u32::try_from(id.as_u64()).map_err(|_| format!("{id} is too large"));
    let [world, cell, ground] = [1, 2, 3].map(mine);
    let put = |kind: &[u8; 4], local: u32, base: u32, at: Vec3, turn: f32| {
        let data = [to_plugin(at), [0.0, 0.0, turn]].concat();
        let data: Vec<u8> = data.into_iter().flat_map(f32::to_le_bytes).collect();
        let base = base.to_le_bytes();
        let record = RecordSpec::new(kind, mine(local));
        record.sub(b"NAME", &base).sub(b"DATA", &data)
    };
    let mut placed = vec![put(b"REFR", 0x10, ground, Vec3::ZERO, -FRAC_PI_4)];
    for ((number, local), person) in (0..).zip(PEOPLE..).zip(people) {
        let (feet, turn) = stands(number, people);
        let kind = if person.is_creature { b"ACRE" } else { b"ACHR" };
        placed.push(put(kind, local, raw(person.id)?, feet, turn));
    }
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", cell), Vec::new());
    stand_in.persistent = placed;
    let hour = RecordSpec::new(b"GLOB", HOUR)
        .sub(b"EDID", b"GameHour\0")
        .sub(b"FNAM", b"f")
        .sub(b"FLTV", &8.5_f32.to_le_bytes());
    let floor = RecordSpec::new(b"STAT", ground).sub(b"MODL", b"made\\ground.nif\0");
    let plugin = plugins
        .iter()
        .fold(PluginFile::new(), |file, master| file.master(master));
    let plugin = plugin
        .master_flag(true)
        .group(GroupSpec::top(b"GLOB").record(hour))
        .group(GroupSpec::top(b"STAT").record(floor))
        .group(worldspace(
            RecordSpec::new(b"WRLD", world),
            stand_in,
            Vec::new(),
        ));
    let folder = own.join("made");
    write_file(&folder, PLUGIN, &plugin.build());

    let corner = |x: f32, z: f32| to_plugin(Vec3::new(x, 0.0, z) * 40.0);
    let floor = ModelPart {
        positions: vec![
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
            corner(-1.0, -1.0),
        ],
        normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
        uv: Some(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        textures: vec!["textures\\made\\ground.dds".to_owned()],
        ..ModelPart::default()
    };
    // Whoever falls lies on it, so it is as solid as it is seen.
    let holds = [Vec3::new(-40.0, -1.0, -40.0), Vec3::new(40.0, 0.0, 40.0)];
    let (name, model) = solid_model("ground", vec![floor], &[holds]);
    write_file(&folder, &name, &model);
    // Plates of a metre with a dark joint, so that it is seen how large somebody is.
    let plates = masked_file(64, 64, 7, &Layout::XRGB8888, |level, x, y| {
        if level < 4 && (x == 0 || y == 0) {
            0x5a_5852
        } else {
            0x8c_887e
        }
    });
    write_file(&folder, "textures/made/ground.dds", &plates);
    FormId::from_parts(slot, 1)
        .map(Space::World)
        .map_err(|why| why.to_string())
}

fn view(from: Vec3, to: Vec3, field_of_view: f32) -> View {
    let back = (from - to).normalize();
    let right = Vec3::Y.cross(back).normalize();
    View(CameraState {
        place: from,
        rotation: Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back)),
        field_of_view,
    })
}

/// Everybody together, and then the upper half of each person and the whole of each creature.
fn views(name: &str, people: &[Somebody]) -> Vec<(String, View)> {
    let high = people.iter().map(|one| one.reach.high);
    let high = high.fold(0.0, f32::max);
    let far = (wide(people) / 2.0 / 0.62).max(1.72 * high);
    let middle = Vec3::Y * high / 2.0;
    let mut all = vec![(
        name.to_owned(),
        view(
            middle + to_the_sun() * Vec3::new(0.0, 0.13 * high, far),
            middle,
            0.72,
        ),
    )];
    for (
        number,
        Somebody {
            id,
            is_creature,
            reach,
        },
    ) in people.iter().enumerate()
    {
        let (feet, _) = stands(number, people);
        let (at, beside) = if *is_creature {
            let far = reach.high.max(1.4 * reach.aside);
            (reach.high / 2.0, Vec3::new(0.9, 0.5, 1.7) * far)
        } else {
            (1.55, Vec3::new(0.35, 0.05, 1.5))
        };
        let at = feet + Vec3::Y * at;
        all.push((id.to_string(), view(at + to_the_sun() * beside, at, 0.62)));
    }
    all
}

/// How many files of one kind are on their way.
fn pending<A: EngineAsset>(app: &App) -> usize {
    app.world()
        .get_resource::<Loads<A>>()
        .map_or(0, Loads::pending)
}

/// Lets the world stand still until every file is loaded, however long the disk takes.
fn waits(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    let mut quiet = 0;
    while quiet < QUIET {
        app.update();
        let pending = pending::<Image>(app)
            + pending::<Model>(app)
            + pending::<Skeleton>(app)
            + pending::<Animation>(app)
            + pending::<SkinnedModel>(app)
            + pending::<FaceShapes>(app)
            + pending::<FaceColours>(app);
        quiet = if pending == 0 { quiet + 1 } else { 0 };
        std::thread::sleep(Duration::from_millis(u64::from(pending > 0)));
    }
}

fn passes(app: &mut App, ticks: usize) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    for _ in 0..ticks {
        app.update();
    }
}

fn everybody(game: &Files, folder: &Path, who: Who) -> Result<(), String> {
    let mut people = who_is_drawn(game, who)?;
    if people.is_empty() {
        return Err("There is nobody in these plugins.".to_owned());
    }
    // Who is as large as the others beside them is seen well.
    if people.iter().all(|one| one.is_creature) {
        let size = |one: &Somebody| one.reach.high.max(one.reach.aside);
        people.sort_by(|one, other| size(one).total_cmp(&size(other)));
    }
    let rows = people.chunks(MANY);
    let is_one = rows.len() == 1;
    for (number, row) in (1..).zip(rows) {
        let name = if is_one {
            "everybody".to_owned()
        } else {
            format!("everybody-{number}")
        };
        pictures(game, folder, &name, row)?;
    }
    Ok(())
}

/// Looks up who they are.
fn who_is_drawn(game: &Files, who: Who) -> Result<Vec<Somebody>, String> {
    let own = TempDir::new("people-of-a-game");
    let plan = game.plan(own.path())?;
    let folders = (0..).map(|number: usize| format!("folder {number}"));
    let layers = Layers {
        folders: folders
            .zip(plan.data_folders.iter().map(PathBuf::from))
            .collect(),
        archives: plan.archives.iter().map(PathBuf::from).collect(),
        ..Layers::default()
    };
    let files = PluginFiles::find(&plan.sealed()).map_err(|why| why.to_string())?;
    let started = files.start(Vec::new(), Grants::new());
    let (simulation, _) = started.map_err(|why| why.to_string())?;
    let forms = simulation.sim().world().stores().forms();
    let ids = match who {
        Who::Creatures => kinds(forms),
        Who::These(ids) if ids.is_empty() => choose(forms),
        Who::These(ids) => ids,
    };
    let files = AssetSource::mount(&layers);
    let one = |id| {
        let is_creature = CreatureLook::is_of(forms, id);
        let reach = is_creature.then(|| reach_of(forms, &files, id)).flatten();
        Somebody {
            id,
            is_creature,
            reach: reach.unwrap_or(PERSON),
        }
    };
    Ok(ids.into_iter().map(one).collect())
}

fn pictures(game: &Files, folder: &Path, name: &str, people: &[Somebody]) -> Result<(), String> {
    let own = TempDir::new("people-of-a-game");
    let mut plan = game.plan(own.path())?;
    let slot = u32::try_from(plan.plugins.len()).map_err(|why| why.to_string())?;
    let space = make(own.path(), slot, &plan.plugins, people)?;
    plan.plugins.push(PLUGIN.to_owned());
    let made = own.path().join("made").to_string_lossy().into_owned();
    plan.data_folders.push(made);
    let enters = Enters {
        base: FormId::from_parts(0, PLAYER).map_err(|why| why.to_string())?,
        space,
        // Nobody looks at the player from there.
        at: to_plugin(Vec3::new(0.0, 0.0, 30.0)),
        around: 0,
    };
    let play_of = Play::of_plan(&plan.sealed(), enters).map_err(|why| why.to_string())?;
    let [width, height] = if game.is_falling { FALLS } else { SIZE };
    let mut app = play(play_of, Some(Target::Memory { width, height }));
    // Without it nobody may let them fall.
    app.add_plugins(LetFallPlugin);
    let mut views = views(name, people).into_iter().peekable();
    if let Some((_, first)) = views.peek() {
        app.insert_resource(View(first.0));
    }
    app.add_systems(
        Update,
        (|view: Res<'_, View>, mut camera: ResMut<'_, CameraState>| *camera = view.0)
            .after(CameraSystems)
            .before(Stage::Present),
    );
    // What `App::run` does before the first frame.
    app.finish();
    app.cleanup();
    app.update();
    // The player asks for a new game on the first screen.
    let menus = app.world().resource::<Menus>();
    let asks = UiAnswer {
        owner: Owner::Engine,
        player: menus.0.player(),
        menu: start::id(),
        did: Did::Used {
            node: "new".into(),
            action: UiAction::new("start.new-game"),
            value: None,
        },
    };
    app.world_mut().write_message(Answered(asks));
    passes(&mut app, 4);
    waits(&mut app);
    passes(&mut app, 90);
    // A picture without them would look as if nothing was missing.
    let there = app.world().resource::<Bystanders>();
    let is_there = |local| FormId::from_parts(slot, local).is_ok_and(|id| there.row(id).is_some());
    let absent = (PEOPLE..)
        .take(people.len())
        .filter(|local| !is_there(*local))
        .count();
    if absent > 0 {
        return Err(format!(
            "{absent} of {} people do not stand in the world.",
            people.len()
        ));
    }

    std::fs::create_dir_all(folder).map_err(|why| why.to_string())?;
    if game.is_falling {
        return falls(&mut app, folder, slot, people);
    }
    for (name, view) in views {
        app.insert_resource(view);
        waits(&mut app);
        // The light of the picture settles.
        passes(&mut app, 24);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        let file = folder.join(format!("{name}.ppm"));
        let share = write(&file, &Picture::of(&mut app)).map_err(|why| why.to_string())?;
        println!(
            "{}: {:.3} % of it is what stands for a missing file",
            file.display(),
            share * 100.0
        );
    }
    Ok(())
}

/// Pushes one after the other over, and writes a row of pictures of each.
fn falls(app: &mut App, folder: &Path, slot: u32, people: &[Somebody]) -> Result<(), String> {
    for ((number, local), person) in (0..).zip(PEOPLE..).zip(people) {
        let body = FormId::from_parts(slot, local).map_err(|why| why.to_string())?;
        let (feet, _) = stands(number, people);
        let Somebody {
            id: person, reach, ..
        } = person;
        // As large as a person, or how many times as large.
        let size = (reach.high / PERSON.high)
            .max(reach.aside / 1.2)
            .clamp(0.15, 4.0);
        let aside = to_the_sun() * Vec3::X;
        // They fall away from whoever looks, and a little aside.
        let push = to_the_sun() * Vec3::new(0.4, 0.0, -1.0).normalize() * PUSH * size * size;
        let middle = feet + (Vec3::Y * 0.55 + aside * 0.2) * size;
        let from = middle + to_the_sun() * Vec3::new(-1.6, 0.9, 2.9) * size;
        app.insert_resource(view(from, middle, 0.75));
        waits(app);
        passes(app, 24);
        let mut row = vec![taken(app)];
        let command = fall::Command {
            body,
            hit: Hit {
                push: to_plugin(push),
                place: Some(to_plugin(
                    feet + Vec3::Y * HIGH * (reach.high / PERSON.high),
                )),
            },
        };
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        let next = game.next_tick();
        send(&mut game, next, PhysicsCommand::from(command).into());
        let mut passed = 0;
        for moment in &MOMENTS[1..] {
            passes(app, moment - passed);
            passed = *moment;
            row.push(taken(app));
        }
        let lies = |app: &App| {
            let stores = app.world().resource::<RunningGame>().world().stores();
            stores
                .get(FALLEN)
                .get(body)
                .is_some_and(|fallen| fallen.rests)
        };
        while !lies(app) {
            if passed > LONGEST {
                println!("{person} does not come to rest");
                break;
            }
            passes(app, 1);
            passed += 1;
        }
        passes(app, 24);
        row.push(taken(app));
        let file = folder.join(format!("falls-{person}.ppm"));
        row::save(&file, FALLS, &row)?;
        let stores = app.world().resource::<RunningGame>().world().stores();
        let parts = stores
            .get(FALLEN)
            .get(body)
            .map_or(0, |fallen| fallen.parts.len());
        println!(
            "{person}: {parts} parts, {:.2} m high, {:.2} m to each side, lies after {passed} ticks",
            reach.high, reach.aside
        );
    }
    Ok(())
}

/// What is seen now. No time passes for it.
fn taken(app: &mut App) -> Picture {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    Picture::of(app)
}

/// Writes a picture as a file that every viewer reads, and says how much of it has the colour of what is missing.
fn write(path: &Path, picture: &Picture) -> std::io::Result<f64> {
    let [width, height] = SIZE;
    let mut file = format!("P6 {width} {height} 255\n").into_bytes();
    let mut missing = 0_u32;
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.extend([red, green, blue]);
        missing += u32::from(green < 40 && red > 120 && blue > 120);
    }
    std::fs::File::create(path)?.write_all(&file)?;
    Ok(f64::from(missing) / f64::from(width * height))
}
