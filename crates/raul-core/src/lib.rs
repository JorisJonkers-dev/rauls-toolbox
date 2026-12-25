// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Orchestration of Raul's tRusty Toolbox. Terms follow the repository's `GLOSSARY.md`.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

pub mod build_info;
pub mod bundle;
pub mod capabilities;
pub mod checks;
pub mod config;
pub mod context;
pub mod contracts;
pub mod data;
pub mod detect;
pub mod display;
pub mod engine;
pub mod game_folder;
pub mod game_ini;
pub mod game_settings;
pub mod history;
pub mod instance_lock;
pub mod journal;
pub mod netfail;
pub mod nexus;
pub mod pinned;
pub mod playtime;
pub mod sandbox;
pub mod selfupdate;
pub mod setup;
pub mod sort_rules;
pub mod space;
pub mod stability;
pub mod stable_point;
pub mod staging;
pub mod update;
pub mod versions;
