// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the functions that read and set a value of a weather, a climate, a region, a worldspace or a cell: rows
//! of `catalogue/jip_weather.toml` and `catalogue/johnnyguitar_weather.toml`.
//!
//! What a script asks of a form that is not there, or by a number that the page of the function does not have, stops it at
//! the call with the reason. No page says what the extender does then, so that is a `[hypothesis]`.

use nvsim_script::capabilities::WeatherField;
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value, form_at, int_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    weather(table);
    climate(table);
    let register = &mut |name: &str, body| table.register(name, body);
    register("GetRegionWeatherPriority", |ctx, args| {
        get(ctx, args, WeatherField::Priority)
    });
    register("SetRegionWeatherPriority", |ctx, args| {
        set(ctx, args, WeatherField::Priority, 1)
    });
    register("GetRegionWeatherOverride", |ctx, args| {
        get(ctx, args, WeatherField::Overrides)
    });
    register("SetRegionWeatherOverride", |ctx, args| {
        set(ctx, args, WeatherField::Overrides, 1)
    });
    for name in ["GetWorldspaceClimate", "GetCellClimate"] {
        register(name, |ctx, args| get(ctx, args, WeatherField::Climate));
    }
    register("SetWorldspaceClimate", |ctx, args| {
        set_and_give(ctx, args, WeatherField::Climate, 1)
    });
    register("SetCellClimate", |ctx, args| {
        set(ctx, args, WeatherField::Climate, 1)
    });
}

fn weather(table: &mut FunctionTable) {
    table.register("GetWeatherTraitNumeric", |ctx, args| {
        get(ctx, args, WeatherField::Number(number(args, 1)))
    });
    table.register("SetWeatherTraitNumeric", |ctx, args| {
        set_and_give(ctx, args, WeatherField::Number(number(args, 1)), 2)
    });
    table.register("GetWeatherRGBColor", |ctx, args| {
        get(ctx, args, color(args, 3))
    });
    table.register("SetWeatherRGBColor", |ctx, args| {
        set_and_give(ctx, args, color(args, 4), 3)
    });
    table.register("GetWeatherImageSpaceMod", |ctx, args| {
        get(ctx, args, WeatherField::Screen(number(args, 1)))
    });
    // Without a modifier it sets none, as the page shows.
    table.register("SetWeatherImageSpaceMod", |ctx, args| {
        set_and_give(ctx, args, WeatherField::Screen(number(args, 1)), 2)
    });
    table.register("GetWeatherTexture", |ctx, args| {
        get(ctx, args, WeatherField::Picture(number(args, 1)))
    });
    table.register("SetWeatherTexture", |ctx, args| {
        set(ctx, args, WeatherField::Picture(number(args, 1)), 2)
    });
    table.register("GetWeatherPrecipitationModel", |ctx, args| {
        get(ctx, args, WeatherField::Falls)
    });
    table.register("SetWeatherPrecipitationModel", |ctx, args| {
        set(ctx, args, WeatherField::Falls, 1)
    });
}

fn climate(table: &mut FunctionTable) {
    table.register("GetClimateTraitNumeric", |ctx, args| {
        get(ctx, args, WeatherField::ClimateNumber(number(args, 1)))
    });
    table.register("SetClimateTraitNumeric", |ctx, args| {
        set_and_give(ctx, args, WeatherField::ClimateNumber(number(args, 1)), 2)
    });
    table.register("GetClimateNightSkyModel", |ctx, args| {
        get(ctx, args, WeatherField::NightSky)
    });
    table.register("SetClimateNightSkyModel", |ctx, args| {
        set(ctx, args, WeatherField::NightSky, 1)
    });
    table.register("GetClimateSunTexture", |ctx, args| {
        get(ctx, args, WeatherField::Sun)
    });
    table.register("SetClimateSunTexture", |ctx, args| {
        set(ctx, args, WeatherField::Sun, 1)
    });
    table.register("GetClimateSunGlareTexture", |ctx, args| {
        get(ctx, args, WeatherField::Glare)
    });
    table.register("SetClimateSunGlareTexture", |ctx, args| {
        set(ctx, args, WeatherField::Glare, 1)
    });
}

/// The number in this place, which the row says is always there.
fn number(args: &[Value], at: usize) -> i64 {
    int_at(args, at).unwrap_or_default()
}

/// The colour that the second and the third argument name, with the layer in this place when there is one.
fn color(args: &[Value], layer: usize) -> WeatherField {
    WeatherField::Color {
        kind: number(args, 1),
        time: number(args, 2),
        layer: int_at(args, layer),
    }
}

fn get(ctx: &mut BodyCtx<'_>, args: &[Value], field: WeatherField) -> Result<Value, CallError> {
    ctx.weather()?.field(form_at(args, 0, "form")?, field)
}

/// Sets the field of the first argument to the argument in this place.
fn set(
    ctx: &mut BodyCtx<'_>,
    args: &[Value],
    field: WeatherField,
    at: usize,
) -> Result<Value, CallError> {
    let value = args.get(at).cloned().unwrap_or(Value::Form(None));
    ctx.weather()?
        .set_field(form_at(args, 0, "form")?, field, value)?;
    Ok(Value::Nothing)
}

/// The same, and returns the value that the form has then. The pages say that these functions return the value, and not
/// whether it is the one before or after: a `[hypothesis]`.
fn set_and_give(
    ctx: &mut BodyCtx<'_>,
    args: &[Value],
    field: WeatherField,
    at: usize,
) -> Result<Value, CallError> {
    set(ctx, args, field, at)?;
    get(ctx, args, field)
}
