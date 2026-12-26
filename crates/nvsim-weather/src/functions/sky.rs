// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the functions about the weather that is on: `catalogue/vanilla_weather.toml` and rows of
//! `catalogue/jip_weather.toml`, `catalogue/johnnyguitar_weather.toml`, `catalogue/showoff_weather.toml` and
//! `catalogue/climate_control.toml`.
//!
//! With several players there are several weathers. Which one a script means says [`ScriptWeather`](crate::ScriptWeather),
//! and what it sets is for everybody in that worldspace (P39 of `docs/design/original-places.md`). While nobody plays
//! there is no weather, and no script stops because of that.

use nvsim_script::capabilities::{Asker, Sky, SkyOrder};
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value, form_at, int_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetCurrentWeather", |ctx, _| {
        Ok(Value::Form(sky(ctx)?.weather))
    });
    table.register("GetOutgoingWeather", |ctx, _| {
        Ok(Value::Form(sky(ctx)?.outgoing))
    });
    table.register("GetCurrentClimate", |ctx, _| {
        Ok(Value::Form(sky(ctx)?.climate))
    });
    table.register("GetWindDirection", |ctx, _| {
        Ok(Value::Float(sky(ctx)?.wind))
    });
    table.register("IsNight", |ctx, args| {
        // A place without a climate has no night. `[hypothesis]`, as no page speaks of one.
        let named = match args.first() {
            Some(Value::Form(climate)) => *climate,
            _ => None,
        };
        let climate = named.or(sky(ctx)?.climate);
        let is_night = climate.map(|climate| ctx.weather()?.is_night(climate));
        Ok(Value::Int(is_night.transpose()?.unwrap_or(false).into()))
    });
    table.register("GetMoonPhase", |ctx, _| {
        let climate = sky(ctx)?.climate;
        let phase = climate.map(|climate| ctx.weather()?.moon_phase(climate));
        Ok(Value::Int(phase.transpose()?.unwrap_or(0)))
    });

    table.register("SetWeather", |ctx, args| {
        let weather = form_at(args, 0, "weather")?;
        order(ctx, SkyOrder::Weather(weather))
    });
    table.register("SetCurrentClimate", |ctx, args| {
        let climate = form_at(args, 0, "climate")?;
        order(ctx, SkyOrder::Climate(Some(climate)))?;
        Ok(Value::Form(Some(climate)))
    });
    table.register("ForceClimate", |ctx, args| {
        let climate = match args.first() {
            Some(_) => Some(form_at(args, 0, "climate")?),
            None => None,
        };
        order(ctx, SkyOrder::Climate(climate))
    });
    table.register("RefreshCurrentClimate", |ctx, _| {
        order(ctx, SkyOrder::Refresh)
    });
    table.register("SetWindDirection", |ctx, args| {
        let degrees = match args.first() {
            Some(Value::Float(degrees)) => *degrees,
            _ => 0.0,
        };
        order(ctx, SkyOrder::Wind(degrees))
    });
    table.register("TriggerLightningFX", |ctx, _| {
        order(ctx, SkyOrder::Lightning)
    });
    table.register("SetWeatherTransitionTimeOverride", |ctx, args| {
        let seconds = int_at(args, 0).unwrap_or_default();
        ctx.weather()?.set_change_time(seconds);
        Ok(Value::Nothing)
    });
}

fn asker(ctx: &BodyCtx<'_>) -> Asker {
    Asker {
        on: ctx.reference().ok(),
        acting: ctx.players().acting(),
    }
}

fn sky(ctx: &mut BodyCtx<'_>) -> Result<Sky, CallError> {
    let asker = asker(ctx);
    Ok(ctx.weather()?.sky(asker).unwrap_or_default())
}

fn order(ctx: &mut BodyCtx<'_>, order: SkyOrder) -> Result<Value, CallError> {
    let asker = asker(ctx);
    ctx.weather()?.order(asker, order)?;
    Ok(Value::Nothing)
}
