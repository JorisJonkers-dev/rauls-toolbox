// SPDX-License-Identifier: GPL-3.0-only
//
// Rain and snow. The names of `Falls` are those of `FallNumbers` in `falls.rs`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{light::{on_a_drop, on_a_flake}, mixture::mixture::mixed, numbers::by_power, place::{Pixel, ViewValues, in_place}, roofs::{Roofs, around, open_sky}};

struct Falls {
    speed: f32,
    radius: f32,
    seen: f32,
    sways: f32,
    hides: f32,
    is_round: f32,
    wider: f32,
    blurs: f32,
    share: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> falls: Falls;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> roofs: Roofs;

/// Every drop is in one of two boxes around the camera, which are so wide, so high and so long in metres. The drops of the small one are
/// the streaks that one sees one by one, and those of the large one are the rain in front of the houses.
const SMALL: vec3<f32> = vec3(9.0, 8.0, 9.0);
const LARGE: vec3<f32> = vec3(28.0, 18.0, 28.0);
/// The eye looks at what is so many metres away or more. What is nearer is out of focus.
const IN_FOCUS: f32 = 4.0;
/// So much of the light of a flake is that of the sky at the horizon. The rest is what falls on it.
const SKY: f32 = 0.5;
/// How many metres in a second the strongest wind of a record blows. The gusts in the grass have the same number.
const WIND: f32 = 12.0;

struct Corner {
    @builtin(position) position: vec4<f32>,
    /// Where it is on the drop, from -1 to 1: across it and along it.
    @location(0) on: vec2<f32>,
    /// Where the drop is, and how much of what is behind it it hides.
    @location(1) @interpolate(flat) drop: vec4<f32>,
}

/// The nearest of all places that are whole numbers apart: from -0.5 to 0.5.
fn nearest(place: vec3<f32>) -> vec3<f32> {
    return fract(place + 0.5) - 0.5;
}

@vertex
fn vertex(@location(0) place: vec3<f32>, @location(1) more: vec4<f32>) -> Corner {
    var out: Corner;
    // Who falls not, or is not seen, has no size and is nowhere.
    out.position = vec4(0.0, 0.0, -1.0, 1.0);
    if more.z >= falls.share {
        return out;
    }
    let own = abs(more.w);
    let box = select(SMALL, LARGE, more.w < 0.0);
    let eye = view.world_position;
    let time = values.around.w;

    // No two fall equally fast. For each metre down the wind takes it so far aside. That goes by its height, so a wind that turns
    // moves no drop far.
    let speed = falls.speed * mix(0.8, 1.2, own);
    let blown = vec3(values.wind.x, 0.0, values.wind.y) * WIND / speed;
    let turns = time * 1.3 + own * 40.0;
    let sways = falls.sways * vec3(sin(turns), 0.0, cos(turns * 0.8));
    var from_eye = place * box - eye;
    from_eye.y = nearest((from_eye - vec3(0.0, time * speed, 0.0)) / box).y * box.y;
    let aside = nearest((from_eye - blown * from_eye.y) / box) * box;
    from_eye = vec3(aside.x, from_eye.y, aside.z) + sways;

    let clip = view.clip_from_world * vec4(eye + from_eye, 1.0);
    let away = length(from_eye);
    // One right before the eye would be a bar, and at the edge of its box one comes and goes.
    let edge = length(from_eye / (box * 0.5));
    let fades = smoothstep(0.3, 1.2, away) * (1.0 - smoothstep(0.75, 1.0, edge));
    if clip.w <= 0.0 || fades <= 0.0 {
        return out;
    }
    let at = eye + from_eye;
    let under = around(at.xz, roofs.square);
    let n = under.points;
    let tops = vec4(roofs.heights[n.x], roofs.heights[n.y], roofs.heights[n.z], roofs.heights[n.w]);
    if open_sky(under, tops, at.y) < 0.5 {
        return out;
    }

    // One that is narrower than a pixel is as wide as one, and one that is out of focus is wider than it is. Both hide less for it.
    let pixel = clip.w / (view.clip_from_view[1][1] * view.main_pass_viewport.w);
    let own_radius = falls.radius * mix(0.7, 1.3, fract(own * 7.0)) * select(1.0, falls.wider, more.w < 0.0);
    let blurred = own_radius + falls.blurs * saturate(1.0 - away / IN_FOCUS);
    let radius = max(blurred, pixel * mix(1.0, 1.5, falls.is_round));
    let part = own_radius / radius;
    let hides = falls.hides * mix(part, part * part, falls.is_round) * fades;

    let way = (blown - vec3(0.0, 1.0, 0.0)) * speed;
    let side = cross(way, from_eye);
    let across = side / max(length(side), 1.0e-6);
    let ends = cross(from_eye, across) / away;
    let corner = at + (across * more.x + ends * more.y) * radius + way * (falls.seen * 0.5 * more.y);
    out.position = view.clip_from_world * vec4(corner, 1.0);
    out.on = more.xy;
    out.drop = vec4(at, hides);
    return out;
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let on = in.on * in.on;
    let place = in.drop.xyz;
    var pixel: Pixel;
    var share = (1.0 - on.x) * (1.0 - on.y * on.y);
    if falls.is_round > 0.0 {
        // It has no edge, and fades from its middle on.
        let soft = max(1.0 - on.x - on.y, 0.0);
        share = soft * soft;
        pixel = Pixel(on_a_flake(place, in.position.xy, values) * view.exposure, vec3(1.0), place, 0.0);
        // The sky behind a flake shines through it, so before a light sky it is hardly lighter or darker than that.
        if values.fog_range.w > 0.0 {
            pixel = Pixel(mix(pixel.colour, by_power(values.fog.rgb), SKY), vec3(1.0 - SKY), place, 0.0);
        }
    } else {
        pixel = Pixel(on_a_drop(values) * view.exposure, vec3(1.0), place, 0.0);
    }
    return vec4(mixed(in_place(pixel, view.world_position, values)), in.drop.w * share);
}
