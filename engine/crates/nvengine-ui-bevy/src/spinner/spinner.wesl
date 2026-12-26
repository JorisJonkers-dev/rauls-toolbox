// SPDX-License-Identifier: GPL-3.0-only
//
// Draws one spinner into its box: several samples for each pixel, each at another time of the picture, so an edge is smooth
// and what turns fast is blurred as on a film. Which one it is, is known when the shader is made, so no other is in it.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import package::spinner::shapes::{Sample, Spin, brightness, filmed, toned};
import package::spinner::{
    dial::dial, film::film, geiger::geiger, radiation::radiation, record::record, reels::reels, tape::tape, valve::valve,
    wheel::wheel,
};

@group(1) @binding(0) var<uniform> spin: Spin;

const SAMPLES: i32 = 8;

fn drawn(s: Sample) -> vec4<f32> {
    @if(WHEEL) { return wheel(s, spin); }
    @if(RADIATION) { return radiation(s, spin); }
    @if(REELS) { return reels(s, spin); }
    @if(TAPE) { return tape(s, spin); }
    @if(DIAL) { return dial(s, spin); }
    @if(FILM) { return film(s, spin); }
    @if(GEIGER) { return geiger(s, spin); }
    @if(VALVE) { return valve(s, spin); }
    @if(RECORD) { return record(s, spin); }
    return vec4(0.0);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let shape = in.size.x / in.size.y;
    // From one pixel to the next. The box can be half a pixel off, and the picture can be larger than the box says.
    let step = abs(dpdy(in.uv.y)) + abs(dpdx(in.uv.y));
    let px = 2.0 * step;
    let middle = vec2(2.0 * in.uv.x - 1.0, 1.0 - 2.0 * in.uv.y) * vec2(shape, 1.0);
    var sum = vec4(0.0);
    for (var i = 0; i < SAMPLES; i++) {
        // Spread evenly, whatever their number is.
        let at = fract(vec2(0.5, 0.5) + f32(i) * vec2(0.7548777, 0.5698403)) - 0.5;
        let when = (f32(i) + 0.5) / f32(SAMPLES) - 0.5;
        let one = drawn(Sample(middle + at * px, px, when));
        sum += vec4(filmed(one.rgb), one.a);
    }
    sum /= f32(SAMPLES);
    // Light that covers nothing makes what is behind it lighter. The box can only cover, so it covers as much as it is light.
    let solid = saturate(max(sum.a, max(sum.r, max(sum.g, sum.b))));
    let colour = sum.rgb / max(solid, 1e-4);
    return vec4(mix(colour, toned(brightness(colour), spin), spin.accent.a), solid);
}
