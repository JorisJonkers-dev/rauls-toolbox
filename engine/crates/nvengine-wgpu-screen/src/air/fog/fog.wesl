// SPDX-License-Identifier: GPL-3.0-only
//
// Light in dust and fog. The names are those of `Numbers` in `numbers.rs`. A place is in metres from the camera, and how far it is
// means how many metres straight ahead, so all of one layer of the grid is equally far.
//
// 1. `fill`: for each cell of a grid in front of the camera, the light that comes from all the fog before the far end of the cell,
//    and how much fog that is.
// 2. `put`: each pixel of the picture works out how much fog is before its wall, and takes the light of it from the grid.
//
// `exact` draws the same without the grid, with many steps for each pixel. What a way of drawing it is worth is measured with it.

struct Box {
    low: vec3<f32>,
    density: f32,
    high: vec3<f32>,
    colour: vec3<f32>,
}

struct Fog {
    corner: vec3<f32>,
    near: f32,
    right: vec3<f32>,
    beyond: f32,
    down: vec3<f32>,
    ahead: f32,
    sun: vec3<f32>,
    nearest: f32,
    light: vec3<f32>,
    stretch: f32,
    at: vec2<f32>,
    size: vec2<f32>,
    bounds: vec4<f32>,
    cascades: array<mat4x4<f32>, 4>,
    cascade_count: u32,
    first_map: u32,
    steps: u32,
    boxes: array<Box>,
}

@group(0) @binding(0) var<storage, read> fog: Fog;
@group(0) @binding(1) var shadows: texture_depth_2d_array;
@group(0) @binding(2) var compare: sampler_comparison;
@group(0) @binding(3) var cells: texture_storage_3d<rgba16float, write>;
@if(MULTISAMPLED)
@group(0) @binding(4) var depths: texture_depth_multisampled_2d;
@else
@group(0) @binding(4) var depths: texture_depth_2d;
@group(0) @binding(5) var grid: texture_3d<f32>;
@group(0) @binding(6) var smooth_sampler: sampler;

/// What the camera sees at a place of the picture, in pixels, is along this. It is one metre ahead at the end of it.
fn ray_at(place: vec2<f32>) -> vec3<f32> {
    return fog.corner + place.x * fog.right + place.y * fog.down;
}

/// How far the far end of a layer of the grid is. The layers are the thicker the farther away they are.
fn end_of(layer: u32, layers: u32) -> f32 {
    return fog.nearest * exp2(fog.stretch * f32(layer + 1u) / f32(layers));
}

/// One over a ray. A ray along a side of a box never comes to it, and a very long way is good enough for that.
fn inverse_of(ray: vec3<f32>) -> vec3<f32> {
    return 1.0 / select(ray, vec3(1.0e-7), abs(ray) < vec3(1.0e-7));
}

/// Where a ray goes into a box and where it comes out. It gets one over the ray. The second is not behind the first when the ray
/// does not meet the box.
fn through(number: u32, inverse: vec3<f32>) -> vec2<f32> {
    let one = fog.boxes[number].low * inverse;
    let other = fog.boxes[number].high * inverse;
    let near = min(one, other);
    let far = max(one, other);
    return vec2(max(max(near.x, near.y), max(near.z, 0.0)), min(min(far.x, far.y), far.z));
}

/// How much fog is on a part of a ray, with the colour of each box times what is of it.
fn between(inverse: vec3<f32>, start: f32, end: f32) -> vec4<f32> {
    var sum = vec4(0.0);
    for (var number = 0u; number < arrayLength(&fog.boxes); number++) {
        let one = through(number, inverse);
        let part = max(min(end, one.y) - max(start, one.x), 0.0) * fog.boxes[number].density;
        sum += vec4(fog.boxes[number].colour, 1.0) * part;
    }
    return sum;
}

/// From where to where there can be fog on a ray. The second is not behind the first when there is none.
fn with_fog(inverse: vec3<f32>) -> vec2<f32> {
    var all = vec2(1.0e9, 0.0);
    for (var number = 0u; number < arrayLength(&fog.boxes); number++) {
        let one = through(number, inverse);
        if (one.y > one.x) {
            all = vec2(min(all.x, one.x), max(all.y, one.y));
        }
    }
    return all;
}

/// Whether the light comes to a place of a ray, or how much of it does. Farther away than the shadows go, all of it does.
fn is_lit(ray: vec3<f32>, far: f32) -> f32 {
    // Without a branch the card can ask for several looks at once.
    let farther = dot(vec4<u32>(vec4(far) >= fog.bounds), vec4(1u));
    let cascade = min(farther, fog.cascade_count - 1u);
    let place = (fog.cascades[cascade] * vec4(ray * far, 1.0)).xyz;
    let lit = textureSampleCompareLevel(shadows, compare, place.xy, fog.first_map + cascade, place.z);
    return select(lit, 1.0, farther >= fog.cascade_count);
}

/// How much of the light goes on along the ray to the camera (Henyey and Greenstein).
fn toward(ray: vec3<f32>) -> f32 {
    let around = 1.0 + fog.ahead * fog.ahead - 2.0 * fog.ahead * dot(ray, fog.sun) / length(ray);
    return (1.0 - fog.ahead * fog.ahead) / (around * sqrt(around)) * 0.07957747;
}

@compute @workgroup_size(8, 8)
fn fill(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(cells);
    if (any(id.xy >= size.xy)) {
        return;
    }
    let ray = ray_at((vec2<f32>(id.xy) + 0.5) / vec2<f32>(size.xy) * fog.size);
    let long = length(ray);
    let inverse = inverse_of(ray);
    let all = with_fog(inverse);
    let light = fog.light * toward(ray);
    var sum = vec3(0.0);
    var left = 1.0;
    var start = 0.0;
    for (var layer = 0u; layer < size.z; layer++) {
        let end = end_of(layer, size.z);
        let one = max(start, all.x);
        let two = min(end, all.y);
        if (two > one) {
            let here = between(inverse, one, two);
            if (here.w > 0.0) {
                let at = mix(vec4(one), vec4(two), vec4(0.125, 0.375, 0.625, 0.875));
                let lit = vec4(is_lit(ray, at.x), is_lit(ray, at.y), is_lit(ray, at.z), is_lit(ray, at.w));
                // How much light an even fog gives along a way is known exactly, however long the way is.
                let after = left * exp(-here.w * long);
                sum += light * here.rgb / here.w * (dot(lit, vec4(0.25)) * (left - after));
                left = after;
            }
        }
        textureStore(cells, vec3(id.xy, layer), vec4(sum, 1.0 - left));
        start = end;
    }
}

/// One of the three corners of a triangle that covers the whole picture.
@vertex
fn whole(@builtin(vertex_index) number: u32) -> @builtin(position) vec4<f32> {
    let place = vec2(f32((number << 1u) & 2u), f32(number & 2u));
    return vec4(place * 2.0 - 1.0, 0.0, 1.0);
}

/// How far away the wall of a pixel is.
fn wall_at(position: vec4<f32>) -> f32 {
    // Nothing is farther away than 0.
    let depth = textureLoad(depths, vec2<i32>(position.xy), 0);
    return fog.near / max(depth + fog.beyond, 1.0e-9);
}

@fragment
fn put(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let ray = ray_at(position.xy - fog.at);
    let wall = wall_at(position);
    let layers = textureDimensions(grid).z;
    // The wall is in this layer.
    let part = log2(max(wall / fog.nearest, 1.0)) / fog.stretch;
    let layer = min(u32(part * f32(layers)), layers - 1u);
    var start = 0.0;
    if (layer > 0u) {
        start = end_of(layer - 1u, layers);
    }
    let ends = vec3(start, wall, end_of(layer, layers));
    let inverse = inverse_of(ray);
    var before = vec3(0.0);
    for (var number = 0u; number < arrayLength(&fog.boxes); number++) {
        let one = through(number, inverse);
        before += max(min(ends, vec3(one.y)) - one.x, vec3(0.0)) * fog.boxes[number].density;
    }
    // How much of what is behind it the fog hides, up to each of these ends.
    let hides = 1.0 - exp(-before * length(ray));
    if (hides.y <= 0.0) {
        discard;
    }
    // So much of the fog of this layer is before the wall.
    var share = clamp((hides.y - hides.x) / max(hides.z - hides.x, 1.0e-9), 0.0, 1.0);
    if (wall < ends.z) {
        // The cell goes on behind the wall, where the sun may shine on fog that nobody sees. So one more look says whether there is
        // light before it.
        share *= is_lit(ray, mix(start, wall, 0.5));
    }
    // The middle of a cell has what there is at its far end.
    let place = vec3((position.xy - fog.at) / fog.size, (f32(layer) - 0.5 + share) / f32(layers));
    let cell = textureSampleLevel(grid, smooth_sampler, place, 0.0);
    // The cells say how bright the fog is on average up to there, and the pixel how much of it there is.
    return vec4(cell.rgb / max(cell.a, 1.0e-6) * mix(hides.x, hides.z, share), hides.y);
}

@fragment
fn exact(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let ray = ray_at(position.xy - fog.at);
    let inverse = inverse_of(ray);
    let all = with_fog(inverse);
    let step = max(min(all.y, wall_at(position)) - all.x, 0.0) / f32(fog.steps);
    var sum = vec3(0.0);
    var left = 1.0;
    for (var number = 0u; number < fog.steps && step > 0.0; number++) {
        let start = all.x + f32(number) * step;
        let here = between(inverse, start, start + step);
        let after = left * exp(-here.w * length(ray));
        sum += here.rgb / max(here.w, 1.0e-9) * (is_lit(ray, start + 0.5 * step) * (left - after));
        left = after;
    }
    return vec4(fog.light * toward(ray) * sum, 1.0 - left);
}
