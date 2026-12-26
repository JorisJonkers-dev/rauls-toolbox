// SPDX-License-Identifier: GPL-3.0-only
//
// What things and people look like: the surface of Bevy's own material, in the light of the lamps and the sun and behind
// the fog of the place. The numbers are those of `InPlace` in `surface.rs`.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_bindings::mesh,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import nvengine_wgpu_seam::{light::lit, place::{Pixel, ViewValues, in_place}};

@if(BINDLESS) {
/// Where the values of a material are in the list.
struct Numbers {
    values: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage> numbers: array<Numbers>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<storage> values: binding_array<ViewValues>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(50) var<storage> values: ViewValues;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var surface = pbr_input_from_standard_material(in, is_front);
    let flags = surface.material.flags;
    surface.material.base_color = alpha_discard(flags, surface.material.alpha_cutoff, surface.material.base_color);
    let colour = surface.material.base_color;

    var pixel = Pixel(colour.rgb, vec3(0.0), in.world_position.xyz);
    if (flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        pixel = lit(surface);
    }
    @if(BINDLESS)
    let now = values[numbers[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu].values];
    @else
    let now = values;
    let seen = in_place(pixel, view.world_position, now);

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(surface, vec4(seen, colour.a));
    return out;
}
