// SPDX-License-Identifier: GPL-3.0-only
//
// The tones of a film: what is not close to white stays as it is, and what is brighter comes close to it slowly in the place
// of being cut. The largest of the three colours is rounded off and the other two keep their share of it, so orange
// stays orange. Only far above white some of the colour goes, as in an eye that is dazzled.
//
// The curve above the knee is the one with a white point of Reinhard, Stark, Shirley and Ferwerda, "Photographic Tone
// Reproduction for Digital Images", SIGGRAPH 2002, equation 4. Its slope at the knee is 1, so there is no edge.

@group(0) @binding(0) var picture: texture_2d<f32>;

/// Up to here nothing changes.
const KNEE: f32 = 0.8;
/// This and all above is as bright as a screen can be.
const WHITE: f32 = 12.0;
/// The largest part of the colour that very bright light loses. At four times white it is a third of this, at ten times two
/// thirds. With less the sun would be darker than the glow around it.
const DAZZLED: f32 = 0.9;

/// The largest number that the picture has. Above it there is only infinity, and nothing can be worked out with that.
const MOST: f32 = 65504.0;

fn rounded(largest: f32) -> f32 {
    let over = (largest - KNEE) / (1.0 - KNEE);
    let white = (WHITE - KNEE) / (1.0 - KNEE);
    return KNEE + (1.0 - KNEE) * min(over * (1.0 + over / (white * white)) / (1.0 + over), 1.0);
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let colour = min(textureLoad(picture, vec2<i32>(position.xy), 0), vec4(MOST));
    let largest = max(max(colour.r, colour.g), colour.b);
    if largest <= KNEE {
        return colour;
    }
    let seen = rounded(largest);
    let lost = 1.0 - seen / largest;
    let kept = colour.rgb * (seen / largest);
    return vec4(mix(kept, vec3(seen), DAZZLED * lost * lost * lost * lost), colour.a);
}
