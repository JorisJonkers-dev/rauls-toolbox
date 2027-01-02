// SPDX-License-Identifier: GPL-3.0-only
//
// What things and people look like: the surface of Bevy's own material, in the light of the lamps and the sun and behind
// the fog of the place. The numbers are those of `InPlace` in `surface.rs`.
//
// The textures are layers of pages (`pages.rs`), so this reads them and Bevy's functions find none.
//
// With `PREPASS_PIPELINE` this draws what comes before the picture: the picture of the normals for what has bumps, and all of it for
// what has holes, which is also the shadow.

@if(PREPASS_PIPELINE)
import bevy_pbr::{prepass::io::{FragmentOutput, VertexOutput}, render::pbr_prepass_functions::prepass_alpha_discard};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::forward_io::{FragmentOutput, VertexOutput};
import bevy_pbr::render::{
    mesh_bindings::mesh,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing, prepare_world_normal, winding_corrected_front_facing},
    pbr_types::{PbrInput, StandardMaterial, STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND, STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS, STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT, STANDARD_MATERIAL_FLAGS_UNLIT_BIT},
};
import nvengine_wgpu_seam::{
    gloss::{reflectance_by_colour, roughness_of}, light::lit, numbers::{by_power, to_light, to_number},
    own_light::{added, hiding, mark, mark_of_lamps}, place::{ViewValues, added_behind_fog, before_fog, behind_fog, fog_before, multiplied_behind_fog},
    roofs::{Roofs, around, open_sky}, wet::{ABOVE, mirrors_the_sky, wetted}, surface::bumps::{along_corners, along_pixels, in_world, way_of},
};
@if(BINDLESS && !PREPASS_PIPELINE)
import nvengine_wgpu_seam::walls::of_material;
@if(BINDLESS)
import bevy_pbr::render::pbr_bindings::material_indices;
@if(BINDLESS && (MIXED || PREPASS_PIPELINE))
import bevy_pbr::render::pbr_bindings::material_array;
@if(!BINDLESS && (MIXED || PREPASS_PIPELINE))
import bevy_pbr::render::pbr_bindings::material;
@if(!BINDLESS)
import bevy_pbr::render::pbr_bindings::{base_color_sampler, emissive_sampler, normal_map_sampler};
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d_array};
@if(PREPASS_PIPELINE)
import nvengine_wgpu_seam::normals::stored::to_picture;
@if(MOTION_VECTOR_PREPASS)
import nvengine_wgpu_seam::movement::corners::moved;
@if(SMOKE)
import nvengine_wgpu_seam::mixture::soft::soft;
@if(FROM_OUTSIDE)
import bevy_pbr::render::rgb9e5::rgb9e5_to_vec3_;
@if(FROM_OUTSIDE && SHEET)
import nvengine_wgpu_seam::beams::before_the_eye;

/// What is known of the textures of a material: 1 when the directions have a gloss, and the layer of each on its page.
/// For the surroundings the layer is only a sign that the card has them.
struct Found {
    has_gloss: u32,
    colours: u32,
    directions: u32,
    glow: u32,
    shade: u32,
    surroundings: u32,
    mirror_mask: u32,
}

/// The layer of a texture that is not there.
const NONE: u32 = 0xffffffffu;

/// What moves the texture of a material and how strongly it mirrors its surroundings, on the card.
/// A place (u, v) in the texture goes to (across.x * u + across.y * v + across.z, down.x * u + down.y * v + down.z),
/// and mirror.x is the strength of the surroundings, with mirror.y whether they fade in the dark,
/// and mirror.z the light that is seen as white, in the unit of the light around.
/// A material with neither shares one buffer that says the place as it is and no mirror.
struct Own {
    across: vec4<f32>,
    down: vec4<f32>,
    mirror: vec4<f32>,
}

/// The three rows of an [`Own`] as they are on the card. Their number is left open on purpose: a card with lists puts a
/// small buffer in the place of a material that is gone, with room for one row. Were the three rows asked for here, the
/// card would refuse everything that is drawn with the list from then on.
struct OwnRows {
    rows: array<vec4<f32>>,
}

@if(BINDLESS) {
/// Where the values of a material are in the list.
struct Numbers {
    values: u32,
    shade: u32,
    shade_sampler: u32,
    found: u32,
    colours: u32,
    directions: u32,
    glow: u32,
    roofs: u32,
    walls: u32,
    own: u32,
    surroundings: u32,
    surroundings_sampler: u32,
    mirror_mask: u32,
    mirror_mask_sampler: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage> numbers: array<Numbers>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<storage> values: binding_array<ViewValues>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<storage> all_found: array<Found>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var<storage> all_roofs: binding_array<Roofs>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<storage> all_own: binding_array<OwnRows>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(50) var<storage> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(51) var shade: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(52) var shade_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(53) var<uniform> found: Found;
@group(constants::MATERIAL_BIND_GROUP) @binding(54) var colours: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(55) var directions: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(56) var glow: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(57) var<storage> roofs: Roofs;
@group(constants::MATERIAL_BIND_GROUP) @binding(59) var<storage> own_buffer: OwnRows;
@group(constants::MATERIAL_BIND_GROUP) @binding(60) var surroundings: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(61) var surroundings_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(62) var mirror_mask: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(63) var mirror_mask_sampler: sampler;
}

@if(BINDLESS)
/// Which material this pixel has.
fn material_of(in: VertexOutput) -> u32 {
    return mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
}

fn found_of(in: VertexOutput) -> Found {
    @if(BINDLESS)
    return all_found[numbers[material_of(in)].found];
    @else
    return found;
}

/// What moves the texture of this material and how strongly it mirrors its surroundings.
fn own_of(in: VertexOutput) -> Own {
    @if(BINDLESS) {
        let at = numbers[material_of(in)].own;
        return Own(all_own[at].rows[0], all_own[at].rows[1], all_own[at].rows[2]);
    }
    @else {
        return Own(own_buffer.rows[0], own_buffer.rows[1], own_buffer.rows[2]);
    }
}

@if(VERTEX_UVS_A)
/// Where in the texture a pixel samples, after what moves it. The motions are composed on the
/// processor by `moved_by` of `nvengine-assets`, after claims C41 to C43 of `specs/nif/surfaces.md`.
fn moved_uv(in: VertexOutput) -> vec2<f32> {
    @if(MOVING) {
        let own = own_of(in);
        let uv = in.uv;
        return vec2(
            own.across.x * uv.x + own.across.y * uv.y + own.across.z,
            own.down.x * uv.x + own.down.y * uv.y + own.down.z,
        );
    }
    @else {
        return in.uv;
    }
}

@if(MIRRORED)
/// How much of the surroundings a mirror gives in this light: all of it, unless its file says that it
/// fades in the dark, and then so much as the light from all sides is of the light that is seen as
/// white, up to full at that white (a `[hypothesis]`). The white is `LampState::WHITE` of
/// `nvengine-render`, in the same unit as the light around, so that a room lit to white gives all of
/// the surroundings and a dark one none.
fn faded(own: Own, now: ViewValues) -> f32 {
    if own.mirror.y == 0.0 {
        return 1.0;
    }
    let bright = dot(now.around.rgb, vec3(0.2126, 0.7152, 0.0722));
    return saturate(bright / own.mirror.z);
}

@if(MIRRORED)
/// How one row of the place in a side changes from pixel to pixel: the quotient rule on
/// `part / whole`. `change_part` and `change_whole` are how those parts of the way change from pixel
/// to pixel, with the signs that the side gives them already in them.
fn quotient(part: f32, change_part: f32, whole: f32, change_whole: f32) -> f32 {
    return (change_part * whole - part * change_whole) / (whole * whole);
}

@if(MIRRORED)
/// What the surroundings add to a pixel: their picture in the way that the surface reflects the eye,
/// times how strongly the file says and how strongly the spot mirrors. The sides of the picture follow
/// each other as +X, -X, +Y, -Y, +Z, -Z in the axes of the game, where Z is up (claim C23 of
/// `specs/nif/surfaces.md`); the way inside a side is the usual one of a cube, a `[hypothesis]`. The
/// mask says how strongly each spot mirrors, and without one the spot mirrors fully; that the gloss
/// does it where a set has no mask (claim C24, a `[hypothesis]`) is not built. The red of the mask is
/// taken for its strength, also a `[hypothesis]`. The side is read at the level that follows from how
/// fast the way moves from pixel to pixel, worked out from the way by the quotient rule, so that a
/// mirror seen far off or over bumps does not sparkle and the level does not jump where two pixels
/// side by side take different sides; that the dullness of the surface blurs it too is not built.
fn mirrored(in: VertexOutput, way: vec3<f32>, now: ViewValues) -> vec3<f32> {
    // The way that the eye is reflected, in the axes of the game, and how it changes from pixel to
    // pixel. The change is taken here, before any branch, so that every pixel of a block of 2x2 takes
    // it the same way: the place below jumps where two pixels side by side take different sides, and
    // a level worked out from that jump would read the coarsest size along the edges of the cube.
    let to_eye = normalize(view.world_position - in.world_position.xyz);
    let reflected = reflect(-to_eye, way);
    let game = vec3(reflected.x, -reflected.z, reflected.y);
    let changed_x = dpdx(game);
    let changed_y = dpdy(game);
    let own = own_of(in);
    let found = found_of(in);
    if own.mirror.x <= 0.0 || found.surroundings == NONE {
        return vec3(0.0);
    }
    // The side that the way points at, and the place in it, with how the place changes from pixel to
    // pixel. Each of across, down and whole is one part of the way with a sign, so the quotient rule
    // gives the change of the place from the change of the way, without the jump at the sides.
    let largest = abs(game);
    let whole = max(largest.x, max(largest.y, largest.z));
    var side = 0u;
    var across = 0.0;
    var down = 0.0;
    var step_x = vec2(0.0);
    var step_y = vec2(0.0);
    if largest.x >= largest.y && largest.x >= largest.z {
        side = select(1u, 0u, game.x > 0.0);
        across = select(game.z, -game.z, game.x > 0.0);
        down = -game.y;
        let sign = select(-1.0, 1.0, game.x > 0.0);
        let across_sign = select(1.0, -1.0, game.x > 0.0);
        step_x = vec2(
            quotient(across, across_sign * changed_x.z, whole, sign * changed_x.x),
            quotient(down, -changed_x.y, whole, sign * changed_x.x)
        ) * 0.5;
        step_y = vec2(
            quotient(across, across_sign * changed_y.z, whole, sign * changed_y.x),
            quotient(down, -changed_y.y, whole, sign * changed_y.x)
        ) * 0.5;
    } else if largest.y >= largest.z {
        side = select(3u, 2u, game.y > 0.0);
        across = game.x;
        down = select(-game.z, game.z, game.y > 0.0);
        let sign = select(-1.0, 1.0, game.y > 0.0);
        let down_sign = select(-1.0, 1.0, game.y > 0.0);
        step_x = vec2(
            quotient(across, changed_x.x, whole, sign * changed_x.y),
            quotient(down, down_sign * changed_x.z, whole, sign * changed_x.y)
        ) * 0.5;
        step_y = vec2(
            quotient(across, changed_y.x, whole, sign * changed_y.y),
            quotient(down, down_sign * changed_y.z, whole, sign * changed_y.y)
        ) * 0.5;
    } else {
        side = select(5u, 4u, game.z > 0.0);
        across = select(-game.x, game.x, game.z > 0.0);
        down = -game.y;
        let sign = select(-1.0, 1.0, game.z > 0.0);
        let across_sign = select(-1.0, 1.0, game.z > 0.0);
        step_x = vec2(
            quotient(across, across_sign * changed_x.x, whole, sign * changed_x.z),
            quotient(down, -changed_x.y, whole, sign * changed_x.z)
        ) * 0.5;
        step_y = vec2(
            quotient(across, across_sign * changed_y.x, whole, sign * changed_y.z),
            quotient(down, -changed_y.y, whole, sign * changed_y.z)
        ) * 0.5;
    }
    let place = vec2(across, down) / whole * 0.5 + vec2(0.5);
    // The bias of the camera shifts the level by exactly as much as scaling both changes does.
    let bias = exp2(view.mip_bias);
    @if(BINDLESS) {
        let one = numbers[material_of(in)];
        let page = bindless_textures_2d_array[one.surroundings];
        let how = bindless_samplers_filtering[one.surroundings_sampler];
        let colour = textureSampleGrad(page, how, place, side, step_x * bias, step_y * bias).rgb;
        var mask = 1.0;
        if found.mirror_mask != NONE {
            let mask_page = bindless_textures_2d_array[one.mirror_mask];
            let mask_how = bindless_samplers_filtering[one.mirror_mask_sampler];
            mask = textureSampleBias(mask_page, mask_how, moved_uv(in), found.mirror_mask, view.mip_bias).r;
        }
        return colour * own.mirror.x * mask * faded(own, now);
    }
    @else {
        let colour = textureSampleGrad(surroundings, surroundings_sampler, place, side, step_x * bias, step_y * bias).rgb;
        var mask = 1.0;
        if found.mirror_mask != NONE {
            mask = textureSampleBias(mirror_mask, mirror_mask_sampler, moved_uv(in), found.mirror_mask, view.mip_bias).r;
        }
        return colour * own.mirror.x * mask * faded(own, now);
    }
}

@if(VERTEX_UVS_A)
/// The colours and the alpha of the texture. They are 1 without one.
fn read_colours(in: VertexOutput) -> vec4<f32> {
    let layer = found_of(in).colours;
    if layer == NONE {
        return vec4(1.0);
    }
    @if(BINDLESS) {
        let page = bindless_textures_2d_array[numbers[material_of(in)].colours];
        let how = bindless_samplers_filtering[material_indices[material_of(in)].base_color_sampler];
        return textureSampleBias(page, how, moved_uv(in), layer, view.mip_bias);
    }
    @else
    return textureSampleBias(colours, base_color_sampler, moved_uv(in), layer, view.mip_bias);
}

@if(VERTEX_UVS_A && !PREPASS_PIPELINE)
/// Where the surface gives light, as [`read_colours`].
fn read_glow(in: VertexOutput) -> vec3<f32> {
    let layer = found_of(in).glow;
    if layer == NONE {
        return vec3(1.0);
    }
    @if(BINDLESS) {
        let page = bindless_textures_2d_array[numbers[material_of(in)].glow];
        let how = bindless_samplers_filtering[material_indices[material_of(in)].emissive_sampler];
        return textureSampleBias(page, how, moved_uv(in), layer, view.mip_bias).rgb;
    }
    @else
    return textureSampleBias(glow, emissive_sampler, moved_uv(in), layer, view.mip_bias).rgb;
}

@if(SHADED) {
/// How far a pixel of 1 in the picture of a shade goes: `FaceColours::REACH` of `nvengine-assets`.
const REACH: f32 = 0.5;

/// The colour of a skin with that of one person on it. As a texture stores colours, each is made so much stronger or weaker
/// than it is as a full colour would be: claim C24 of `specs/actors/looks-of-a-person.md`.
fn shaded(colour: vec3f, in: VertexOutput) -> vec3f {
    let layer = found_of(in).shade;
    @if(BINDLESS)
    let one = numbers[material_of(in)];
    @if(BINDLESS)
    let more = textureSample(bindless_textures_2d_array[one.shade], bindless_samplers_filtering[one.shade_sampler], moved_uv(in), layer).rgb;
    @else
    let more = textureSample(shade, shade_sampler, moved_uv(in), layer).rgb;
    let stored = to_number(colour) * (1.0 + more * REACH);
    return to_light(clamp(stored, vec3(0.0), vec3(1.0)));
}
}

@if(BUMPS)
/// What the texture of directions stores for this pixel: the directions, and the gloss in the alpha. One without an alpha has no
/// gloss.
fn stored_directions(in: VertexOutput) -> vec4<f32> {
    let stored = read_directions(in);
    return vec4(stored.rgb, stored.a * f32(found_of(in).has_gloss));
}

@if(BUMPS)
fn read_directions(in: VertexOutput) -> vec4<f32> {
    let layer = found_of(in).directions;
    @if(BINDLESS) {
        let page = bindless_textures_2d_array[numbers[material_of(in)].directions];
        let how = bindless_samplers_filtering[material_indices[material_of(in)].normal_map_sampler];
        return textureSampleBias(page, how, moved_uv(in), layer, view.mip_bias);
    }
    @else
    return textureSampleBias(directions, normal_map_sampler, moved_uv(in), layer, view.mip_bias);
}

@if(BUMPS)
/// Where the front of the surface faces, as its texture says.
fn turned(stored: vec4<f32>, in: VertexOutput) -> vec3<f32> {
    let out = in.world_normal;
    @if(VERTEX_TANGENTS)
    let along = along_corners(out, in.world_tangent);
    @else
    let along = along_pixels(out, in.world_position.xyz, moved_uv(in));
    return in_world(way_of(stored.rgb), along, out);
}

@if(BUMPS)
/// -1 where the back of a sheet is seen, which has a dent where its front has a bump, and 1 elsewhere.
fn side_of(material_flags: u32, in: VertexOutput, is_front: bool) -> f32 {
    let has_a_back = (material_flags & STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u;
    let is_back = has_a_back && !winding_corrected_front_facing(mesh[in.instance_index].flags, is_front);
    return select(1.0, -1.0, is_back);
}

@if(BUMPS)
/// Lets the surface shine as its texture says. The colour of the spot of light is in the place of `reflectance`, and its
/// exponent in that of the roughness. The colour is black for a surface that is dull, and then its roughness is one.
///
/// That the colour is multiplied with the gloss is claim C27 of `specs/nif/surfaces.md`, a `[hypothesis]`. As on every real
/// surface, light that comes in flat is mirrored without that colour.
fn polish(surface: ptr<function, PbrInput>, gloss: f32) {
    let spot = (*surface).material.reflectance;
    if any(spot > vec3(0.0)) {
        (*surface).material.reflectance = reflectance_by_colour(spot * gloss);
        (*surface).material.perceptual_roughness = roughness_of((*surface).material.perceptual_roughness);
    }
}

@if(MIXED || PREPASS_PIPELINE)
/// The numbers of Bevy's material as the backend set them.
fn stored_material(in: VertexOutput) -> StandardMaterial {
    @if(BINDLESS)
    return material_array[material_indices[material_of(in)].material];
    @else
    return material;
}

@if(MIXED)
/// Whether this is the back of a part that has none. The card draws both sides of everything that is mixed: `surface/mixing.rs`.
fn is_no_side(in: VertexOutput, is_front: bool) -> bool {
    return !is_front && (stored_material(in).flags & STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) == 0u;
}

@if(FADES)
/// What the alpha is multiplied with at this angle. The colour of the light that goes through a material has the two cosines
/// here, and what the alpha is multiplied with at each of them: claim C9 of `specs/nif/surfaces.md`. The back of a sheet
/// is like its front, a `[hypothesis]`.
fn by_angle(in: VertexOutput) -> f32 {
    let ends = stored_material(in).attenuation_color;
    let to_camera = normalize(view.world_position - in.world_position.xyz);
    let facing = abs(dot(normalize(in.world_normal), to_camera));
    return mix(ends.z, ends.w, saturate((facing - ends.x) / (ends.y - ends.x)));
}

/// Mist gets thinner over so many metres before what it goes into. The mist of the games lies low over the floor, and with much more
/// than this there would be none of it left.
@if(SMOKE)
const SOFT: f32 = 0.3;

/// The brightest that a glow gets, where 1 is white. The strength in the files of the games goes up to more than 10, and what is
/// brighter than white makes a halo. This is a choice of this engine.
const BRIGHTEST: f32 = 2.0;

/// A glow that is not too bright. It keeps its colour, and what its texture has in the dark stays as bright as its file says.
fn at_most(glow: vec3<f32>) -> vec3<f32> {
    return glow * (BRIGHTEST / max(BRIGHTEST, max(glow.r, max(glow.g, glow.b))));
}

@if(!PREPASS_PIPELINE)
/// How much of the sky is open over a pixel: `roofs.wesl`.
fn open_above(in: VertexOutput) -> f32 {
    let place = in.world_position.xyz;
    @if(BINDLESS) {
        let number = numbers[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu].roofs;
        let near = around(place.xz, all_roofs[number].square);
        let n = near.points;
        let tops = vec4(
            all_roofs[number].heights[n.x], all_roofs[number].heights[n.y],
            all_roofs[number].heights[n.z], all_roofs[number].heights[n.w],
        );
        return open_sky(near, tops, place.y + ABOVE);
    }
    @else {
        let near = around(place.xz, roofs.square);
        let n = near.points;
        let tops = vec4(roofs.heights[n.x], roofs.heights[n.y], roofs.heights[n.z], roofs.heights[n.w]);
        return open_sky(near, tops, place.y + ABOVE);
    }
}

@if(PREPASS_PIPELINE)
/// Leaves the pixel out where the surface has a hole, as Bevy does it for a texture of its own.
fn leave_out(in: VertexOutput) {
    @if(MAY_DISCARD) {
        let stored = stored_material(in);
        var colour = stored.base_color;
        @if(VERTEX_UVS_A)
        colour *= read_colours(in);
        prepass_alpha_discard(stored.flags, stored.alpha_cutoff, colour);
    }
}

@if(PREPASS_PIPELINE && NORMAL_PREPASS)
/// The normal for the picture of the normals. One without bumps is what Bevy writes for it.
fn normal_for_picture(in: VertexOutput, is_front: bool) -> vec4<f32> {
    let flags = stored_material(in).flags;
    @if(BUMPS)
    return to_picture(side_of(flags, in, is_front) * turned(read_directions(in), in));
    @else {
        var out = in.world_normal;
        if (flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
            let has_a_back = (flags & STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u;
            out = prepare_world_normal(out, has_a_back, winding_corrected_front_facing(mesh[in.instance_index].flags, is_front));
        }
        return vec4(out * 0.5 + vec3(0.5), 1.0);
    }
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var out: FragmentOutput;
    @if(NORMAL_PREPASS)
    out.normal = normal_for_picture(in, is_front);
    @if(MOTION_VECTOR_PREPASS)
    out.motion_vector = moved(in.world_position.xyz, in.previous_world_position.xyz);
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    // This comes last, because the neighbours of a pixel that is left out need it.
    leave_out(in);
    return out;
}

@if(PREPASS_PIPELINE && !PREPASS_FRAGMENT)
/// The depth alone, which is also the shadow.
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) {
    @if(MIXED)
    if is_no_side(in, is_front) {
        discard;
    }
    leave_out(in);
}


@if(!PREPASS_PIPELINE && FROM_OUTSIDE && SHEET)
/// A sheet with the light of its place: of a beam, of the glow around a lamp, or of a window that one sees through. It has a colour and
/// an alpha and nothing else of a surface, and one looks through many of them at once. So it goes without all that the others need.
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if is_no_side(in, is_front) {
        discard;
    }
    var colour = stored_material(in).base_color;
    @if(VERTEX_UVS_A)
    colour *= read_colours(in);
    @if(VERTEX_COLORS)
    colour *= in.color;
    @if(FADES)
    colour.a *= by_angle(in);
    @if(CUT_AND_MIXED)
    if colour.a < stored_material(in).thickness {
        discard;
    }
    @if(BINDLESS)
    var now = values[numbers[material_of(in)].values];
    @else
    var now = values;
    // The light of the place, which is another one for each thing: `surface/outside.rs`.
    var seen = colour.rgb * rgb9e5_to_vec3_(mesh[in.instance_index].tag);
    let place = in.world_position.xyz;
    var out: FragmentOutput;
    @if(SHINES) {
        // Light in the air is none of the things that shine: it adds its number in each look, and keeps no colour of its own.
        now.wind.w = 0.0;
        var share = before_the_eye(in.position, now);
        @if(BY_ALPHA)
        share *= colour.a;
        // A lamp can be brighter than white. A picture without room for more than white takes no more of one sheet either, before its
        // alpha counts. That the games have such a picture here is a `[hypothesis]`: claim C39 of `specs/light/rooms-and-lamps.md`.
        seen = min(seen, vec3(1.0));
        @if(BY_NUMBERS) {
            // The same as below with one way from light to its number, and that is most of the work here.
            let hidden = select(0.0, fog_before(place, view.world_position, now), now.fog_range.w != 0.0);
            out.color = vec4(to_number(seen) * ((1.0 - hidden) * share), 0.0);
        }
        @else
        out.color = added(added_behind_fog(seen, place, view.world_position, now), share, now);
    }
    @else {
        @if(ADDS)
        seen = added_behind_fog(seen, place, view.world_position, now);
        @elif(MULTIPLIES)
        seen = multiplied_behind_fog(seen, place, view.world_position, now);
        @else
        seen = behind_fog(seen, place, view.world_position, now);
        @if(SMOKE)
        colour.a *= soft(in.position, SOFT, now);
        out.color = hiding(seen, colour.a);
    }
    return out;
}

@if(!PREPASS_PIPELINE && !(FROM_OUTSIDE && SHEET))
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(MIXED)
    if is_no_side(in, is_front) {
        discard;
    }
    var surface = pbr_input_from_standard_material(in, is_front);
    @if(VERTEX_UVS_A) {
        surface.material.base_color *= read_colours(in);
        surface.material.emissive = vec4(surface.material.emissive.rgb * read_glow(in), surface.material.emissive.a);
    }
    // This comes before a pixel is left out, because its neighbours need it.
    @if(BUMPS) {
        let stored = stored_directions(in);
        let side = side_of(surface.material.flags, in, is_front);
        // Bevy turns it to the camera only for a mesh without directions.
        surface.world_normal = side * in.world_normal;
        surface.N = side * turned(stored, in);
        polish(&surface, stored.a);
    }
    // The light of the place, which is another one for each thing: `surface/outside.rs`.
    @if(FROM_OUTSIDE) {
        let outside = rgb9e5_to_vec3_(mesh[in.instance_index].tag);
        surface.material.emissive = vec4(surface.material.emissive.rgb * outside, surface.material.emissive.a);
        if (surface.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
            surface.material.base_color = vec4(surface.material.base_color.rgb * outside, surface.material.base_color.a);
        }
    }
    surface.material.emissive = vec4(at_most(surface.material.emissive.rgb), surface.material.emissive.a);
    let flags = surface.material.flags;
    @if(SHADED)
    surface.material.base_color = vec4(shaded(surface.material.base_color.rgb, in), surface.material.base_color.a);
    @if(FADES)
    surface.material.base_color.a *= by_angle(in);
    @if(CUT_AND_MIXED)
    if surface.material.base_color.a < stored_material(in).thickness {
        discard;
    }
    surface.material.base_color = alpha_discard(flags, surface.material.alpha_cutoff, surface.material.base_color);
    let colour = surface.material.base_color;

    @if(BINDLESS)
    let which = numbers[material_of(in)];
    @if(BINDLESS)
    let now = values[which.values];
    @else
    let now = values;
    @if(BINDLESS)
    of_material = which.walls;
    let place = in.world_position.xyz;
    var seen = colour.rgb;
    // What it shows without a light on it: all of it, or its glow.
    var own = colour.rgb;
    var of_lamps = 0.0;
    if (flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        surface.material.base_color = vec4(by_power(colour.rgb), colour.a);
        var water = 0.0;
        if now.weather.x > 0.0 {
            water = wetted(&surface, now.weather.x * open_above(in));
        }
        let pixel = mirrors_the_sky(lit(surface, now), surface, water, now);
        seen = before_fog(pixel, now);
        of_lamps = mark_of_lamps(pixel, view.world_position, now);
        own = surface.material.emissive.rgb * mix(1.0, view.exposure, surface.material.emissive.a);
    }
    @if(MIRRORED)
    seen += mirrored(in, surface.N, now);
    // What is behind has its fog already. So a part that is added to it or multiplied with it brings none.
    @if(ADDS)
    seen = added_behind_fog(seen, place, view.world_position, now);
    @elif(MULTIPLIES)
    seen = multiplied_behind_fog(seen, place, view.world_position, now);
    @else
    seen = behind_fog(seen, place, view.world_position, now);

    var alpha = colour.a;
    @if(SMOKE)
    alpha *= soft(in.position, SOFT, now);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(surface, vec4(seen, alpha));
    @if(SHINES && BY_ALPHA)
    out.color = added(out.color.rgb, colour.a, now);
    @if(SHINES && !BY_ALPHA)
    out.color = added(out.color.rgb, 1.0, now);
    @if(!SHINES)
    out.color = hiding(out.color.rgb, out.color.a);
    // In a mixture the alpha says how much of the part is seen.
    @if(!SHINES)
    if (flags & STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS) != STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND && colour.a >= 1.0 {
        let shines = mark(added_behind_fog(own, place, view.world_position, now), now);
        out.color.a += select(-of_lamps, shines, shines > 0.0);
    }
    return out;
}
