// SPDX-License-Identifier: GPL-3.0-only
//
// Where the light of a lamp ends: `nvengine_wgpu_seam::walls`. `light.wesl` asks it for every lamp that has a map of what is around it,
// so a material that takes its light from there has the buffer `WALLS` at the binding of this file.
//
// A map says for 62 by 62 directions how far something is, and the numbers of its rim are those across the edge. The directions are
// those of `WallsState::ways` in `nvengine-render`: all sides of the lamp folded into a square, as one folds an octahedron. Where the
// edge of a thing goes through a number, it says how much of it that thing is, and how far what is beside it is.

struct Walls {
    /// So many maps have room here.
    count: u32,
    /// One map after the other, a row after the other. The lowest 13 bits are how far the nearest thing is, the next 13 how far what is
    /// beside it, and with all of these bits it is as far as the light of the lamp reaches. The last 6 bits are how much of the number
    /// that nearest thing is.
    maps: array<u32>,
}

@if(BINDLESS) {
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<storage> all_walls: binding_array<Walls>;
/// Which of them is that of the material. Whoever draws a surface sets it before it asks for the light.
var<private> of_material: u32;
}
@else
@group(constants::MATERIAL_BIND_GROUP) @binding(55) var<storage> walls: Walls;

/// The numbers of `WallsState`.
const SIDE: u32 = 64u;
const INNER: f32 = 62.0;

/// How much nearer to the lamp a thing is than a place at least, so that it takes light from it: in metres, and for each metre from
/// the lamp. From here to twice as much it takes more and more, so that no shadow has a hard step. It is the same for the next two.
const BEFORE: vec2<f32> = vec2(0.03, 0.005);
/// How high it is over the surface at least. The solid shape of a wall is not quite where the wall is seen.
const ABOVE: vec2<f32> = vec2(0.12, 0.01);
/// The first two for a place that faces away from the lamp, where nothing is over the surface. A direction of the map is that wide.
const BEHIND: vec2<f32> = vec2(0.08, 0.035);

/// How much of the light of a lamp comes to a place, from 0 to 1. `mark` is what `walls::mark` made for the lamp, `normal` the way the
/// surface faces without its bumps.
fn comes_through(mark: f32, lamp: vec3<f32>, reach: f32, place: vec3<f32>, normal: vec3<f32>) -> f32 {
    if mark < 1.0 {
        return 1.0;
    }
    let map = u32(mark) - 1u;
    if map >= room() {
        return 1.0;
    }
    let way = place - lamp;
    let away = max(length(way), 1.0e-6);
    let at = (folded(way / away) * 0.5 + 0.5) * INNER + 0.5;
    let first = vec2<u32>(at);
    let share = fract(at);
    let start = map * SIDE * SIDE + first.y * SIDE + first.x;
    let numbers = vec4(number(start), number(start + 1u), number(start + SIDE), number(start + SIDE + 1u));
    let near = max(vec4<f32>(numbers & vec4(0x1fffu)) / 8191.0, vec4(1.0e-5)) * reach;
    // Each of the four has its share of the place.
    let parts = vec4(1.0 - share.x, share.x, 1.0 - share.x, share.x) * vec4(vec2(1.0 - share.y), vec2(share.y));
    var takes = vec4(0.0);
    if dot(normal, way) < 0.0 {
        // Without this most pixels would do all of the rest for nothing. Something in a direction next to that of the place is nearer
        // to the lamp along the way than it is itself, by three thousandths at most.
        if all(near * 0.997 + BEFORE.x + BEFORE.y * away >= vec4(away)) {
            return 1.0;
        }
        // All four numbers around the place are worked out at once, in the lanes of `vec4`, so that no compiler unrolls a loop
        // around them and `taken_by` is not written into the shader again and again: `taken_by_all`.
        let corner = direction(first);
        let east = direction(first + vec2(1u, 0u));
        let south = direction(first + vec2(0u, 1u));
        let south_east = direction(first + vec2(1u, 1u));
        let x = vec4(corner.x, east.x, south.x, south_east.x);
        let y = vec4(corner.y, east.y, south.y, south_east.y);
        let z = vec4(corner.z, east.z, south.z, south_east.z);
        let of_near = taken_by_all(x * near, y * near, z * near, way, away, normal);
        // Where the edge of a thing goes through a number, what is beside it takes its place by so much, as the last six bits
        // of the number say.
        let beside = vec4<f32>((numbers >> vec4(13u)) & vec4(0x1fffu)) / 8191.0 * reach;
        let of_beside = taken_by_all(x * beside, y * beside, z * beside, way, away, normal);
        takes = mix(of_beside, of_near, vec4<f32>(numbers >> vec4(26u)) / 63.0);
    } else {
        let beside = vec4<f32>((numbers >> vec4(13u)) & vec4(0x1fffu)) / 8191.0 * reach;
        let shares = vec4<f32>(numbers >> vec4(26u)) / 63.0;
        let deep = BEHIND.x + BEHIND.y * away;
        takes = mix(saturate((away - beside) / deep - 1.0), saturate((away - near) / deep - 1.0), shares);
    }
    // The part after the point says how much of the shadows is there: 0.5 is all.
    return 1.0 - dot(parts, takes) * saturate(fract(mark) * 2.0);
}

/// How much light something takes from four places at once, each of which faces the lamp, both seen from the lamp: `x`, `y` and `z`
/// hold the parts of the four directions. What ends on the plane of the surface itself has no height over it, however slant the light
/// is. And what ends over it but behind the place, such as on the wall that a floor goes to, is not in the way.
fn taken_by_all(x: vec4<f32>, y: vec4<f32>, z: vec4<f32>, way: vec3<f32>, away: f32, normal: vec3<f32>) -> vec4<f32> {
    let high = x * normal.x + y * normal.y + z * normal.z - dot(way, normal);
    let nearer = away - (x * way.x + y * way.y + z * way.z) / away;
    return saturate(high / (ABOVE.x + ABOVE.y * away) - 1.0) * saturate(nearer / (BEFORE.x + BEFORE.y * away) - 1.0);
}

fn room() -> u32 {
    @if(BINDLESS)
    return all_walls[of_material].count;
    @else
    return walls.count;
}

/// A number of the maps.
fn number(index: u32) -> u32 {
    @if(BINDLESS)
    return all_walls[of_material].maps[index];
    @else
    return walls.maps[index];
}

/// Where a direction is on the square, from -1 to 1.
fn folded(way: vec3<f32>) -> vec2<f32> {
    let flat = way.xz / (abs(way.x) + abs(way.y) + abs(way.z));
    return select(turned(flat), flat, way.y >= 0.0);
}

/// The direction of a number of a map.
fn direction(number: vec2<u32>) -> vec3<f32> {
    var at = (vec2<f32>(number) - 0.5) / INNER * 2.0 - 1.0;
    // What is over the edge is on the other side of the middle of that edge.
    if abs(at.x) > 1.0 {
        at = vec2(sign(at.x) * 2.0 - at.x, -at.y);
    }
    if abs(at.y) > 1.0 {
        at = vec2(-at.x, sign(at.y) * 2.0 - at.y);
    }
    let up = 1.0 - abs(at.x) - abs(at.y);
    let flat = select(turned(at), at, up >= 0.0);
    return normalize(vec3(flat.x, up, flat.y));
}

/// The lower half of the octahedron is folded over the edges of the upper one.
fn turned(at: vec2<f32>) -> vec2<f32> {
    return (1.0 - abs(at.yx)) * select(vec2(-1.0), vec2(1.0), at >= vec2(0.0));
}
