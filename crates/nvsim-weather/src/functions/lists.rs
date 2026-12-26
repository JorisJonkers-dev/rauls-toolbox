// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the functions about the lists of weathers of a climate and a region: rows of
//! `catalogue/jip_weather.toml` and `catalogue/johnnyguitar_weather.toml`.

use nvdata_resolve::FormId;
use nvsim_script::capabilities::ListedWeather;
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value, form_at, int_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetClimateNumWeatherTypes", |ctx, args| {
        let count = list(ctx, args)?.len();
        Ok(Value::Int(i64::try_from(count).unwrap_or(i64::MAX)))
    });
    for name in ["GetClimateNthWeatherType", "GetNthRegionWeatherType"] {
        table.register(name, |ctx, args| {
            Ok(Value::Form(nth(ctx, args)?.map(|one| one.weather)))
        });
    }
    for name in ["GetClimateNthWeatherChance", "GetNthRegionWeatherChance"] {
        table.register(name, |ctx, args| {
            Ok(Value::Int(nth(ctx, args)?.map_or(0, |one| one.chance)))
        });
    }
    for name in ["GetClimateNthWeatherGlobal", "GetNthRegionWeatherGlobal"] {
        table.register(name, |ctx, args| {
            Ok(Value::Form(nth(ctx, args)?.and_then(|one| one.global)))
        });
    }
    table.register("ClimateAddWeatherType", |ctx, args| {
        add(ctx, args)?;
        Ok(Value::Int(1))
    });
    table.register("AddRegionWeather", |ctx, args| {
        add(ctx, args)?;
        Ok(Value::Nothing)
    });
    table.register("ClimateRemoveWeatherType", |ctx, args| {
        Ok(Value::Int(remove(ctx, args)?.into()))
    });
    table.register("RemoveRegionWeather", |ctx, args| {
        remove(ctx, args)?;
        Ok(Value::Nothing)
    });
    table.register("ClearRegionWeathers", |ctx, args| {
        let region = form_at(args, 0, "region")?;
        ctx.weather()?.set_weathers(region, Vec::new())?;
        Ok(Value::Nothing)
    });
    table.register("IsWeatherInRegion", |ctx, args| {
        let weather = weather(args)?;
        let is_in = list(ctx, args)?.iter().any(|one| one.weather == weather);
        Ok(Value::Int(is_in.into()))
    });
}

fn list(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Vec<ListedWeather>, CallError> {
    let of = form_at(args, 0, "climate or region")?;
    ctx.weather()?.weathers(of)
}

/// The entry with the number of the second argument. A list that is shorter has none, and gives no form and no chance.
/// `[hypothesis]`: the pages do not say what happens then.
fn nth(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Option<ListedWeather>, CallError> {
    let place = int_at(args, 1).and_then(|place| usize::try_from(place).ok());
    let list = list(ctx, args)?;
    Ok(place.and_then(|place| list.get(place)).copied())
}

fn weather(args: &[Value]) -> Result<FormId, CallError> {
    form_at(args, 1, "weather")
}

/// Adds a weather at the end of the list, with a chance and perhaps a global. One that is in the list gets the new chance
/// and the new global: `[documented]` for a climate, claim C6 of `specs/script/jip-challenge-class-climate.md`, and a
/// `[hypothesis]` for a region.
fn add(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<(), CallError> {
    let entry = ListedWeather {
        weather: weather(args)?,
        chance: int_at(args, 2).unwrap_or_default(),
        global: match args.get(3) {
            Some(Value::Form(global)) => *global,
            _ => None,
        },
    };
    let mut all = list(ctx, args)?;
    match all.iter_mut().find(|one| one.weather == entry.weather) {
        Some(one) => *one = entry,
        None => all.push(entry),
    }
    let of = form_at(args, 0, "climate or region")?;
    ctx.weather()?.set_weathers(of, all)
}

/// Takes a weather out of the list. Gives whether it was there.
fn remove(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<bool, CallError> {
    let (weather, mut all) = (weather(args)?, list(ctx, args)?);
    let before = all.len();
    all.retain(|one| one.weather != weather);
    let was_there = all.len() < before;
    if was_there {
        let of = form_at(args, 0, "climate or region")?;
        ctx.weather()?.set_weathers(of, all)?;
    }
    Ok(was_there)
}
