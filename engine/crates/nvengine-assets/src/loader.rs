// SPDX-License-Identifier: GPL-3.0-only

//! Loads files of the game as engine assets, away from the thread that draws.

use std::any::type_name;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::mem::take;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bevy::app::{App, Plugin, PreUpdate};
use bevy::asset::{AssetApp, AssetId, AssetTrackingSystems, Assets, Handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut, StaticSystemParam, SystemParam, SystemParamItem};
use bevy::tasks::{IoTaskPool, Task, TaskPool, block_on};
use nvdata_vfs::VPath;
use nvengine_world::{Portion, Taking};

use crate::convert::{ConvertCtx, Converter, EngineAsset};
use crate::report::{AssetNote, AssetReport};
use crate::source::{AssetError, AssetProblem, AssetSource};

/// The files of the running game. It is empty until the program puts the files of a game here, and
/// that comes before the first asset is loaded.
#[derive(Resource, Debug, Clone, Default)]
pub struct GameFiles(pub Arc<AssetSource>);

/// One file for one use.
type Key<A> = (String, <A as EngineAsset>::Kind);

type Convert<A> = fn(&[u8], &ConvertCtx<<A as EngineAsset>::Kind>) -> Result<A, String>;

struct Loading<A: EngineAsset> {
    key: Key<A>,
    task: Task<Result<A, AssetProblem>>,
    /// How many nanoseconds it costs [later](EngineAsset::later), when the task is finished.
    later: Arc<AtomicU64>,
    /// What was made of it so far, and what is wrong with its file. There is none before the file was read.
    begun: Option<(A, Option<AssetProblem>)>,
}

impl<A: EngineAsset> Loading<A> {
    fn later(&self) -> Duration {
        Duration::from_nanos(self.later.load(Ordering::Acquire))
    }

    fn is_read(&self) -> bool {
        self.begun.is_some() || self.task.is_finished()
    }

    /// Makes as much of it as the frame has room for, and says whether it is whole.
    fn goes_on(&mut self, needs: &mut SystemParamItem<'_, '_, A::Needs>, frame: &Taking) -> bool {
        let Self {
            key, task, begun, ..
        } = self;
        let (asset, _) = begun.get_or_insert_with(|| match block_on(task) {
            Ok(asset) => (asset, None),
            Err(problem) => (A::placeholder(key.1), Some(problem)),
        });
        asset.complete_in_parts(needs, frame)
    }
}

enum Known<A: EngineAsset> {
    /// The handle keeps the place of the asset until there is something in it.
    Loading(Handle<A>),
    /// Bevy forgets the asset when nobody holds a handle any more.
    Loaded(AssetId<A>),
}

/// The assets of one type that are being loaded, those that were, and what reads them.
#[derive(Resource)]
pub struct Loads<A: EngineAsset> {
    converters: HashMap<&'static str, Convert<A>>,
    loading: Vec<Loading<A>>,
    known: HashMap<Key<A>, Known<A>>,
}

impl<A: EngineAsset> Default for Loads<A> {
    fn default() -> Self {
        Self {
            converters: HashMap::new(),
            loading: Vec::new(),
            known: HashMap::new(),
        }
    }
}

impl<A: EngineAsset> Loads<A> {
    /// How many files are being loaded. A loading screen waits until this is zero.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.loading.len()
    }

    /// How many of them another thread still reads. The next frame takes all others. Whoever wants every run to be alike lets no
    /// frame begin before this is zero.
    #[must_use]
    pub fn reading(&self) -> usize {
        let loading = self.loading.iter();
        loading.filter(|one| !one.is_read()).count()
    }
}

/// Gives an engine asset for a file of the game.
#[derive(SystemParam)]
pub struct AssetLoader<'w, A: EngineAsset> {
    files: Res<'w, GameFiles>,
    assets: ResMut<'w, Assets<A>>,
    loads: ResMut<'w, Loads<A>>,
}

impl<A: EngineAsset> AssetLoader<'_, A> {
    /// The asset for the file at `path`, in any case and with either separator.
    ///
    /// The handle is there at once and the asset some frames later, because the file is read on
    /// another thread. When the file is missing or refused, a placeholder is there instead and
    /// [`AssetReport`] says why. Asking again gives the same asset, as long as somebody holds it.
    pub fn load(&mut self, path: &str, kind: A::Kind) -> Handle<A> {
        let key = (one_spelling(path), kind);
        let known = match self.loads.known.get(&key) {
            Some(Known::Loading(handle)) => Some(handle.clone()),
            Some(Known::Loaded(id)) => self.assets.get_strong_handle(*id),
            None => None,
        };
        if let Some(handle) = known {
            return handle;
        }
        let handle = self.assets.reserve_handle();
        let source = Arc::clone(&self.files.0);
        let path = key.0.clone();
        let extension = path.rsplit_once('.').map_or("", |(_, extension)| extension);
        let extension = extension.to_owned();
        let convert = self.loads.converters.get(extension.as_str()).copied();
        // The pool is there when Bevy's own plugin made it, and made here otherwise.
        let later = Arc::new(AtomicU64::new(0));
        let of_it = Arc::clone(&later);
        let task = IoTaskPool::get_or_init(TaskPool::default).spawn(async move {
            let convert = convert.ok_or(AssetError::NoConverter(extension));
            let asset = read(&source, &path, convert, kind);
            let later = asset.as_ref().map_or_default(EngineAsset::later);
            let nanos = u64::try_from(later.as_nanos()).unwrap_or(u64::MAX);
            of_it.store(nanos, Ordering::Release);
            asset.map_err(|reason| AssetProblem {
                from: source.provider(&path),
                path,
                reason,
            })
        });
        let known = Known::Loading(handle.clone());
        self.loads.known.insert(key.clone(), known);
        self.loads.loading.push(Loading {
            key,
            task,
            later,
            begun: None,
        });
        handle
    }
}

impl<A: EngineAsset> AssetLoader<'_, A> {
    /// Gives this path an asset that code made, so that whoever loads the path gets it and no file is read. It is there as long
    /// as somebody holds the handle. What was loaded from there before stays with who has it, and who still waits for the file
    /// gets this one.
    pub fn put(&mut self, path: &str, kind: A::Kind, asset: A) -> Handle<A> {
        let key = (one_spelling(path), kind);
        let handle = match self.loads.known.get(&key) {
            Some(Known::Loading(handle)) => {
                let handle = handle.clone();
                // The handle kept the place, so there is always one.
                let _ = self.assets.insert(handle.id(), asset);
                handle
            }
            _ => self.assets.add(asset),
        };
        self.loads.known.insert(key, Known::Loaded(handle.id()));
        handle
    }
}

/// The one spelling of a path, so that a file is loaded and reported once. A text that is no path
/// stays as it is, and the source refuses it.
fn one_spelling(path: &str) -> String {
    VPath::new(path).map_or_else(|_| path.to_owned(), |path| path.as_str().to_owned())
}

fn read<A: EngineAsset>(
    source: &AssetSource,
    path: &str,
    convert: Result<Convert<A>, AssetError>,
    kind: A::Kind,
) -> Result<A, AssetError> {
    let bytes = source.open(path)?;
    let convert = convert?;
    let ctx = ConvertCtx::new(kind);
    // A converter has no state that a panic could leave half done.
    let result = catch_unwind(AssertUnwindSafe(|| convert(&bytes, &ctx)));
    let result = result.map_err(|_| AssetError::Crashed)?;
    result.map_err(AssetError::Format)
}

/// Puts the assets that are ready in their place, or their placeholders, until the time of this frame is over. One that is too
/// large for the rest of it waits until it is the first one. One that comes [in parts](EngineAsset::complete_in_parts) and is
/// not whole when the time is over goes on in the next frame, before all others.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn finish<A: EngineAsset>(
    files: Option<Res<GameFiles>>,
    mut loads: ResMut<Loads<A>>,
    portion: Res<Portion>,
    mut assets: ResMut<Assets<A>>,
    mut report: ResMut<AssetReport>,
    mut needs: StaticSystemParam<A::Needs>,
) {
    if loads.loading.is_empty() {
        return;
    }
    let files = files.map(Res::into_inner);
    let Loads { loading, known, .. } = &mut *loads;
    let portion = portion.begins();
    let [mut is_first, mut is_over, mut is_whole] = [true, false, true];
    let ready = loading.extract_if(.., |one| {
        let fits = |one: &Loading<A>| portion.has_room_for(one.later());
        if is_over || !one.is_read() || !(take(&mut is_first) || fits(one)) {
            return false;
        }
        is_whole = one.goes_on(&mut needs, &portion);
        is_over = !is_whole || portion.is_over();
        is_whole
    });
    for Loading { key, begun, .. } in ready {
        let Some((asset, problem)) = begun else {
            continue;
        };
        if let Some(problem) = problem {
            report.add(problem);
        }
        if let Some(gaps) = asset.gaps() {
            report.count(&key.0, gaps);
            if let Some(text) = gaps.note() {
                report.note(AssetNote {
                    from: files.and_then(|files| files.0.provider(&key.0)),
                    path: key.0.clone(),
                    text,
                });
            }
        }
        if let Some(Known::Loading(handle)) = known.get(&key) {
            let id = handle.id();
            // The handle in `known` kept the place, so there is always one.
            let _ = assets.insert(id, asset);
            known.insert(key, Known::Loaded(id));
        }
    }
    if !is_whole && let Some(at) = loading.iter().position(|one| one.begun.is_some()) {
        // Smaller ones could pass it in every frame otherwise.
        loading[..=at].rotate_right(1);
    }
}

/// Adds one converter, and its kind of asset when the app does not have that yet.
pub struct ConverterPlugin<C>(PhantomData<fn() -> C>);

impl<C> Default for ConverterPlugin<C> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<C: Converter> Plugin for ConverterPlugin<C> {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<Loads<C::Out>>() {
            if !app.world().contains_resource::<Assets<C::Out>>() {
                app.init_asset::<C::Out>();
            }
            // After Bevy let go of what nobody holds: an asset stays for the frame in which it is
            // ready, so that whoever asks in every frame gets it.
            let finish = finish::<C::Out>.after(AssetTrackingSystems);
            app.init_resource::<Loads<C::Out>>()
                .add_systems(PreUpdate, finish);
        }
        let mut loads = app.world_mut().resource_mut::<Loads<C::Out>>();
        loads.converters.insert(C::EXTENSION, C::convert);
    }

    fn name(&self) -> &str {
        type_name::<C>()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::thread::{self, ThreadId};
    use std::time::Duration;

    use bevy::app::Update;
    use bevy::asset::Asset;
    use bevy::image::Image;
    use bevy::mesh::Mesh;
    use bevy::reflect::TypePath;
    use nvdata_nif::model::ModelPart;
    use nvdata_testkit::TempDir;
    use nvdata_testkit::dds::{Layout, masked_file};
    use nvdata_testkit::modfolder::ModFolder;

    use super::*;
    use crate::source::Layers;
    use crate::{AssetPlugins, DrawnFeatures, Feature, Features, Model, Part, TextureKind};

    const FILE: &str = "textures/made/up.dds";

    /// A texture of one pixel with this value in red.
    fn texture(red: u32) -> Vec<u8> {
        masked_file(1, 1, 1, &Layout::XRGB8888, |_, _, _| red << 16)
    }

    /// A mod with its files.
    type Mod<'a> = (&'a str, &'a [(&'a str, &'a [u8])]);

    /// An app with the files of these mods, the lowest priority first.
    fn app(dir: &TempDir, mods: &[Mod]) -> App {
        let folder = |(name, files): &Mod| -> (String, PathBuf) {
            let folder = ModFolder::new(dir.path().join(name));
            let add = |folder: ModFolder, file: &(&str, &[u8])| folder.file(file.0, file.1);
            ((*name).to_owned(), files.iter().fold(folder, add).write())
        };
        let source = AssetSource::mount(&Layers {
            folders: mods.iter().map(folder).collect(),
            ..Layers::default()
        });
        let mut app = App::new();
        app.add_plugins(AssetPlugins)
            .insert_resource(GameFiles(Arc::new(source)));
        app
    }

    fn load<A: EngineAsset>(app: &mut App, path: &str, kind: A::Kind) -> Handle<A> {
        let mut state = bevy::ecs::system::SystemState::<AssetLoader<A>>::new(app.world_mut());
        let world = app.world_mut();
        state.get_mut(world).unwrap().load(path, kind)
    }

    /// Runs updates until no file is being loaded.
    fn settle<A: EngineAsset>(app: &mut App) {
        while app.world().resource::<Loads<A>>().pending() > 0 {
            app.update();
            thread::yield_now();
        }
    }

    fn red(app: &App, handle: &Handle<Image>) -> u8 {
        let images = app.world().resource::<Assets<Image>>();
        images.get(handle).unwrap().data.as_ref().unwrap()[0]
    }

    fn is_placeholder(app: &App, handle: &Handle<Image>) -> bool {
        let images = app.world().resource::<Assets<Image>>();
        let expected = Image::placeholder(TextureKind::Colour);
        images.get(handle).unwrap().data == expected.data
    }

    fn problems(app: &App) -> Vec<AssetProblem> {
        let report = app.world().resource::<AssetReport>();
        report.problems().cloned().collect()
    }

    #[test]
    fn the_file_of_the_winning_mod_is_loaded() {
        let dir = TempDir::new("loader-winner");
        let (low, high) = (texture(10), texture(20));
        let mut app = app(
            &dir,
            &[("Low", &[(FILE, &low)]), ("High", &[(FILE, &high)])],
        );
        let handle = load(&mut app, "Textures\\Made\\UP.dds", TextureKind::Colour);
        settle::<Image>(&mut app);
        assert_eq!(red(&app, &handle), 20);
        assert_eq!(problems(&app), []);
    }

    #[test]
    fn a_frame_takes_no_more_files_than_it_has_time_for_and_the_first_come_first() {
        let dir = TempDir::new("loader-time");
        let paths: Vec<_> = (0..20).map(|at| format!("textures/{at}.dds")).collect();
        let made: Vec<_> = (0..20).map(texture).collect();
        let files = paths.iter().zip(&made);
        let files: Vec<_> = files.map(|(path, file)| (&path[..], &file[..])).collect();
        let mut app = app(&dir, &[("Game", &files), ("Made", &[("a.made", b"a")])]);
        app.add_plugins(ConverterPlugin::<MadeConverter>::default());
        let handles: Vec<Handle<Image>> = paths
            .iter()
            .map(|path| load(&mut app, path, TextureKind::Colour))
            .collect();
        let other = load::<Made>(&mut app, "a.made", ());
        let are_read = |app: &App| {
            let images = &app.world().resource::<Loads<Image>>().loading;
            let made = &app.world().resource::<Loads<Made>>().loading;
            images.iter().all(Loading::is_read) && made.iter().all(Loading::is_read)
        };
        while !are_read(&app) {
            thread::yield_now();
        }

        // A frame without any time takes one of each kind.
        app.insert_resource(Portion::of(Some(Duration::ZERO)));
        for frame in 1..=3 {
            app.update();
            let images = app.world().resource::<Assets<Image>>();
            let there = handles.iter().map(|handle| images.contains(handle));
            let there: Vec<_> = there.collect();
            assert_eq!(there.iter().filter(|there| **there).count(), frame);
            assert!(there[..frame].iter().all(|there| *there), "{there:?}");
            assert_eq!(app.world().resource::<Loads<Image>>().pending(), 20 - frame);
            assert!(app.world().resource::<Assets<Made>>().contains(&other));
        }
        // Without a limit it takes all.
        // What a texture costs later counts, so ten need more than this.
        app.insert_resource(Portion::of(Some(Duration::from_millis(1))));
        app.update();
        assert!((7..17).contains(&app.world().resource::<Loads<Image>>().pending()));
        app.insert_resource(Portion::default());
        app.update();
        assert_eq!(app.world().resource::<Loads<Image>>().pending(), 0);
    }

    #[test]
    fn a_missing_file_gives_a_placeholder_and_a_report() {
        let dir = TempDir::new("loader-missing");
        let mut app = app(&dir, &[("Game", &[])]);
        let handle = load(&mut app, "Textures/Gone.dds", TextureKind::Colour);
        settle::<Image>(&mut app);
        assert!(is_placeholder(&app, &handle));
        let missing = AssetProblem {
            path: "textures/gone.dds".to_owned(),
            from: None,
            reason: AssetError::Missing,
        };
        assert_eq!(problems(&app), [missing]);
    }

    #[test]
    fn a_damaged_file_is_named_with_its_mod() {
        let dir = TempDir::new("loader-damaged");
        let (good, bad) = (texture(10), &texture(20)[..100]);
        let mut app = app(&dir, &[("Good", &[(FILE, &good)]), ("Bad", &[(FILE, bad)])]);
        let handle = load(&mut app, FILE, TextureKind::Colour);
        settle::<Image>(&mut app);
        assert!(is_placeholder(&app, &handle));
        let [problem] = &problems(&app)[..] else {
            panic!("one problem")
        };
        assert_eq!(problem.from.as_ref().unwrap().mod_name, "Bad");
        assert!(matches!(problem.reason, AssetError::Format(_)));
    }

    #[test]
    fn a_text_that_is_no_path_and_a_file_of_another_format_are_refused() {
        let dir = TempDir::new("loader-refused");
        let mut app = app(&dir, &[("Game", &[("textures/a.tga", b"a")])]);
        let handles = ["../a.dds", "textures/a.tga"]
            .map(|path| load::<Image>(&mut app, path, TextureKind::Colour));
        settle::<Image>(&mut app);
        assert!(handles.iter().all(|handle| is_placeholder(&app, handle)));
        let reasons: Vec<_> = problems(&app).into_iter().map(|one| one.reason).collect();
        assert!(matches!(reasons[0], AssetError::Path(_)), "{reasons:?}");
        assert_eq!(reasons[1], AssetError::NoConverter("tga".to_owned()));
    }

    #[test]
    fn a_file_is_one_asset_while_somebody_holds_it_and_is_read_again_after_that() {
        let dir = TempDir::new("loader-once");
        let first = texture(10);
        let mut app = app(&dir, &[("Game", &[(FILE, &first)])]);
        let while_loading = [FILE, "TEXTURES/made/up.dds"]
            .map(|path| load::<Image>(&mut app, path, TextureKind::Colour));
        assert_eq!(while_loading[0], while_loading[1]);
        settle::<Image>(&mut app);
        std::fs::write(dir.path().join("Game").join(FILE), texture(20)).unwrap();
        let loaded = load(&mut app, FILE, TextureKind::Colour);
        assert_eq!(loaded, while_loading[0]);
        assert_eq!(red(&app, &loaded), 10);

        drop((while_loading, loaded));
        app.update();
        let again = load(&mut app, FILE, TextureKind::Colour);
        settle::<Image>(&mut app);
        assert_eq!(red(&app, &again), 20);
    }

    #[test]
    fn an_asset_that_code_made_takes_the_place_of_the_file_while_somebody_holds_it() {
        let dir = TempDir::new("loader-made");
        let file = texture(10);
        let mut app = app(&dir, &[("Game", &[(FILE, &file)])]);
        // Who asked before that and still waits for the file gets it too.
        let waits = load::<Image>(&mut app, FILE, TextureKind::Colour);
        let mut made = Image::placeholder(TextureKind::Colour);
        made.data = Some(vec![77; 4]);
        let mut state = bevy::ecs::system::SystemState::<AssetLoader<Image>>::new(app.world_mut());
        let mut loader = state.get_mut(app.world_mut()).unwrap();
        let made = loader.put("Textures/Made/UP.dds", TextureKind::Colour, made);
        settle::<Image>(&mut app);
        assert_eq!(load(&mut app, FILE, TextureKind::Colour), made);
        assert_eq!(waits, made);
        assert_eq!(red(&app, &made), 77);

        drop((made, waits));
        app.update();
        let again = load(&mut app, FILE, TextureKind::Colour);
        settle::<Image>(&mut app);
        assert_eq!(red(&app, &again), 10);
    }

    #[test]
    fn one_file_for_two_uses_is_two_assets() {
        let dir = TempDir::new("loader-uses");
        let file = texture(10);
        let mut app = app(&dir, &[("Game", &[(FILE, &file)])]);
        let colour = load::<Image>(&mut app, FILE, TextureKind::Colour);
        let values = load::<Image>(&mut app, FILE, TextureKind::Values);
        settle::<Image>(&mut app);
        let images = app.world().resource::<Assets<Image>>();
        let format = |handle| images.get(handle).unwrap().texture_descriptor.format;
        assert_ne!(format(&colour), format(&values));
    }

    #[test]
    fn a_system_can_ask_for_an_asset() {
        let dir = TempDir::new("loader-system");
        let mut app = app(&dir, &[("Game", &[])]);
        app.add_systems(Update, |mut loader: AssetLoader<Image>| {
            loader.load(FILE, TextureKind::Colour);
        });
        app.update();
        settle::<Image>(&mut app);
        assert_eq!(problems(&app).len(), 1);
    }

    /// The file of a triangle with this texture.
    fn model(texture: &str) -> Vec<u8> {
        file(ModelPart {
            textures: vec![texture.to_owned()],
            ..Default::default()
        })
    }

    /// The file of a triangle that is otherwise like this.
    fn file(like: ModelPart) -> Vec<u8> {
        file_of(1, like)
    }

    /// The file of so many such triangles.
    fn file_of(count: usize, like: ModelPart) -> Vec<u8> {
        let part = ModelPart {
            positions: vec![[0.0; 3], [70.0, 0.0, 0.0], [0.0, 70.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            ..like
        };
        let model = nvdata_nif::model::Model {
            parts: vec![part; count],
            left_out: Vec::new(),
        };
        model.to_file().unwrap().write().unwrap()
    }

    /// The parts of a model that was loaded, and how many corners each has.
    fn parts(app: &App, handle: &Handle<Model>) -> (Vec<Part>, Vec<usize>) {
        let models = app.world().resource::<Assets<Model>>();
        let meshes = app.world().resource::<Assets<Mesh>>();
        let parts = models.get(handle).unwrap().parts.clone();
        let corners = |part: &Part| meshes.get(&part.mesh).unwrap().indices().unwrap().len();
        let corners = parts.iter().map(corners).collect();
        (parts, corners)
    }

    #[test]
    fn a_model_comes_with_its_mesh_and_asks_for_its_texture() {
        let dir = TempDir::new("loader-model");
        let (model, texture) = (model("Textures\\Made\\UP.dds"), texture(10));
        let files: &[(&str, &[u8])] = &[("meshes/made/up.nif", &model), (FILE, &texture)];
        let mut app = app(&dir, &[("Game", files)]);
        let handle = load::<Model>(&mut app, "meshes\\made\\up.nif", ());
        settle::<Model>(&mut app);
        settle::<Image>(&mut app);
        let (parts, corners) = parts(&app, &handle);
        assert_eq!(corners, [3]);
        let colour = parts[0].colour.clone().unwrap();
        assert_eq!(red(&app, &colour), 10);
        // Whoever else wants that texture gets the same one.
        assert_eq!(load(&mut app, FILE, TextureKind::Colour), colour);
        assert_eq!(problems(&app), []);
    }

    /// Waits until every file of this kind is read, and runs no update.
    fn read_all<A: EngineAsset>(app: &App) {
        while app.world().resource::<Loads<A>>().reading() > 0 {
            thread::yield_now();
        }
    }

    #[test]
    fn a_model_of_many_parts_comes_over_many_frames_and_is_there_when_it_is_whole() {
        let dir = TempDir::new("loader-in-parts");
        let files: &[(&str, &[u8])] = &[
            ("meshes/large.nif", &file_of(5, ModelPart::default())),
            ("meshes/small.nif", &file_of(1, ModelPart::default())),
        ];
        let mut app = app(&dir, &[("Game", files)]);
        // A frame without any time takes one mesh.
        app.insert_resource(Portion::of(Some(Duration::ZERO)));
        let large = load::<Model>(&mut app, "meshes/large.nif", ());
        let small = load::<Model>(&mut app, "meshes/small.nif", ());
        read_all::<Model>(&app);
        let mut seen = || {
            app.update();
            let models = app.world().resource::<Assets<Model>>();
            let there = [&large, &small].map(|handle| models.contains(handle));
            (app.world().resource::<Assets<Mesh>>().len(), there)
        };
        for meshes in 1..5 {
            assert_eq!(seen(), (meshes, [false; 2]));
        }
        assert_eq!(seen(), (5, [true, false]));
        assert_eq!(seen(), (6, [true; 2]));
        assert_eq!(parts(&app, &large).1, [3; 5]);

        // Nobody waits for it any more when a part of it is there.
        drop(large);
        app.update();
        let again = load::<Model>(&mut app, "meshes/large.nif", ());
        read_all::<Model>(&app);
        app.update();
        drop(again);
        settle::<Model>(&mut app);
        (0..3).for_each(|_| app.update());
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
    }

    #[test]
    fn a_model_with_a_broken_corner_is_shown_without_its_triangle_and_the_report_says_so() {
        let dir = TempDir::new("loader-broken");
        let corners = [[0.0; 3], [70.0, 0.0, 0.0], [0.0, 70.0, 0.0]];
        let part = ModelPart {
            positions: [corners, [[f32::NAN, 0.0, 0.0]; 3]].concat(),
            triangles: vec![[0, 1, 2], [0, 1, 3], [3, 4, 5]],
            ..Default::default()
        };
        let model = nvdata_nif::model::Model {
            parts: vec![part],
            left_out: Vec::new(),
        };
        let model = model.to_file().unwrap().write().unwrap();
        let mut app = app(&dir, &[("Game", &[("meshes/made/up.nif", &model)])]);
        // The same model twice is still one line.
        for _ in 0..2 {
            let handle = load::<Model>(&mut app, "Meshes\\Made\\Up.nif", ());
            settle::<Model>(&mut app);
            assert_eq!(parts(&app, &handle).1, [3]);
        }
        assert_eq!(problems(&app), []);
        let notes: Vec<_> = app.world().resource::<AssetReport>().notes().collect();
        let [note] = notes[..] else {
            panic!("{notes:?}")
        };
        assert_eq!(note.path, "meshes/made/up.nif");
        assert_eq!(note.from.as_ref().unwrap().mod_name, "Game");
        assert!(note.text.contains("without 2 of its triangles"), "{note:?}");
    }

    /// A part with all six textures and the flags without which nobody looks at them.
    fn with_every_slot() -> Vec<u8> {
        use nvdata_nif::surface::{Shader, ShaderFlag, Surface};
        let mut shader = Shader::default();
        for flag in [ShaderFlag::PARALLAX, ShaderFlag::ENVIRONMENT] {
            shader.flags = shader.flags.with(flag);
        }
        file(ModelPart {
            normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
            tangents: Some(nvdata_nif::model::Tangents {
                across: vec![[1.0, 0.0, 0.0]; 3],
                down: vec![[0.0, 1.0, 0.0]; 3],
            }),
            textures: (0..6)
                .map(|slot| format!("Textures\\Made\\{slot}.dds"))
                .collect(),
            surface: Some(Surface {
                shader: Some(shader),
                ..Surface::default()
            }),
            ..Default::default()
        })
    }

    /// Six sides of one pixel, each with this value in red.
    fn surroundings(red: u32) -> Vec<u8> {
        let mut file = texture(red);
        // The bit for a cube and those for its sides.
        file[112..116].copy_from_slice(&0xfe00_u32.to_le_bytes());
        let side = file[128..].to_vec();
        (0..5).for_each(|_| file.extend_from_slice(&side));
        file
    }

    #[test]
    fn a_model_with_every_slot_arrives_with_every_slot() {
        let dir = TempDir::new("loader-slots");
        let mut files = vec![("meshes/made.nif".to_owned(), with_every_slot())];
        files.extend((0..6).map(|slot| {
            let made = if slot == 4 {
                surroundings(slot)
            } else {
                texture(slot)
            };
            (format!("textures/made/{slot}.dds"), made)
        }));
        let files: Vec<_> = files
            .iter()
            .map(|(name, file)| (&name[..], &file[..]))
            .collect();
        let loaded = |app: &mut App| {
            let handle = load::<Model>(app, "meshes/made.nif", ());
            settle::<Model>(app);
            settle::<Image>(app);
            (parts(app, &handle).0.remove(0), handle)
        };
        let has_tangents = |app: &App, part: &Part| {
            let mesh = app.world().resource::<Assets<Mesh>>().get(&part.mesh);
            mesh.unwrap().contains_attribute(Mesh::ATTRIBUTE_TANGENT)
        };

        // Without a backend that looks at them, only the colours are loaded, and the report has the rest.
        let mut app = app(&dir, &[("Game", &files)]);
        let (part, handle) = loaded(&mut app);
        let images = part.material.textures.iter();
        let there: Vec<_> = images.map(|texture| texture.image.is_some()).collect();
        assert_eq!(there, [true, false, false, false, false, false]);
        assert_eq!(part.material.textures[0].image, part.colour);
        let gaps: Vec<_> = app.world().resource::<AssetReport>().gaps().collect();
        let once = crate::GapCount { files: 1, times: 1 };
        let expected = [
            Feature::Parallax,
            Feature::Mirror,
            Feature::Directions,
            Feature::Glow,
        ];
        assert_eq!(gaps, expected.map(|feature| (feature.name(), once)));
        assert!(!has_tangents(&app, &part));

        drop((handle, part));
        app.update();
        app.insert_resource(DrawnFeatures(Features::all()));
        let (part, _handle) = loaded(&mut app);
        for (slot, made) in part.material.textures.iter().enumerate() {
            let handle = made.image.as_ref().unwrap();
            assert_eq!(usize::from(red(&app, handle)), slot);
            let images = app.world().resource::<Assets<Image>>();
            let about = &images.get(handle).unwrap().texture_descriptor;
            assert_eq!(about.format.is_srgb(), [0, 2, 4].contains(&slot));
            let sides = if slot == 4 { 6 } else { 1 };
            assert_eq!(about.size.depth_or_array_layers, sides);
        }
        assert_eq!(part.material.textures.len(), 6);
        assert!(has_tangents(&app, &part));
        assert_eq!(problems(&app), []);
    }

    #[test]
    fn a_model_that_is_missing_or_damaged_is_a_cube_and_one_without_its_texture_is_there() {
        let dir = TempDir::new("loader-model-placeholder");
        let whole = model("textures/gone.dds");
        let files: &[(&str, &[u8])] = &[
            ("meshes/whole.nif", &whole),
            ("meshes/damaged.nif", &whole[..whole.len() - 9]),
        ];
        let mut app = app(&dir, &[("Game", files)]);
        let handles = ["meshes/gone.nif", "meshes/damaged.nif", "meshes/whole.nif"]
            .map(|path| load::<Model>(&mut app, path, ()));
        settle::<Model>(&mut app);
        settle::<Image>(&mut app);
        let corners = handles.each_ref().map(|handle| parts(&app, handle).1);
        assert_eq!(corners, [[36], [36], [3]]);
        let texture = parts(&app, &handles[2]).0[0].colour.clone().unwrap();
        assert!(is_placeholder(&app, &texture));
        let mut told: Vec<_> = problems(&app).into_iter().map(|one| one.path).collect();
        told.sort();
        let expected = ["meshes/damaged.nif", "meshes/gone.nif", "textures/gone.dds"];
        assert_eq!(told, expected);
    }

    /// SYNTHETIC. An asset that is made in steps. Its file has the minutes of a step and how many there are.
    #[derive(Asset, TypePath)]
    struct Steps {
        each: Duration,
        left: u8,
    }

    impl EngineAsset for Steps {
        type Kind = ();
        type Needs = ();
        fn placeholder((): ()) -> Self {
            unreachable!("all files are there")
        }
        fn later(&self) -> Duration {
            self.each
        }
        fn complete_in_parts(&mut self, (): &mut (), frame: &Taking) -> bool {
            while self.left > 0 && !frame.is_over() {
                frame.costs(self.each);
                self.left -= 1;
            }
            self.left == 0
        }
    }

    struct StepsConverter;

    impl Converter for StepsConverter {
        const EXTENSION: &'static str = "steps";
        type Out = Steps;
        fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Steps, String> {
            let each = Duration::from_mins(bytes[0].into());
            Ok(Steps {
                each,
                left: bytes[1],
            })
        }
    }

    #[test]
    fn what_was_begun_goes_on_before_all_others() {
        let dir = TempDir::new("loader-goes-on");
        let files: &[(&str, &[u8])] = &[
            ("quick.steps", &[10, 1]),
            ("waits.steps", &[55, 1]),
            ("long.steps", &[30, 4]),
        ];
        let mut app = app(&dir, &[("Game", files)]);
        app.add_plugins(ConverterPlugin::<StepsConverter>::default())
            .insert_resource(Portion::of(Some(Duration::from_hours(1))));
        let handles = files.iter().map(|(path, _)| load(&mut app, path, ()));
        let handles: Vec<Handle<Steps>> = handles.collect();
        read_all::<Steps>(&app);
        let mut there = || {
            app.world_mut()
                .resource_mut::<Portion>()
                .renews(Some(Duration::from_hours(1)));
            app.update();
            let steps = app.world().resource::<Assets<Steps>>();
            handles
                .iter()
                .map(|one| steps.contains(one))
                .collect::<Vec<_>>()
        };
        // The second does not fit into the rest of the hour, but a step of the third does.
        assert_eq!(there(), [true, false, false]);
        assert_eq!(there(), [true, false, true]);
        assert_eq!(there(), [true, true, true]);
    }

    /// SYNTHETIC. An asset of a made-up format that says where it was made, and whose converter
    /// panics on an empty file.
    #[derive(Asset, TypePath)]
    struct Made(Option<ThreadId>);

    impl EngineAsset for Made {
        type Kind = ();
        type Needs = ();
        fn placeholder((): ()) -> Self {
            Self(None)
        }
    }

    struct MadeConverter;

    impl Converter for MadeConverter {
        const EXTENSION: &'static str = "made";
        type Out = Made;
        fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Made, String> {
            assert!(!bytes.is_empty(), "a mistake in the converter");
            Ok(Made(Some(thread::current().id())))
        }
    }

    fn with_made(dir: &TempDir) -> App {
        let mut app = app(dir, &[("Game", &[("a.made", b"a"), ("empty.made", b"")])]);
        app.init_asset::<Made>()
            .add_plugins(ConverterPlugin::<MadeConverter>::default());
        app
    }

    #[test]
    fn a_file_is_read_away_from_the_thread_that_draws() {
        let dir = TempDir::new("loader-thread");
        let mut app = with_made(&dir);
        let handle = load::<Made>(&mut app, "a.made", ());
        settle::<Made>(&mut app);
        let made = app.world().resource::<Assets<Made>>();
        let reader = made.get(&handle).unwrap().0.unwrap();
        assert_ne!(reader, thread::current().id());
    }

    #[test]
    fn a_converter_that_panics_costs_one_asset_and_not_the_game() {
        let dir = TempDir::new("loader-panic");
        let mut app = with_made(&dir);
        let broken = load::<Made>(&mut app, "empty.made", ());
        let whole = load::<Made>(&mut app, "a.made", ());
        settle::<Made>(&mut app);
        let made = app.world().resource::<Assets<Made>>();
        assert!(made.get(&broken).unwrap().0.is_none());
        assert!(made.get(&whole).unwrap().0.is_some());
        assert_eq!(problems(&app)[0].reason, AssetError::Crashed);
    }
}
