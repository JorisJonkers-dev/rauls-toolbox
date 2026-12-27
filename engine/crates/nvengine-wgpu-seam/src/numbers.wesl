// SPDX-License-Identifier: GPL-3.0-only
//
// From the numbers of a file and of a screen to light, and back.
//
// In the games a surface shows the product of two numbers, that of its colour and that of the light: claim C36 of
// `specs/weather/weather-climate-and-day.md`, a `[hypothesis]`. Here light is multiplied. That gives the same product only when the
// way from a number to light is a plain power, and the curve of a screen is none: it is steeper in the dark. With that curve a
// grey of 51 in a light of 70 shows 6 and not 14, and since most lights in the shade have less red than blue, dark things there
// were too blue.
//
// So whatever is lit goes this way:
//
// 1. a material turns the colour that it read into a power with `by_power`;
// 2. it multiplies that with the light, whose colours are powers already (`light_of_number` of `nvengine-render`);
// 3. `in_place` turns the product into the light of a screen with `shown`.
//
// In white light a colour comes back as it was. What has no light on it, such as fire, goes to `behind_fog` as it is.

/// The power by which a number becomes light, as in `light_of_number`.
const POWER: f32 = 2.2;

/// The number for which a screen shows this light. 1 is white in both.
fn to_number(light: vec3<f32>) -> vec3<f32> {
    let dark = light * 12.92;
    let bright = 1.055 * pow(light, vec3(1.0 / 2.4)) - 0.055;
    return select(bright, dark, light <= vec3(0.0031308));
}

/// The light that a screen shows for this number.
fn to_light(number: vec3<f32>) -> vec3<f32> {
    let dark = number / 12.92;
    let bright = pow((number + 0.055) / 1.055, vec3(2.4));
    return select(bright, dark, number <= vec3(0.04045));
}

/// A colour that a texture gave, which is the light of its number on a screen, as the power of that number.
fn by_power(colour: vec3<f32>) -> vec3<f32> {
    return pow(to_number(colour), vec3(POWER));
}

/// The light that a screen shows for the number of which this is the power.
fn shown(power: vec3<f32>) -> vec3<f32> {
    return to_light(pow(power, vec3(1.0 / POWER)));
}
