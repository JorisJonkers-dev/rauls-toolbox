// SPDX-License-Identifier: GPL-3.0-only

//! Many textures on one: the pages.
//!
//! A town has thousands of textures, and all of them are in one list that every material shares. The processor looks at each
//! entry of that list again in every pass, so the list was the largest part of the work of a frame. Textures of the same size,
//! format and number of levels are the layers of one texture here, a **page**, and the list has the pages.
//!
//! [`table`] knows which texture is where. The rest is this file:
//!
//! - A texture that comes from a file or is made by the engine goes on a page before Bevy sees it. Bevy still finds a picture of
//!   its own there, which shows the one layer, so menus, particles, plants and water know nothing of pages.
//! - While somebody plays, a thread beside the picture makes the page and gets the texture ready, and the frame only hands it over.
//!   A frame hands over no more bytes than Bevy lets it (`RenderAssetBytesPerFrame`). Without such a limit, as for a picture that
//!   has to be the same in every run, a texture is there in the frame in which it came.
//! - A material of this crate says which textures it has ([`OnPages`]), and gets the pages and the layers of them. Textures
//!   that are on no page, such as what a camera draws on, are a page with one layer.

mod table;

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use bevy::app::App;
use bevy::asset::{AssetId, Handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::image::{Image, ImageSampler};
use bevy::render::render_asset::{ExtractedAssets, RenderAssetBytesPerFrameLimiter, RenderAssets};
use bevy::render::render_resource::{
    BindGroupBuilder, Buffer, BufferDescriptor, BufferUsages, CommandEncoder,
    CommandEncoderDescriptor, DefaultImageSampler, Extent3d, Origin3d, Sampler, SamplerBindingType,
    TexelCopyBufferInfo, TexelCopyBufferLayout, TexelCopyTextureInfo, Texture, TextureAspect,
    TextureDescriptor, TextureDimension, TextureId, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewDimension, UnpreparedBindingResource,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::texture::{FallbackImage, GpuImage};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::tasks::{IoTaskPool, Task, block_on};
use nvengine_wgpu_seam::Samplers;
use wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;

use table::{Kind, Level, New, Spot, Table};

/// The number of the layer of a texture that is not there.
const NONE: u32 = u32::MAX;

/// The pages on the graphics card, in the app that draws.
#[derive(Resource, Default)]
// state: presentation
pub struct Pages {
    table: Table,
    made: HashMap<u32, Arc<Page>>,
    /// Textures that a thread gets ready, or that are ready and found no time in their frame.
    coming: Vec<Coming>,
    /// What a material sees of a texture that is on no page.
    alone: Mutex<HashMap<AssetId<Image>, (TextureId, TextureView)>>,
}

/// A page, from when its number is given out. Whoever needs it first makes it.
struct Page {
    kind: Kind,
    layers: u32,
    /// The texture, and what shows all of its layers.
    made: OnceLock<(Texture, TextureView)>,
}

struct Coming {
    texture: AssetId<Image>,
    bytes: usize,
    task: Task<Ready>,
}

/// A texture that only has to be handed over.
struct Ready {
    image: GpuImage,
    page: Arc<Page>,
    layer: u32,
    /// Its bytes, where the graphics card finds them.
    bytes: Buffer,
}

/// What of a texture a material binds.
pub struct Picture<'a> {
    /// The number of the texture in the bindings.
    pub texture: u32,
    /// The number of the sampler that Bevy's own material has for it.
    pub sampler: Option<u32>,
    pub image: Option<&'a Handle<Image>>,
}

/// The pages, for a material that is about to be bound.
pub struct Here<'a> {
    pages: &'a Pages,
    pub images: &'a RenderAssets<GpuImage>,
}

impl Here<'_> {
    /// The layer of a texture on its page. It is [`NONE`] for no texture.
    pub fn layer(&self, image: Option<&Handle<Image>>) -> u32 {
        image
            .and_then(|image| self.find(image))
            .map_or(NONE, |(_, layer, _)| layer)
    }

    /// The page of a texture that the graphics card has, the layer, and how it is read.
    fn find(&self, image: &Handle<Image>) -> Option<(TextureView, u32, Sampler)> {
        let texture = image.id();
        let image = self.images.get(texture)?;
        let sampler = image.sampler.clone();
        if let Some(Spot { page, layer }) = self.pages.table.spot(texture)
            && let Some(page) = self.pages.made.get(&page)
            && let Some((page, view)) = page.made.get()
            && page.id() == image.texture.id()
        {
            return Some((view.clone(), layer, sampler));
        }
        let alone = self.pages.alone.lock();
        let mut alone = alone.unwrap_or_else(PoisonError::into_inner);
        let (of, view) = alone
            .entry(texture)
            .or_insert_with(|| (image.texture.id(), whole(&image.texture)));
        if *of != image.texture.id() {
            (*of, *view) = (image.texture.id(), whole(&image.texture));
        }
        Some((view.clone(), 0, sampler))
    }

    /// Puts the page of a texture in the place of the texture.
    fn put(&self, picture: &Picture<'_>, output: &mut BindGroupBuilder) {
        let Some((view, _, sampler)) = picture.image.and_then(|image| self.find(image)) else {
            return;
        };
        let view = UnpreparedBindingResource::TextureView(TextureViewDimension::D2Array, view);
        let sampler = UnpreparedBindingResource::Sampler(SamplerBindingType::Filtering, sampler);
        let texture = (Some(picture.texture), view);
        for (number, resource) in [texture, (picture.sampler, sampler)] {
            if let Some(number) = number {
                let all = &mut output.binding_resources.0;
                let place = all.iter_mut().find(|(at, _)| *at == number);
                place
                    .expect("the material has a binding with this number")
                    .1 = resource;
            }
        }
    }
}

/// All layers of a texture.
fn whole(texture: &Texture) -> TextureView {
    texture.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..TextureViewDescriptor::default()
    })
}

/// What Bevy hands over to a material that is made for the graphics card, and the pages.
pub type Param = (SRes<Pages>, FromBevy);
pub type FromBevy = (
    SRes<RenderAssets<GpuImage>>,
    SRes<FallbackImage>,
    SRes<RenderAssets<GpuShaderBuffer>>,
);

/// A material whose textures are on pages. [`bind_on_pages`] does the rest.
pub trait OnPages {
    /// What the graphics card gets, as Bevy makes it of a struct: the textures as they are by themselves, and the numbers of
    /// their layers.
    type Bound;

    fn bound(&self, here: &Here<'_>) -> Self::Bound;

    /// The textures, which get their pages after that.
    fn pictures(&self) -> impl Iterator<Item = Picture<'_>>;
}

impl Pages {
    /// The pages, as a material finds them.
    pub fn here<'a>(&'a self, images: &'a RenderAssets<GpuImage>) -> Here<'a> {
        Here {
            pages: self,
            images,
        }
    }
}

/// Puts the pages of a material into what Bevy has made of it.
pub fn put(material: &impl OnPages, here: &Here<'_>, output: &mut BindGroupBuilder) {
    for picture in material.pictures() {
        here.put(&picture, output);
    }
}

/// Has a material bound by its [`OnPages`]. `$key` is that by which its shaders differ.
macro_rules! bind_on_pages {
    ($material:ty, $key:ty) => {
        impl bevy::render::render_resource::AsBindGroup for $material {
            type Data = $key;
            type Param = $crate::pages::Param;

            fn bindless_slot_count()
            -> Option<bevy::render::render_resource::BindlessSlabResourceLimit> {
                <Self as $crate::pages::OnPages>::Bound::bindless_slot_count()
            }

            fn bindless_supported(device: &bevy::render::renderer::RenderDevice) -> bool {
                <Self as $crate::pages::OnPages>::Bound::bindless_supported(device)
            }

            fn label() -> &'static str {
                <Self as $crate::pages::OnPages>::Bound::label()
            }

            fn bind_group_data(&self) -> $key {
                self.into()
            }

            fn build_bind_group(
                &self,
                layout: &bevy::render::render_resource::BindGroupLayout,
                device: &bevy::render::renderer::RenderDevice,
                (pages, given): &mut bevy::ecs::system::SystemParamItem<'_, '_, Self::Param>,
                force_no_bindless: bool,
                output: &mut bevy::render::render_resource::BindGroupBuilder,
            ) -> Result<(), bevy::render::render_resource::AsBindGroupError> {
                let bound = $crate::pages::OnPages::bound(self, &pages.here(&given.0));
                bound.build_bind_group(layout, device, given, force_no_bindless, output)?;
                $crate::pages::put(self, &pages.here(&given.0), output);
                Ok(())
            }

            fn bind_group_layout_entries(
                device: &bevy::render::renderer::RenderDevice,
                force_no_bindless: bool,
            ) -> Vec<bevy::render::render_resource::BindGroupLayoutEntry> {
                <Self as $crate::pages::OnPages>::Bound::bind_group_layout_entries(
                    device,
                    force_no_bindless,
                )
            }

            fn bindless_descriptor() -> Option<bevy::render::render_resource::BindlessDescriptor> {
                <Self as $crate::pages::OnPages>::Bound::bindless_descriptor()
            }
        }
    };
}
pub(crate) use bind_on_pages;

/// Says which images the graphics card got, so that whoever must not show a gap waits until then.
#[derive(Resource)]
// state: presentation
pub struct OnTheCard {
    said: Mutex<Sender<AssetId<Image>>>,
}

impl OnTheCard {
    /// The card got this image.
    fn got(&self, one: AssetId<Image>) {
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = said.send(one);
    }
}

/// Adds the pages to the app that draws.
pub fn add(app: &mut App) {
    let (said, hears) = mpsc::channel::<AssetId<Image>>();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_resource::<Pages>()
            .insert_resource(OnTheCard {
                said: Mutex::new(said),
            })
            .add_systems(RenderStartup, begin)
            .add_systems(
                Render,
                // The materials get their pages in PrepareAssets, so every texture has to be on
                // its page before any of that begins.
                lay.after(RenderSystems::ExtractCommands)
                    .before(RenderSystems::PrepareAssets),
            );
        // Whoever draws far below what is near waits until the card has what is near, so that never a hole is between them.
        app.insert_resource(nvengine_render::OnTheCard::hears(hears));
    }
}

/// Another graphics card has none of the pages of the last one.
fn begin(mut pages: ResMut<'_, Pages>) {
    *pages = Pages::default();
}

/// How the app that draws hands a texture to the graphics card.
#[derive(SystemParam)]
struct Card<'w> {
    device: Res<'w, RenderDevice>,
    queue: Res<'w, RenderQueue>,
    samplers: ResMut<'w, Samplers>,
    usual: Res<'w, DefaultImageSampler>,
    limit: Res<'w, RenderAssetBytesPerFrameLimiter>,
}

/// Lays the textures that came on their pages, and forgets those that went. What is no texture for a page is left to Bevy.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn lay(
    mut came: ResMut<'_, ExtractedAssets<GpuImage>>,
    mut images: ResMut<'_, RenderAssets<GpuImage>>,
    mut pages: ResMut<'_, Pages>,
    mut card: Card<'_>,
    on_the_card: Res<'_, OnTheCard>,
) {
    let pages = &mut *pages;
    let gone = |id: &AssetId<Image>| came.removed.contains(id) || came.added.contains(id);
    pages.coming.retain(|coming| !gone(&coming.texture));
    let alone = pages.alone.get_mut();
    let alone = alone.unwrap_or_else(PoisonError::into_inner);
    for id in &came.removed {
        alone.remove(id);
        for page in pages.table.leave(*id) {
            pages.made.remove(&page);
        }
    }
    let is_at_once = card.limit.max_bytes.is_none();
    let mut copies = None;
    for (id, image) in std::mem::take(&mut came.extracted) {
        let Some(kind) = kind(&image) else {
            if pages.table.spot(id).is_some() {
                // Bevy would write the new picture over the first layer of the page.
                images.remove(id);
            }
            came.extracted.push((id, image));
            // Bevy puts it on the card right after this, in the same frame.
            on_the_card.got(id);
            continue;
        };
        let was_seen = images.remove(id).is_some();
        let bytes = image.data.as_ref().map_or(0, Vec::len);
        let ready = pages.ready(id, kind, image, &mut card);
        // A film would flicker if its next picture came later.
        if is_at_once || was_seen {
            images.insert(id, ready().sent(&card, bytes, &mut copies));
            on_the_card.got(id);
        } else {
            pages.coming.push(Coming {
                texture: id,
                bytes,
                task: IoTaskPool::get().spawn(async move { ready() }),
            });
        }
    }
    // As with Bevy, the first texture of a frame always goes, however large it is.
    let ready = pages.coming.extract_if(.., |coming| {
        coming.task.is_finished() && (is_at_once || card.has_time())
    });
    for Coming {
        texture,
        bytes,
        task,
    } in ready
    {
        images.insert(texture, block_on(task).sent(&card, bytes, &mut copies));
        on_the_card.got(texture);
    }
    if let Some(copies) = copies {
        card.queue.submit([copies.finish()]);
    }
}

/// A texture in the hands of whoever gets it ready.
struct Given {
    layer: u32,
    image: Image,
    sampler: Sampler,
    device: RenderDevice,
}

impl Pages {
    /// Gives a texture its place. What comes back makes it ready there, on whatever thread it is called.
    fn ready(
        &mut self,
        texture: AssetId<Image>,
        kind: Kind,
        image: Image,
        card: &mut Card<'_>,
    ) -> impl FnOnce() -> Ready + Send + 'static {
        let (spot, new) = self.table.take(texture, kind);
        if let Some(New { page, layers }) = new {
            let made = OnceLock::new();
            self.made
                .insert(page, Arc::new(Page { kind, layers, made }));
        }
        let page = Arc::clone(&self.made[&spot.page]);
        let sampler = match &image.sampler {
            ImageSampler::Default => (**card.usual).clone(),
            ImageSampler::Descriptor(how) => card.samplers.of(how, &card.device),
        };
        let given = Given {
            layer: spot.layer,
            image,
            sampler,
            device: card.device.clone(),
        };
        move || page.takes(given)
    }

    /// How many textures came and are not on the graphics card yet.
    pub fn coming(&self) -> usize {
        self.coming.len()
    }

    /// How many pages there are, and how many textures lie on them.
    pub fn count(&self) -> [usize; 2] {
        [self.made.len(), self.table.textures()]
    }
}

impl Ready {
    /// Has the graphics card fill the layer. All textures of a frame share one list of orders: a list of its own for each would
    /// keep a quarter of a mebibyte for as long as the game runs.
    fn sent(self, card: &Card<'_>, bytes: usize, copies: &mut Option<CommandEncoder>) -> GpuImage {
        let copies = copies.get_or_insert_with(|| {
            let label = Some("textures");
            card.device
                .create_command_encoder(&CommandEncoderDescriptor { label })
        });
        self.page
            .fill(self.layer, &self.bytes, &self.image.texture, copies);
        card.limit.available_bytes(bytes);
        self.image
    }
}

/// How many bytes a row of a level takes in what the graphics card copies from. It wants each to begin at a multiple of this.
fn wide(level: Level) -> u32 {
    level.row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT)
}

impl Page {
    fn made(&self, device: &RenderDevice) -> &(Texture, TextureView) {
        self.made.get_or_init(|| {
            let texture = device.create_texture(&TextureDescriptor {
                label: Some("page"),
                size: Extent3d {
                    width: self.kind.width,
                    height: self.kind.height,
                    depth_or_array_layers: self.layers,
                },
                mip_level_count: self.kind.levels,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: self.kind.format,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = whole(&texture);
            (texture, view)
        })
    }

    /// Gets a texture ready for a layer. What it gives is what Bevy would make of it.
    fn takes(self: Arc<Self>, given: Given) -> Ready {
        let Given {
            layer,
            image,
            sampler,
            device,
        } = given;
        let bytes = self.laid(image.data.as_deref().unwrap_or_default(), &device);
        let (texture, _) = self.made(&device);
        let image = GpuImage {
            texture: texture.clone(),
            texture_view: texture.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..TextureViewDescriptor::default()
            }),
            sampler,
            texture_descriptor: image.texture_descriptor,
            texture_view_descriptor: None,
            had_data: true,
        };
        Ready {
            image,
            page: self,
            layer,
            bytes,
        }
    }

    /// Lays the bytes of all levels where the graphics card finds them.
    fn laid(&self, bytes: &[u8], device: &RenderDevice) -> Buffer {
        let size = self.kind.all_levels();
        let size = size.map(|level| u64::from(wide(level)) * u64::from(level.rows));
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some("texture"),
            size: size.sum(),
            usage: BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC,
            mapped_at_creation: true,
        });
        let mut room = buffer
            .slice(..)
            .get_mapped_range_mut()
            .expect("it was made to be written");
        let (mut from, mut to) = (0, 0);
        for level in self.kind.all_levels() {
            let row = level.row as usize;
            for _ in 0..level.rows {
                room.slice(to..to + row)
                    .copy_from_slice(&bytes[from..from + row]);
                from += row;
                to += wide(level) as usize;
            }
        }
        drop(room);
        buffer.unmap();
        buffer
    }

    /// Orders the graphics card to fill a layer of the texture with what was [laid](Self::laid) ready.
    fn fill(&self, layer: u32, bytes: &Buffer, texture: &Texture, orders: &mut CommandEncoder) {
        let mut offset = 0;
        for (mip_level, level) in (0..).zip(self.kind.all_levels()) {
            let source = TexelCopyBufferInfo {
                buffer: bytes,
                layout: TexelCopyBufferLayout {
                    offset,
                    bytes_per_row: Some(wide(level)),
                    rows_per_image: Some(level.rows),
                },
            };
            let place = TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: TextureAspect::All,
            };
            orders.copy_buffer_to_texture(source, place, level.size);
            offset += u64::from(wide(level)) * u64::from(level.rows);
        }
    }
}

impl Card<'_> {
    /// Whether anything may still be sent in this frame.
    fn has_time(&self) -> bool {
        let sent = self.limit.bytes_written.load(Ordering::Relaxed);
        self.limit.max_bytes.is_none_or(|most| sent < most)
    }
}

/// What may be done with a texture that is only read. Bevy lets each be copied too, and nobody does.
const READ: TextureUsages = TextureUsages::TEXTURE_BINDING
    .union(TextureUsages::COPY_DST)
    .union(TextureUsages::COPY_SRC);

/// What a texture has in common with others, if it is one for a page: a picture with its pixels that is only read.
fn kind(image: &Image) -> Option<Kind> {
    let texture = &image.texture_descriptor;
    let is_plain = texture.dimension == TextureDimension::D2
        && texture.size.depth_or_array_layers == 1
        && texture.sample_count == 1
        && READ.contains(texture.usage)
        && texture.view_formats.is_empty()
        && image.texture_view_descriptor.is_none()
        && !image.copy_on_resize;
    let kind = Kind {
        width: texture.size.width,
        height: texture.size.height,
        levels: texture.mip_level_count,
        format: texture.format,
    };
    let bytes = image.data.as_ref()?.len();
    // One with a wrong number of bytes is left to Bevy, which says what is wrong.
    let is_whole = kind.bytes() > 0 && u64::try_from(bytes) == Ok(kind.bytes());
    (is_plain && is_whole).then_some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::app::SubApp;
    use bevy::ecs::schedule::Schedules;

    /// What the making of a material is: a system that reads the pages in the step in which the materials are made.
    fn a_material(_pages: ResMut<Pages>) {}

    /// Nothing that reads the pages may run before they are laid, and their order is not left to chance.
    #[test]
    fn the_laying_is_before_all_that_reads_the_pages() {
        let mut app = App::empty();
        app.insert_sub_app(RenderApp, SubApp::default());
        add(&mut app);
        app.sub_app_mut(RenderApp)
            .add_systems(Render, a_material.in_set(RenderSystems::PrepareAssets));
        let world = app.sub_app_mut(RenderApp).world_mut();
        let mut schedules = world
            .remove_resource::<Schedules>()
            .expect("the app that draws has schedules");
        let schedule = schedules
            .get_mut(Render)
            .expect("the laying is in the Render schedule");
        schedule.initialize(world).expect("the schedule builds");
        let without_order = schedule.graph().conflicting_systems().clone();
        assert!(
            without_order.is_empty(),
            "systems that read the same and have no order: {without_order:?}"
        );
        world.insert_resource(schedules);
    }
}
