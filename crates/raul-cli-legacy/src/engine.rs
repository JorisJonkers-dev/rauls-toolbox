// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul engine status|channel|update|rollback`: the engine program (ADR-0026). The engine is a program in the storage
//! folder that the Toolbox starts and updates by itself; these commands read and change which one runs. Update
//! reports its steps as `raul-events` lines with `--json`, and the result as a `Result` event.

use std::io::Write;
use std::path::{Path, PathBuf};

use nvbase_fetch::Fetcher;
use nvbase_fetch_curl::CurlFetcher;
use raul_core::build_info;
use raul_core::context::Context;
use raul_core::data;
use raul_core::engine::{self, Channel, Probe, Program};
use raul_core::instance_lock::InstanceGuard;
use raul_drivers::events::Event;
use serde_json::{Value, json};

use crate::lod::configured_instance;
use crate::printer::Printer;

const USAGE_LINE: &str = "engine takes `status`, `channel <stable|latest>`, `update [--to <version>]`, `rollback` or `remove <version>`, each with [--instance <dir>] [--json] (the Instance is the one `raul config` sets)";

/// Runs `raul engine ...` against the person's engine store, with the network and the engine program.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let Some(root) = data::folder().map(|d| d.join("engine")) else {
        let _ = writeln!(err, "raul: the data folder cannot be found");
        return crate::FAILED;
    };
    let instance = configured_instance(ctx);
    run_with(
        &root,
        &CurlFetcher::default(),
        &Program,
        engine::system_marker(),
        engine::TESTED,
        build_info::development(),
        instance.as_deref(),
        args,
        out,
        err,
    )
}

/// [`run`] with the store folder, the network, the program, the list of tested engines, whether this is a development
/// build and the configured Instance given: how the tests run it without the network and without a program.
/// `--instance <dir>` overrides the configured Instance. A development build is built with its own engine from
/// source: it offers no engine update and installs none (ADR-0026, decision 6).
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_with(
    root: &Path,
    fetcher: &dyn Fetcher,
    probe: &dyn Probe,
    system: &str,
    tested: &[&str],
    development: bool,
    configured: Option<&Path>,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let json = args.iter().any(|a| a == "--json");
    let mut instance: Option<PathBuf> = configured.map(Path::to_path_buf);
    let mut words: Vec<&str> = Vec::new();
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => {}
            "--instance" => match rest.next() {
                Some(dir) => instance = Some(PathBuf::from(dir)),
                None => return crate::usage(err, "--instance needs a folder"),
            },
            other => words.push(other),
        }
    }
    let instance = instance.as_deref();
    let result = match words.as_slice() {
        ["status"] => engine::status(root).map(|s| {
            let mut doc = json!(s);
            doc["development"] = json!(development);
            (doc, format!("engine: {}", describe_status(&s, development)))
        }),
        ["status", "--check"] => {
            status_checked(root, fetcher, system, tested, development).map(|(doc, s)| {
                let text = describe_status(&s, development);
                (doc, format!("engine: {text}"))
            })
        }
        ["remove", version] => locked(instance, || engine::remove(root, version))
            .map(|s| (json!(s), format!("engine {version} is removed"))),
        ["channel", word] => match Channel::parse(word) {
            Some(channel) => engine::set_channel(root, channel).map(|s| {
                (
                    json!(s),
                    format!("updates follow the {} channel", channel.name()),
                )
            }),
            None => return crate::usage(err, &format!("{word} is not a channel\n{USAGE_LINE}")),
        },
        ["rollback"] => locked(instance, || engine::rollback(root)).map(|s| {
            (
                json!(s),
                format!("engine: {}", describe_status(&s, development)),
            )
        }),
        ["update", ..] if development => {
            return refuse_update(json, out, err);
        }
        ["update"] => {
            return update(
                root, fetcher, probe, system, tested, instance, None, json, out, err,
            );
        }
        ["update", "--to", version] => {
            return update(
                root,
                fetcher,
                probe,
                system,
                tested,
                instance,
                Some(version),
                json,
                out,
                err,
            );
        }
        _ => return crate::usage(err, USAGE_LINE),
    };
    finish(json, result, out, err)
}

/// What `raul engine update` says in a development build, which has its engine built from source.
fn refuse_update(json: bool, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let why = build_info::NO_ENGINE_UPDATES;
    if json {
        let _ = writeln!(out, "{}", json!({ "ok": false, "error": why }));
    } else {
        let _ = writeln!(err, "raul: {why}");
    }
    crate::REFUSED
}

/// Runs `change` while the Instance is locked. A game that runs holds the Instance lock (ADR-0016), so the engine
/// does not change under it: the change is refused with the reason. With no Instance there is no game to keep, so
/// nothing is locked.
fn locked<T>(
    instance: Option<&Path>,
    change: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let Some(dir) = instance else {
        return change();
    };
    let _guard = InstanceGuard::acquire(dir, "engine")
        .map_err(|why| format!("stop the game first: {why}"))?;
    change()
}

#[allow(clippy::too_many_arguments)]
fn update(
    root: &Path,
    fetcher: &dyn Fetcher,
    probe: &dyn Probe,
    system: &str,
    tested: &[&str],
    instance: Option<&Path>,
    to: Option<&str>,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let mut printer = Printer {
        command: "engine",
        out,
        err,
        json,
        seq: 0,
        last_percent: None,
    };
    let result = locked(instance, || {
        engine::update(
            root,
            fetcher,
            probe,
            system,
            tested,
            instance,
            to,
            &mut |step| {
                if json {
                    printer.emit(Event::Phase {
                        phase: step.phase.to_owned(),
                    });
                } else {
                    let _ = writeln!(printer.err, "{}", step.message);
                }
            },
        )
    });
    match result {
        Ok(installed) => {
            let text = if installed.reused {
                format!("engine {} is now the one that runs", installed.active)
            } else {
                format!(
                    "engine {} is installed; it runs from the next play",
                    installed.active
                )
            };
            let doc = json!({ "ok": true, "result": installed });
            if json {
                printer.emit(Event::Result { result: doc });
            } else {
                let _ = writeln!(printer.out, "{text}");
            }
            crate::OK
        }
        Err(why) => {
            let doc = json!({ "ok": false, "error": why });
            if json {
                printer.emit(Event::Result { result: doc });
            } else {
                let _ = writeln!(printer.err, "raul: {why}");
            }
            crate::FAILED
        }
    }
}

/// Prints a result: the document with `--json`, else its sentence. A failure goes to standard error.
fn finish(
    json: bool,
    result: Result<(Value, String), String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    match result {
        Ok((doc, text)) => {
            let line = if json {
                format!("{}\n", json!({ "ok": true, "result": doc }))
            } else {
                format!("{text}\n")
            };
            crate::write_or_fail(out, err, &line)
        }
        Err(why) => {
            if json {
                let _ = writeln!(out, "{}", json!({ "ok": false, "error": why }));
            } else {
                let _ = writeln!(err, "raul: {why}");
            }
            crate::FAILED
        }
    }
}

/// The status with the release the channel would install now (`offered`), read from the release list. A list that
/// cannot be read is an error, so the person hears why nothing is offered.
fn status_checked(
    root: &Path,
    fetcher: &dyn Fetcher,
    system: &str,
    tested: &[&str],
    development: bool,
) -> Result<(Value, engine::Status), String> {
    let s = engine::status(root)?;
    // A development build offers no engine, so the release list is not even fetched.
    if development {
        let mut doc = json!(s);
        doc["offered"] = Value::Null;
        doc["development"] = json!(true);
        return Ok((doc, s));
    }
    let list = engine::read(fetcher, engine::RELEASES_URL)?;
    let all = engine::candidates(&list, system)?;
    let offered = engine::offered(&all, s.channel, tested).map(|c| {
        // The notes are optional: a manifest that cannot be read leaves the offer without them.
        let notes = c
            .manifest_url
            .as_deref()
            .and_then(|url| engine::read(fetcher, url).ok())
            .and_then(|text| engine::manifest_notes(&text).ok())
            .unwrap_or_default();
        json!({ "version": c.version, "kind": c.kind, "notes": notes })
    });
    let mut doc = json!(s);
    doc["offered"] = offered.unwrap_or(Value::Null);
    doc["development"] = json!(false);
    Ok((doc, s))
}

fn describe_status(s: &engine::Status, development: bool) -> String {
    match &s.active {
        Some(v) => format!("engine {v} runs ({} channel)", s.channel.name()),
        None if development => format!(
            "the engine built from source runs, {} ({} channel)",
            s.built_in,
            s.channel.name()
        ),
        None => format!(
            "the built-in engine {} runs ({} channel)",
            s.built_in,
            s.channel.name()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_fetch::{FetchDone, FetchError, FetchRequest, TempFile};
    use nvbase_jobs::{CancelToken, ProgressSink};
    use nvdata_testkit::TempDir;

    /// Nothing can be fetched.
    struct NoNet;

    impl Fetcher for NoNet {
        fn fetch(
            &self,
            _: &FetchRequest,
            _: &mut TempFile,
            _: &mut dyn ProgressSink,
            _: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            Err(FetchError::Offline("offline in tests".to_owned()))
        }
    }

    struct NoProgram;

    impl Probe for NoProgram {
        fn describe(&self, _: &Path) -> Result<engine::Describe, String> {
            Err("no program in tests".into())
        }
        fn check(&self, _: &Path, _: &Path) -> Result<(), String> {
            Err("no program in tests".into())
        }
    }

    fn call(root: &Path, args: &[&str]) -> (u8, String, String) {
        call_as(root, false, args)
    }

    fn call_as(root: &Path, development: bool, args: &[&str]) -> (u8, String, String) {
        let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_with(
            root,
            &NoNet,
            &NoProgram,
            "linux",
            &[],
            development,
            None,
            &args,
            &mut out,
            &mut err,
        );
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn status_says_the_built_in_engine_runs_when_nothing_is_installed() {
        let dir = TempDir::new("engine-cli");
        let (code, out, _) = call(dir.path(), &["status"]);
        assert_eq!(code, 0);
        assert_eq!(
            out,
            format!(
                "engine: the built-in engine {} runs (stable channel)\n",
                engine::BUILT_IN_VERSION
            )
        );
    }

    #[test]
    fn a_development_build_says_its_engine_is_built_from_source() {
        let dir = TempDir::new("engine-cli");
        let (code, out, _) = call_as(dir.path(), true, &["status"]);
        assert_eq!(code, 0);
        assert!(out.contains("built from source"), "{out}");
        let (_, out, _) = call_as(dir.path(), true, &["status", "--json"]);
        let doc: Value = serde_json::from_str(out.trim()).unwrap();
        assert_eq!(doc["result"]["development"], true);
    }

    #[test]
    fn a_development_build_offers_no_engine_and_never_asks_the_network() {
        let dir = TempDir::new("engine-cli");
        // NoNet fails every fetch: a release build reading the list would fail, a development build does not read it.
        let (code, out, _) = call_as(dir.path(), true, &["status", "--check", "--json"]);
        assert_eq!(code, 0, "{out}");
        let doc: Value = serde_json::from_str(out.trim()).unwrap();
        assert!(doc["result"]["offered"].is_null());
        assert_eq!(doc["result"]["development"], true);
        let (code, _, _) = call_as(dir.path(), false, &["status", "--check", "--json"]);
        assert_eq!(code, crate::FAILED, "a release build does read the list");
    }

    #[test]
    fn a_development_build_installs_no_engine() {
        let dir = TempDir::new("engine-cli");
        for words in [&["update"][..], &["update", "--to", "0.30.0"][..]] {
            let (code, _, err) = call_as(dir.path(), true, words);
            assert_eq!(code, crate::REFUSED, "{words:?}");
            assert!(err.contains("local development build"), "{err}");
        }
        let (code, out, _) = call_as(dir.path(), true, &["update", "--json"]);
        assert_eq!(code, crate::REFUSED);
        assert!(out.contains("\"ok\":false"), "{out}");
        let (_, _, err) = call_as(dir.path(), false, &["update"]);
        assert!(
            !err.contains("local development build"),
            "a release build tries: {err}"
        );
    }

    #[test]
    fn status_json_is_a_document_with_ok_and_the_result() {
        let dir = TempDir::new("engine-cli");
        let (code, out, _) = call(dir.path(), &["status", "--json"]);
        assert_eq!(code, 0);
        let doc: Value = serde_json::from_str(out.trim()).unwrap();
        assert_eq!(doc["ok"], true);
        assert_eq!(doc["result"]["channel"], "stable");
        assert!(doc["result"]["active"].is_null());
        assert_eq!(doc["result"]["built_in"], engine::BUILT_IN_VERSION);
    }

    #[test]
    fn channel_sets_the_channel_and_refuses_a_name_it_does_not_know() {
        let dir = TempDir::new("engine-cli");
        let (code, out, _) = call(dir.path(), &["channel", "latest"]);
        assert_eq!(code, 0);
        assert_eq!(out, "updates follow the rolling channel\n");
        let (code, _, err) = call(dir.path(), &["channel", "beta"]);
        assert_eq!(code, crate::USAGE);
        assert!(err.contains("beta is not a channel"));
    }

    #[test]
    fn rollback_without_an_earlier_engine_fails_in_plain_words() {
        let dir = TempDir::new("engine-cli");
        let (code, _, err) = call(dir.path(), &["rollback"]);
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("no earlier engine"));
        let (code, out, _) = call(dir.path(), &["rollback", "--json"]);
        assert_eq!(code, crate::FAILED);
        assert!(out.contains("\"ok\":false"));
    }

    #[test]
    fn update_without_a_release_list_fails_and_says_why() {
        let dir = TempDir::new("engine-cli");
        let (code, _, err) = call(
            dir.path(),
            &["update", "--instance", dir.path().to_str().unwrap()],
        );
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("offline in tests"));
    }

    #[test]
    fn update_needs_an_instance_to_check_the_engine_against() {
        let dir = TempDir::new("engine-cli");
        let (code, _, err) = call(dir.path(), &["update"]);
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("raul config"), "{err}");
    }

    #[test]
    fn rollback_and_remove_are_refused_while_the_instance_is_in_use() {
        let dir = TempDir::new("engine-cli");
        let instance = TempDir::new("engine-cli-instance");
        std::fs::write(instance.path().join(nvmod_instance::INSTANCE_FILE), "{}\n").unwrap();
        let held = InstanceGuard::acquire(instance.path(), "test").unwrap();
        let dir_str = instance.path().to_str().unwrap();
        let (code, _, err) = call(dir.path(), &["rollback", "--instance", dir_str]);
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("stop the game first"), "{err}");
        let (code, _, err) = call(dir.path(), &["remove", "0.27.0", "--instance", dir_str]);
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("stop the game first"), "{err}");
        let (code, _, err) = call(dir.path(), &["update", "--instance", dir_str]);
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("stop the game first"), "{err}");
        drop(held);
        let (code, _, err) = call(dir.path(), &["rollback", "--instance", dir_str]);
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("no earlier engine"), "{err}");
    }

    #[test]
    fn update_json_emits_phase_events_and_a_result_line() {
        let dir = TempDir::new("engine-cli");
        let args: Vec<String> = vec!["update".into(), "--json".into()];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let instance = dir.path().join("instance");
        let code = run_with(
            dir.path(),
            &NoNet,
            &NoProgram,
            "linux",
            &[],
            false,
            Some(&instance),
            &args,
            &mut out,
            &mut err,
        );
        assert_eq!(code, crate::FAILED);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("\"phase\":\"download\""), "{text}");
        assert!(text.contains("\"ok\":false"), "{text}");
    }

    #[test]
    fn unknown_words_are_a_usage_error() {
        let dir = TempDir::new("engine-cli");
        assert_eq!(call(dir.path(), &["frobnicate"]).0, crate::USAGE);
        assert_eq!(call(dir.path(), &[]).0, crate::USAGE);
        assert_eq!(call(dir.path(), &["channel"]).0, crate::USAGE);
    }

    #[test]
    fn a_write_that_fails_is_a_failure_code() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("closed"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let dir = TempDir::new("engine-cli");
        let args: Vec<String> = vec!["status".into()];
        let mut err = Vec::new();
        let code = run_with(
            dir.path(),
            &NoNet,
            &NoProgram,
            "linux",
            &[],
            false,
            None,
            &args,
            &mut Broken,
            &mut err,
        );
        assert_eq!(code, crate::FOUND);
    }
}
