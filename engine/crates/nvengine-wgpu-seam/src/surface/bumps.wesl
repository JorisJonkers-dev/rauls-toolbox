// SPDX-License-Identifier: GPL-3.0-only
//
// How a texture of directions turns a surface. The ground, things and people import it as `nvengine_wgpu_seam::surface::bumps`,
// so a bump is a bump on all of them. The request `nif-surface-green` asks which way green goes, and its answer changes
// `way_of` alone.

/// Where a spot faces, seen from the surface: how far to where the first number of a place in the texture grows, how far to
/// where the second one grows, and how far out of the surface.
///
/// These are red, green and blue of the file, each from -1 at 0 to 1 at 255. That is claim C18 of `specs/nif/surfaces.md`, a
/// `[hypothesis]`. The other rule for green would give it the other sign, and then bumps would be dents in one direction.
fn way_of(stored: vec3<f32>) -> vec3<f32> {
    return stored * 2.0 - 1.0;
}

/// Where the two numbers of a place in a texture grow along a surface. Both are as long as the direction out of it.
struct Along {
    first: vec3<f32>,
    second: vec3<f32>,
}

/// Along a surface whose corners have a direction from their file. Its fourth number is the side on which the second number
/// grows. Nothing here is brought to length 1 again after it was mixed between the corners, because then the directions of a
/// texture that was made for this surface come out as they went in.
fn along_corners(out: vec3<f32>, first: vec4<f32>) -> Along {
    return Along(first.xyz, first.w * cross(out, first.xyz));
}

/// The same for a surface whose file has no directions. They follow from how much the place in the world and the place in the
/// texture change from one pixel to the next, to the right and down. So it has to be called before anything is decided for a
/// pixel.
fn along_pixels(out: vec3<f32>, place: vec3<f32>, uv: vec2<f32>) -> Along {
    let place_right = dpdx(place);
    let place_down = dpdy(place);
    let uv_right = dpdx(uv);
    let uv_down = dpdy(uv);
    // Two equations with two unknowns. What they would be divided by has only its sign here, because the length is not used.
    // It is 0 where the texture is a point or a line, and then the surface is as smooth as without it.
    let side = sign(uv_right.x * uv_down.y - uv_down.x * uv_right.y);
    let grows_first = side * (place_right * uv_down.y - place_down * uv_right.y);
    let grows_second = side * (place_down * uv_right.x - place_right * uv_down.x);
    let flat = grows_first - out * (dot(out, grows_first) / dot(out, out));
    let first = flat * (length(out) / max(length(flat), 1e-20));
    let second = cross(out, first);
    return Along(first, second * sign(dot(second, grows_second)));
}

/// The direction in the world of a spot on a surface that faces `out`. No spot faces into the surface, whatever a damaged file
/// says or two textures that are mixed.
fn in_world(way: vec3<f32>, along: Along, out: vec3<f32>) -> vec3<f32> {
    return normalize(way.x * along.first + way.y * along.second + max(way.z, 0.01) * out);
}
