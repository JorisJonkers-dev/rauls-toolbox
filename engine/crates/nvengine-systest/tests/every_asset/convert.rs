// SPDX-License-Identifier: GPL-3.0-only

//! What the engine makes of the bytes of one file, with the same converters that it uses in play, in words of this
//! program: the text of a converter can quote the file.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::app::App;
use bevy::asset::{Asset, Assets, Handle};
use bevy::ecs::system::SystemState;
use bevy::reflect::TypePath;
use nvdata_nif::NifFile;
use nvdata_nif::figure::Figure;
use nvdata_nif::model::{Model, Why};
use nvdata_nif::motion::{Motion, Movement};
use nvdata_nif::solid::SolidModel;
use nvdata_testkit::{TempDir, write_file};
use nvdata_vfs::VPath;
use nvengine_assets::material::TextureRole;
use nvengine_assets::{
    AssetLoader, AssetPlugins, AssetSource, ConvertCtx, Converter, ConverterPlugin, DdsConverter,
    EngineAsset, Feature, Features, GameFiles, KfConverter, Layers, Material, NifConverter,
    SkeletonConverter, SkinConverter, TextureKind,
};
use nvengine_audio::SoundConverter;

use super::menus;

/// Why the engine does not make something, in words of this program.
pub type Refused = &'static str;

/// Files that the engine makes something of.
#[derive(Debug, Clone, Copy)]
pub struct Kind {
    pub extension: &'static str,
    /// What the engine makes of every such file.
    pub what: &'static str,
}

const KINDS: [Kind; 7] = [
    Kind {
        extension: "nif",
        what: "the picture of a model",
    },
    Kind {
        extension: "kf",
        what: "an animation of bones",
    },
    Kind {
        extension: "dds",
        what: "a texture",
    },
    Kind {
        extension: "wav",
        what: "a sound",
    },
    Kind {
        extension: "ogg",
        what: "a sound",
    },
    Kind {
        extension: "mp3",
        what: "a sound",
    },
    Kind {
        extension: menus::EXTENSION,
        what: "the tiles of a menu",
    },
];

/// A texture that a part mirrors. Besides being a texture as any other it has to have six sides.
pub const SURROUNDINGS: Kind = Kind {
    extension: "dds",
    what: "the surroundings that a part mirrors",
};

/// The kind of a file, when the engine makes something of it. Outside of their folder no file is a menu.
pub fn kind_of(path: &VPath) -> Option<Kind> {
    let (_, extension) = path.as_str().rsplit_once('.')?;
    let mut kinds = KINDS.into_iter();
    let kind = kinds.find(|kind| kind.extension.eq_ignore_ascii_case(extension))?;
    (kind.extension != menus::EXTENSION || menus::is_in_their_folder(path)).then_some(kind)
}

/// Whether the engine makes a model of a file. Trees have another kind.
pub fn is_model(path: &VPath) -> bool {
    kind_of(path).is_some_and(|kind| kind.extension == "nif")
}

/// What came of one file.
#[derive(Debug, Default)]
pub struct Looked {
    /// What the engine makes of it, the main thing first.
    pub made: Vec<(&'static str, Result<(), Refused>)>,
    /// What is in the file and the engine does not use, and why, with how many times. None of it is an error, and the
    /// engine tells nobody.
    pub unused: BTreeMap<(&'static str, &'static str), u64>,
    /// How much of its parts a picture shows, with how many of them.
    pub parts: BTreeMap<&'static str, u64>,
    /// The textures that its parts name and look at.
    pub textures: Vec<Texture>,
}

/// A texture of a part.
#[derive(Debug)]
pub struct Texture {
    pub path: String,
    /// What it is for, in words of this program.
    pub what: &'static str,
    pub kind: TextureKind,
}

const fn purpose(role: TextureRole) -> &'static str {
    match role {
        TextureRole::Colour => "the texture with the colours of a part",
        TextureRole::Direction => "the texture with the directions of a part",
        TextureRole::Glow => "the texture with the glow of a part",
        TextureRole::Skin => "the texture with the skin of a part",
        TextureRole::Hair => "the texture with the hair of a part",
        TextureRole::Height => "the texture with the height of a part",
        TextureRole::Surroundings => "the texture with the surroundings of a part",
        TextureRole::MirrorMask => "the texture with the mask of the surroundings of a part",
    }
}

/// What the backend that draws the game draws beyond a plain picture: `DRAWN` in `src/surface.rs` of `nvengine-render-wgpu`.
/// This crate does not link that backend.
const DRAWN: [Feature; 13] = [
    Feature::Directions,
    Feature::Gloss,
    Feature::Glow,
    Feature::OutsideGlow,
    Feature::Alpha,
    Feature::Mixture,
    Feature::CutAndMixture,
    Feature::ViewFade,
    Feature::Decal,
    Feature::MovingTexture,
    Feature::Mirror,
    Feature::Facing,
    Feature::VertexNoAlpha,
];

const NOT_YET: &str = "the engine does not use it yet";
pub const BY_READER: Refused = "the reader of its format refuses it";
/// A converter has a new reason that is not in [`REASONS`].
pub const ANOTHER: Refused = "another reason";

/// The reasons of the engine itself, by what stands in the text of the converter.
const REASONS: &[(&str, Refused)] = &[
    ("too far away", "something in it is too far away"),
    ("has more than", "it has more than the engine has room for"),
    ("the file has no bones", "it has no bones"),
    (
        "comes before the one above it",
        "a bone comes before the one above it",
    ),
    ("the file has no animation", "there is no animation in it"),
    (
        "nothing to hear in the file",
        "there is nothing to hear in it",
    ),
    ("no sound in the file", "there is no sound in it"),
    ("the file is no sound", "it is of another format"),
    (
        "does not say how fast it plays",
        "it does not say how fast it plays",
    ),
    ("samples per second", "it plays at an unusual speed"),
    (
        "the engine reads one or two",
        "it has more than two channels",
    ),
    ("cannot be decoded", "its kind of sound is not known"),
    ("the sound is longer than", "it is too long"),
    ("it has one side", "it has one side and not six"),
    ("some of the six sides", "some of its six sides are missing"),
    ("are not square", "its sides are not square"),
    (
        "ends before the sixth side",
        "it is cut off before its sixth side",
    ),
];

fn reason(text: &str, read: bool) -> Refused {
    if !read {
        return BY_READER;
    }
    let mut reasons = REASONS.iter();
    let known = reasons.find(|(words, _)| text.contains(words));
    known.map_or(ANOTHER, |(_, reason)| reason)
}

/// What a converter wants to know besides the bytes. Only the engine makes it.
#[derive(Debug, Clone, Copy)]
pub struct Contexts {
    plain: ConvertCtx<()>,
    textures: ConvertCtx<TextureKind>,
    surroundings: ConvertCtx<TextureKind>,
}

/// A converter of this test that keeps what the engine gives it.
macro_rules! asks {
    ($name:ident, $kind:ty, $extension:literal) => {
        #[derive(Asset, TypePath)]
        struct $name(Option<ConvertCtx<$kind>>);

        impl EngineAsset for $name {
            type Kind = $kind;
            type Needs = ();

            fn placeholder(_: $kind) -> Self {
                Self(None)
            }
        }

        impl Converter for $name {
            const EXTENSION: &'static str = $extension;
            type Out = Self;

            fn convert(_: &[u8], ctx: &ConvertCtx<$kind>) -> Result<Self, String> {
                Ok(Self(Some(*ctx)))
            }
        }
    };
}

asks!(Plain, (), "plain");
asks!(Texel, TextureKind, "texture");

impl Contexts {
    /// Lets the engine load two made-up files with converters of this test, without a window.
    pub fn get() -> Self {
        let dir = TempDir::new("every-asset");
        write_file(dir.path(), "made.plain", b"made up");
        write_file(dir.path(), "made.texture", b"made up");
        let source = AssetSource::mount(&Layers {
            folders: vec![("made".to_owned(), dir.path().to_path_buf())],
            ..Layers::default()
        });
        let mut app = App::new();
        app.add_plugins(AssetPlugins)
            .add_plugins(ConverterPlugin::<Plain>::default())
            .add_plugins(ConverterPlugin::<Texel>::default())
            .insert_resource(GameFiles(Arc::new(source)));
        let plain = loaded::<Plain>(&mut app, "made.plain", ());
        let plain = app.world().resource::<Assets<Plain>>().get(&plain);
        let plain = plain.unwrap().0.expect("the engine read the file");
        let mut texture = |kind| {
            let handle = loaded::<Texel>(&mut app, "made.texture", kind);
            let made = app.world().resource::<Assets<Texel>>().get(&handle);
            made.unwrap().0.expect("the engine read the file")
        };
        Self {
            plain,
            textures: texture(TextureKind::Colour),
            surroundings: texture(TextureKind::Surroundings),
        }
    }

    /// For a file of which nothing else has to be known.
    pub const fn plain(self) -> ConvertCtx<()> {
        self.plain
    }

    /// The same, for textures that a part mirrors.
    pub const fn of_surroundings(self) -> Self {
        Self {
            textures: self.surroundings,
            ..self
        }
    }
}

/// Asks for a file and waits until it is there.
fn loaded<A: EngineAsset>(app: &mut App, path: &str, kind: A::Kind) -> Handle<A> {
    let mut state = SystemState::<AssetLoader<A>>::new(app.world_mut());
    let handle = state.get_mut(app.world_mut()).unwrap().load(path, kind);
    while !app.world().resource::<Assets<A>>().contains(&handle) {
        app.update();
        std::thread::yield_now();
    }
    handle
}

impl Looked {
    /// Nothing came of the main thing.
    pub fn refused(kind: Kind, why: Refused) -> Self {
        Self {
            made: vec![(kind.what, Err(why))],
            ..Self::default()
        }
    }

    /// Adds what a converter made. `read` says whether the reader of `nvdata` takes the file.
    fn add<T>(&mut self, what: &'static str, made: Result<T, String>, read: bool) {
        let made = made.map(drop).map_err(|text| reason(&text, read));
        self.made.push((what, made));
    }

    pub fn unused(&mut self, what: &'static str, why: &'static str, times: usize) {
        *self.unused.entry((what, why)).or_insert(0) += times as u64;
    }

    /// Counts what a picture shows of a part, and what the part has besides that.
    fn part(&mut self, material: &Material) {
        let drawn: Features = DRAWN.into_iter().collect();
        let left = material.features().without(drawn);
        let shown = if left.is_empty() {
            "all that its file says"
        } else {
            "less than its file says"
        };
        *self.parts.entry(shown).or_insert(0) += 1;
        for feature in left.iter() {
            self.unused(feature.name(), NOT_YET, 1);
        }
        let textures = material.textures.iter();
        let textures = textures.filter(|texture| material.looks_at(texture.role));
        self.textures.extend(textures.map(|texture| Texture {
            path: texture.path.clone(),
            what: purpose(texture.role),
            kind: texture.kind,
        }));
    }
}

/// Makes everything of a file but of a menu, which [`menus::look`] looks at.
pub fn look(kind: Kind, path: &VPath, bytes: &[u8], contexts: Contexts) -> Looked {
    let mut looked = Looked::default();
    let plain = contexts.plain;
    match kind.extension {
        "nif" => model(&mut looked, kind, path, bytes, plain),
        "kf" => animation(&mut looked, kind, bytes, plain),
        "dds" => {
            let made = DdsConverter::convert(bytes, &contexts.textures);
            // Only the engine asks for the surroundings, so what names them is not said by the reader.
            let sides = made
                .as_ref()
                .is_err_and(|text| text.contains("surroundings"));
            looked.add(kind.what, made, sides);
        }
        "wav" => looked.add(kind.what, SoundConverter::<0>::convert(bytes, &plain), true),
        "ogg" => looked.add(kind.what, SoundConverter::<1>::convert(bytes, &plain), true),
        _ => looked.add(kind.what, SoundConverter::<2>::convert(bytes, &plain), true),
    }
    looked
}

fn model(looked: &mut Looked, kind: Kind, path: &VPath, bytes: &[u8], plain: ConvertCtx<()>) {
    let file = NifFile::read_ignoring_trailing_bytes(bytes).ok();
    let model = file.as_ref().and_then(|file| Model::of(file).ok());
    let has_skin = |model: &Model| model.left_out.iter().any(|one| one.why == Why::Skin);
    let has_skin = model.as_ref().is_some_and(has_skin);
    let is_skeleton = is_skeleton(path);
    let figure = file.as_ref().filter(|_| has_skin || is_skeleton);
    let skins = figure.and_then(|file| Figure::of(file).ok());
    let figure = skins.is_some();

    let made = NifConverter::convert(bytes, &plain);
    looked.add(kind.what, made, model.is_some() && (figure || !has_skin));
    if has_skin {
        let made = SkinConverter::convert(bytes, &plain);
        looked.add("a model that bones move", made, figure);
    }
    if is_skeleton {
        let made = SkeletonConverter::convert(bytes, &plain);
        looked.add("a skeleton, in a file named so", made, figure);
    }

    let skinned = skins.iter().flat_map(|figure| &figure.parts);
    let skinned = skinned.filter(|part| part.skin.is_some() && !part.hidden);
    let parts = model.iter().flat_map(|model| &model.parts);
    for part in parts.chain(skinned.map(|part| &part.part)) {
        looked.part(&Material::of(part));
    }
    if let Some(file) = &file {
        let bodies = SolidModel::of(file).map_or(0, |solid| solid.bodies.len());
        looked.unused("a body that is solid", NOT_YET, bodies);
        let sequences = Motion::of(file).map_or(0, |motion| motion.sequences.len());
        looked.unused("an animation in a model", NOT_YET, sequences);
    }
}

/// Whether a file has the name that the skeletons of the game have.
fn is_skeleton(path: &VPath) -> bool {
    let name = path.as_str().rsplit(['\\', '/']).next();
    let start = name.and_then(|name| name.get(.."skeleton".len()));
    start.is_some_and(|start| start.eq_ignore_ascii_case("skeleton"))
}

fn animation(looked: &mut Looked, kind: Kind, bytes: &[u8], plain: ConvertCtx<()>) {
    let motion = Motion::read(bytes);
    looked.add(
        kind.what,
        KfConverter::convert(bytes, &plain),
        motion.is_ok(),
    );
    let sequences = motion.map_or_else(|_| Vec::new(), |motion| motion.sequences);
    let more = sequences.len().saturating_sub(1);
    looked.unused("an animation after the first one", NOT_YET, more);
    let tracks = sequences.iter().take(1).flat_map(|one| &one.tracks);
    let others = tracks.filter(|track| {
        let bone = matches!(track.movement, Some(Movement::Transform(_)));
        !(bone && track.target.property.is_empty())
    });
    looked.unused("a track that moves no bone", NOT_YET, others.count());
}
