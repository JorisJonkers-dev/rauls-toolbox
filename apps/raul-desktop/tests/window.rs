// SPDX-License-Identifier: GPL-3.0-only

//! The window itself, on Linux: the page in the web view, driven through `WebDriver`, on a made-up Instance. It needs the
//! libraries of the web view, its web driver and a screen, which may be a virtual one, so the tests run only when they are
//! asked for. docs/features/desktop-window.md has the command.

#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use nvbase_process::{CommandLine, Limits};
use serde_json::{Value, json};

/// Long enough for a web view on a busy machine. No test waits for it unless it fails.
const SOON: Duration = Duration::from_secs(60);

/// Looks until `found` gives something.
fn wait<T>(what: &str, mut found: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = found() {
            return found;
        }
        assert!(start.elapsed() < SOON, "still not there: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Writes a program for the window to find in the place of one of this machine.
fn program(file: &Path, script: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, format!("#!/bin/sh\n{script}\n")).unwrap();
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(file, mode).unwrap();
}

/// A plugin that holds nothing but its header, and that other plugins may need.
fn empty_master() -> Vec<u8> {
    let mut header = b"HEDR\x0c\0".to_vec();
    header.extend(1.34_f32.to_le_bytes());
    header.extend([0; 8]);
    let mut plugin = b"TES4".to_vec();
    plugin.extend(u32::try_from(header.len()).unwrap().to_le_bytes());
    plugin.extend(1_u32.to_le_bytes());
    plugin.extend([0; 12]);
    plugin.extend(header);
    plugin
}

/// The files below `folder` that have `text` in them.
fn files_with(folder: &Path, text: &str, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            files_with(&path, text, found);
        } else if let Ok(bytes) = std::fs::read(&path)
            && bytes
                .windows(text.len())
                .any(|part| part == text.as_bytes())
        {
            found.push(path);
        }
    }
}

/// An open window on a made-up Instance, and what drives its page.
struct Window {
    root: tempfile::TempDir,
    driver: Child,
    port: u16,
    session: String,
}

impl Window {
    fn open() -> Self {
        Self::open_with(&["one"])
    }

    /// With settings that give the Instance each of these names, and name none of them as the current one.
    fn open_with(names: &[&str]) -> Self {
        let root = tempfile::tempdir().unwrap();
        let at = root.path();
        let (base, folder) = (at.join("game"), at.join("instance"));
        nvmod_testkit::BaseBuilder::steam().write(&base);
        let instance = nvmod_instance::NvmodInstance::create(&folder, &base).unwrap();
        instance.create_profile("Default").unwrap();
        for name in ["Lantern", "Rain"] {
            let shapes = folder.join("mods").join(name).join("meshes");
            std::fs::create_dir_all(&shapes).unwrap();
            std::fs::write(shapes.join(format!("{name}.txt")), name).unwrap();
        }
        let list = folder.join("profiles/Default/modlist.txt");
        std::fs::write(list, "-Lantern\n+Rain\n").unwrap();
        let line = |name: &&str| format!("{name} = '{}'\n", folder.display());
        let folders: String = names.iter().map(line).collect();
        let settings = format!("[instances.folders]\n{folders}");
        std::fs::create_dir(at.join("config")).unwrap();
        std::fs::write(at.join("config/config.toml"), settings).unwrap();
        Self::open_in(root, "Installed")
    }

    /// On a computer where Raul never ran: a copy of the game in one of the usual places, and no settings.
    fn open_first() -> Self {
        let root = tempfile::tempdir().unwrap();
        let game = root.path().join("Games").join("Fallout New Vegas");
        nvmod_testkit::BaseBuilder::steam().write(&game);
        std::fs::write(game.join("Data").join("FalloutNV.esm"), empty_master()).unwrap();
        // A setup that is to pass its check needs the script extender. This is a program that does nothing under its name.
        std::fs::copy(game.join("FalloutNV.exe"), game.join("nvse_1_4.dll")).unwrap();
        Self::open_in(root, "get New Vegas ready")
    }

    /// With the made-up home folder `root`, once the page says `says`.
    fn open_in(root: tempfile::TempDir, says: &str) -> Self {
        Self::open_under(root, says, &[])
    }

    /// The same, with these variables of the environment as well.
    fn open_under(root: tempfile::TempDir, says: &str, more: &[(&str, &str)]) -> Self {
        let at = root.path();
        // In the place of the browser of the player: it keeps the addresses that it is given.
        let keep = format!("echo \"$@\" >> '{}'", at.join("opened").display());
        program(&at.join("bin").join("xdg-open"), &keep);
        // No window of a test reaches the net: this is what curl says without a connection.
        program(&at.join("bin").join("curl"), "exit 6");

        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|free| free.local_addr())
            .unwrap()
            .port();
        let path = std::env::var("PATH").unwrap();
        let mut command = CommandLine::new("WebKitWebDriver")
            .arg(format!("--port={port}"))
            .to_command();
        command
            .env("PATH", format!("{}:{path}", at.join("bin").display()))
            .env("HOME", at)
            .env("RAUL_CONFIG_DIR", at.join("config"))
            .env("RAUL_DATA_DIR", at.join("data"))
            .env("NVMOD_STATE_DIR", at.join("state"))
            .env("NVMOD_TOOLS_DIR", at.join("tools"))
            // The keys of the player stay out of it, whatever this build knows of a keyring.
            .env("RAUL_NO_KEYRING", "1")
            .env_remove("NEXUS_API_KEY")
            .env_remove("NVMOD_RUN_ID")
            // What the driver of Tauri sets, so that the web view can be driven.
            .env("TAURI_AUTOMATION", "true")
            .env("TAURI_WEBVIEW_AUTOMATION", "true")
            .envs(more.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        let driver = command
            .spawn()
            .expect("WebKitWebDriver, which comes with the web view, is on the PATH");
        let mut window = Self {
            root,
            driver,
            port,
            session: String::new(),
        };
        wait("the driver", || {
            TcpStream::connect(("127.0.0.1", port)).ok()
        });
        let options = json!({"binary": env!("CARGO_BIN_EXE_raul-desktop"), "args": []});
        let wanted =
            json!({"capabilities": {"alwaysMatch": {"webkitgtk:browserOptions": options}}});
        let session = window.send("POST", "/session", &wanted);
        session["sessionId"]
            .as_str()
            .unwrap()
            .clone_into(&mut window.session);
        wait("the page", || window.text().contains(says).then_some(()));
        window
    }

    /// Sends one request to the driver and gives its value.
    fn send(&self, method: &str, path: &str, body: &Value) -> Value {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let body = body.to_string();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.port,
            body.len()
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, text) = answer.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("HTTP/1.1 200"), "{answer}");
        let mut answer: Value = serde_json::from_str(text).unwrap();
        answer["value"].take()
    }

    /// Runs `script` in the page. It gives its result to `done`.
    fn script(&self, script: &str, args: &Value) -> Value {
        let script = format!("const done = arguments[arguments.length - 1]; {script}");
        let path = format!("/session/{}/execute/async", self.session);
        self.send("POST", &path, &json!({"script": script, "args": args}))
    }

    /// What a person reads in the window.
    fn text(&self) -> String {
        let text = self.script("done(document.body.innerText)", &json!([]));
        text.as_str().unwrap().to_owned()
    }

    /// Goes to a page and waits until it says something.
    fn page(&self, page: &str, says: &str) {
        self.press(&format!("nav [data-act=nav][data-arg={page}]"), "");
        self.sees("body", says);
    }

    /// Waits until something of the page, by its selector, says `text`.
    fn sees(&self, selector: &str, text: &str) {
        let script = "done([...document.querySelectorAll(arguments[0])].some((e) => e.innerText.includes(arguments[1])))";
        let start = Instant::now();
        while self.script(script, &json!([selector, text])) != true {
            assert!(
                start.elapsed() < SOON,
                "`{text}` is not in\n{}",
                self.text()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Clicks the first thing of the page, by its selector, that says `text` and is not switched off.
    fn press(&self, selector: &str, text: &str) {
        let script = "const it = [...document.querySelectorAll(arguments[0])]\
                      .find((e) => !e.disabled && e.innerText.includes(arguments[1])); it?.click(); done(!!it)";
        wait(&format!("{selector} {text}"), || {
            (self.script(script, &json!([selector, text])) == true).then_some(())
        });
    }

    /// Types into a field, by its selector, as a person does who goes on to the next one.
    fn type_into(&self, selector: &str, text: &str) {
        let script = "const it = document.querySelector(arguments[0]); it.focus(); it.value = arguments[1];\
                      it.dispatchEvent(new Event('input', { bubbles: true })); it.blur(); done()";
        self.script(script, &json!([selector, text]));
    }

    /// Waits until a field, by its selector, holds `text`.
    fn holds(&self, selector: &str, text: &str) {
        let script = "done(document.querySelector(arguments[0])?.value ?? null)";
        wait(&format!("{text} in {selector}"), || {
            (self.script(script, &json!([selector])) == text).then_some(())
        });
    }

    fn click(&self, name: &str) {
        let script = "document.querySelector(`[data-test=\"${arguments[0]}\"]`).click(); done()";
        self.script(script, &json!([name]));
    }

    /// Calls a command of the shell as a page can, and gives what came of it: `ok` or `refused`, and the answer.
    fn invoke(&self, command: &str, args: &Value) -> (bool, String) {
        let script = "window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(\
                      (v) => done([true, JSON.stringify(v ?? null)]), (e) => done([false, JSON.stringify(e)]))";
        let answer = self.script(script, &json!([command, args]));
        let text = answer[1].as_str().unwrap().to_owned();
        (answer[0] == true, text)
    }

    /// Starts a run as `src/service/desktop.ts` does, and gives its id, or why there is none. Its events go to a list in the
    /// page.
    fn start(&self, ask: &Value) -> String {
        let script = "window.seen = []; const events = new window.__TAURI__.core.Channel();\
                      events.onmessage = (event) => window.seen.push(event);\
                      window.__TAURI__.core.invoke('start', { ask: arguments[0], events })\
                      .then(done, (e) => done(e.message))";
        let answer = self.script(script, &json!([ask]));
        answer.as_str().unwrap().to_owned()
    }

    /// The result of the run that was started last, once it has one.
    fn end(&self) -> Value {
        wait("the end of the run", || {
            let mut last = self.script("done(window.seen.at(-1) ?? {})", &json!([]));
            (last["event"] == "finished").then(|| last["result"].take())
        })
    }

    fn file(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// The run log of the window.
    fn log(&self) -> String {
        let logs = std::fs::read_dir(self.file("state/logs")).unwrap();
        logs.map(|log| std::fs::read_to_string(log.unwrap().path()).unwrap())
            .collect()
    }

    /// The process of the window: the one that has its lock open.
    fn process(&self) -> Option<u32> {
        let lock = self.file("state/window/lock");
        std::fs::read_dir("/proc").unwrap().find_map(|entry| {
            let entry = entry.unwrap();
            let id: u32 = entry.file_name().to_str()?.parse().ok()?;
            let mut files = std::fs::read_dir(entry.path().join("fd")).ok()?;
            files
                .any(|file| std::fs::read_link(file.unwrap().path()).is_ok_and(|to| to == lock))
                .then_some(id)
        })
    }

    /// Asks the window to end, as a system that shuts down does.
    fn ask_to_end(&self) {
        let process = self.process().unwrap().to_string();
        run(&CommandLine::new("kill").arg(process));
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // However the test ended: the driver leaves a window that it opened.
        if let Some(window) = self.process() {
            let kill = CommandLine::new("kill")
                .arg("-KILL")
                .arg(window.to_string());
            let _ = kill.to_command().status();
        }
        let _ = self.driver.kill();
        let _ = self.driver.wait();
    }
}

fn run(line: &CommandLine) {
    let limits = Limits {
        time: SOON,
        output: 1 << 16,
    };
    let done = line.run(&limits).unwrap();
    assert_eq!(done.code, Some(0), "{done:?}");
}

fn is_there(file: &Path) -> Option<()> {
    file.is_file().then_some(())
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn the_doctor_page_shows_what_a_made_up_instance_has() {
    let window = Window::open();
    assert!(
        !window.text().contains("Demo"),
        "nothing in the window is made up"
    );
    window.page("doctor", "Run all checks");
    window.click("doctor-run");
    let text = wait("the findings", || {
        Some(window.text()).filter(|text| text.contains("Run again"))
    });
    // The same check without a window.
    let env = raul_jobs::Env {
        instances: vec![raul_jobs::KnownInstance {
            name: "one".to_owned(),
            folder: window.file("instance"),
        }],
        ..raul_desktop::machine::env()
    };
    let runner = raul_desktop::machine::runner_over(&env).unwrap();
    let events = runner.start("doctor", &json!({})).unwrap().finish();
    let Some(raul_jobs::RunEvent::Finished {
        result: raul_jobs::RunResult::Completed { value, .. },
    }) = events.last()
    else {
        panic!("{events:?}");
    };
    let findings = value["summary"]["findings"].as_array().unwrap();
    assert_ne!(findings.len(), 0);
    for finding in findings {
        let message = finding["message"].as_str().unwrap();
        assert!(text.contains(message), "{message}\nis not in\n{text}");
    }
    let log = window.log();
    assert!(
        log.contains("\"doctor\"") && log.contains("run ended"),
        "{log}"
    );
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn the_dialog_for_a_folder_opens_once_and_the_page_goes_on() {
    // It needs the settings of GTK: in a shell of Nix they are not in the usual places.
    let window = Window::open();
    // Nobody answers the dialog, so of two calls the one that is refused ends, whichever comes first.
    let twice = "const { invoke } = window.__TAURI__.core;\
                 Promise.race([invoke('choose_folder'), invoke('choose_folder')]).then(\
                 (folder) => done(`chose ${folder}`), (why) => done(why.message ?? String(why)))";
    let why = window.script(twice, &json!([]));
    assert_eq!(why, "a dialog to choose a folder is open already");
    window.page("mods", "Lantern");
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn without_the_settings_of_gtk_no_dialog_opens_and_a_folder_is_typed() {
    let root = tempfile::tempdir().unwrap();
    let nowhere = root.path().join("nowhere").to_str().unwrap().to_owned();
    let window = Window::open_under(
        root,
        "get New Vegas ready",
        &[
            ("XDG_DATA_DIRS", &nowhere),
            ("GSETTINGS_SCHEMA_DIR", &nowhere),
        ],
    );
    let (is_ok, why) = window.invoke("choose_folder", &json!({}));
    assert!(!is_ok && why.contains("not installed"), "{why}");
    assert!(
        window.text().contains("get New Vegas ready"),
        "the window is still there"
    );
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn a_page_has_the_commands_of_the_window_and_no_way_out() {
    let window = Window::open();
    assert!(window.invoke("describe", &json!({})).0);
    assert!(window.invoke("cancel", &json!({"run": "run-9"})).0);
    for command in [
        "plugin:app|version",
        "plugin:event|emit",
        "plugin:event|listen",
        "plugin:path|resolve_directory",
        "plugin:resources|close",
        "plugin:webview|create_webview_window",
        "plugin:window|close",
        "plugin:window|set_title",
        "run",
    ] {
        let (is_ok, why) = window.invoke(command, &json!({}));
        assert!(!is_ok && why.contains("not allowed"), "{command}: {why}");
    }
    let refused = |script: &str| {
        let blocked = format!(
            "document.addEventListener('securitypolicyviolation', (e) => done(e.violatedDirective), {{ once: true }}); {script}"
        );
        window
            .script(&blocked, &json!([]))
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(refused("fetch('https://example.org/').catch(() => {})").contains("connect-src"));
    assert!(refused("new Image().src = 'https://example.org/a.png'").contains("img-src"));
    assert!(
        refused("document.body.append(Object.assign(document.createElement('script'), { textContent: '1' }))")
            .contains("script-src")
    );
    for address in [
        "file:///etc/passwd",
        "steam://run/1",
        "https://example.org/a?b=c&d",
    ] {
        window.script("location.href = arguments[0]; done()", &json!([address]));
    }
    let opened = wait("the browser", || {
        std::fs::read_to_string(window.file("opened"))
            .ok()
            .filter(|text| text.ends_with('\n'))
    });
    assert_eq!(opened, "https://example.org/a?b=c&d\n");
    // The page is still there, and goes on reading what it shows.
    window.sees("body", "Engine: original");
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn a_program_goes_on_when_the_window_is_closed_once_and_is_stopped_when_it_is_closed_again() {
    let window = Window::open();
    // Another start finds the window that is open, and ends.
    let mut second = CommandLine::new(env!("CARGO_BIN_EXE_raul-desktop")).to_command();
    second.env("NVMOD_STATE_DIR", window.file("state"));
    assert!(second.status().unwrap().success());

    let script = format!(
        "cd '{}'; trap 'echo > ended; exit' TERM; echo > begun; while :; do sleep 0.1; done",
        window.root.path().display()
    );
    let request = json!({"program": "/bin/sh", "args": ["-c", script]});
    let id = window.start(&json!({"phase": "plan", "job": "run", "request": request}));
    assert!(id.starts_with("run-"), "{id}");
    let planned = window.end();
    assert_eq!(planned["status"], "planned", "{planned}");
    let id = window.start(&json!({"phase": "apply", "plan": planned["plan"]}));
    assert!(id.starts_with("run-"), "{id}");
    wait("the program", || is_there(&window.file("begun")));

    window.ask_to_end();
    std::thread::sleep(Duration::from_secs(2));
    assert!(
        !window.file("ended").exists(),
        "the player still works with it"
    );
    let late = window.start(&json!({"phase": "run", "job": "doctor", "request": {}}));
    assert_eq!(late, "Raul is closing");
    window.ask_to_end();
    wait("the end of the program", || is_there(&window.file("ended")));
    wait("the end of the window", || {
        window.process().is_none().then_some(())
    });
    let log = window.log();
    assert!(log.contains("\"stopped\":true"), "{log}");
    let ended = |line: &&str| line.contains("run ended") && line.contains("\"job\":\"run\"");
    assert_eq!(log.lines().filter(ended).count(), 2, "{log}");
    assert!(log.contains("command finished"), "{log}");
    assert!(
        !window.file("instance/.nvmod/lock").exists(),
        "the Instance is free"
    );
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn every_page_shows_the_instance_of_the_settings_file() {
    let window = Window::open();
    window.script(
        "window.wrong = []; addEventListener('error', (e) => wrong.push(e.message));\
         addEventListener('unhandledrejection', (e) => wrong.push(String(e.reason))); done()",
        &json!([]),
    );
    for (page, says) in [
        ("home", "Engine: original"),
        ("mods", "1 of 2 enabled"),
        ("load", "FalloutNV.esm"),
        ("game", "Field of view"),
        ("far", "Something else comes first"),
        ("vers", "No saved version yet"),
        ("backups", "Backups of the lists"),
        ("tools", "Tools and data"),
        ("colls", "Collections"),
        ("system", "Engine of"),
        ("doctor", "Run all checks"),
        ("commands", "raul account nexus-key status"),
        ("settings", "Files of one"),
    ] {
        window.page(page, says);
        assert!(window.text().contains("Default"), "the Profile on {page}");
    }
    window.press("button", "Play");
    window.sees("[role=dialog]", "Start the game?");
    window.press("[role=dialog] button", "Cancel");
    assert_eq!(window.script("done(wrong)", &json!([])), json!([]));
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn a_page_asks_for_a_choice_of_several_instances_and_the_settings_file_keeps_what_is_chosen() {
    let window = Window::open_with(&["one", "two"]);
    for page in ["home", "mods", "load"] {
        window.page(page, "No Instance is chosen");
        window.sees("body", "There are several: one, two.");
        assert!(!window.text().contains("Lantern"), "{page}");
    }
    let settings = || std::fs::read_to_string(window.file("config/config.toml")).unwrap();
    let before = settings();
    window.press("[data-test=profile-menu]", "");
    window.press("[role=menu] button", "two");
    window.sees("[role=dialog]", "Open the instance two?");
    window.press("[role=dialog] button", "Open");
    window.page("mods", "Lantern");
    assert!(settings().contains("current = \"two\""), "{}", settings());

    window.page("settings", "Files of two");
    window.press("[role=tab]", "More");
    let backups = "[role=switch][aria-label^='Back up the lists']";
    window.press(&format!("{backups}[aria-checked=true]"), "");
    window.sees("[role=dialog]", "backup.automatic: on -> off");
    window.press("[role=dialog] button", "Turn off");
    window.sees(&format!("{backups}[aria-checked=false]"), "");
    assert!(settings().contains("automatic = false"), "{}", settings());
    assert!(settings().starts_with(&before), "{}", settings());
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn a_mod_is_switched_on_in_the_files_of_the_player_and_undo_takes_it_back() {
    let window = Window::open();
    let list = window.file("instance/profiles/Default/modlist.txt");
    let before = std::fs::read_to_string(&list).unwrap();
    assert!(before.contains("-Lantern"), "{before}");
    window.page("mods", "Lantern");
    window.press("[role=switch][aria-label^=Lantern]", "");
    window.sees("[role=dialog]", "enable Lantern in the Profile Default");
    assert_eq!(std::fs::read_to_string(&list).unwrap(), before, "a plan");
    window.press("[role=dialog] button", "Enable");
    window.sees(".ui-toast", "Done: enable Lantern");
    assert!(std::fs::read_to_string(&list).unwrap().contains("+Lantern"));
    window.press(".ui-toast button", "Undo");
    window.sees("[role=dialog]", "Undo the last change?");
    window.press("[role=dialog] button", "Undo");
    wait("the list as it was", || {
        (std::fs::read_to_string(&list).unwrap() == before).then_some(())
    });
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn the_first_setup_goes_from_no_settings_to_an_instance_that_plays() {
    let window = Window::open_first();
    let settings = window.file("config").join("config.toml");
    assert!(!settings.exists());
    let folder = window.file("Games").join("raul-main");
    let next = "[data-test=setup-next]";
    window.press(next, "Start");
    window.sees("[role=radio][aria-checked=true]", "Fallout New Vegas");
    window.press(next, "Next");
    window.holds("#setupName", "main");
    window.holds("#setupFolder", folder.to_str().unwrap());
    window.sees("body", "Next to the game");
    window.press(next, "Next");
    window.press("[role=radio]", "No mods");
    window.press(next, "Next");
    window.press("[role=radio]", "own engine");
    window.press(next, "Next");
    window.press("button", "Skip");
    let set_it_up = || {
        window.press(next, "Set it up");
        window.sees("[role=dialog]", "add the Instance main in");
        window.sees("[role=dialog]", folder.to_str().unwrap());
        assert!(!settings.exists(), "a plan changes nothing");
        window.press("[role=dialog] button", "Set it up");
    };
    // The rules to sort by come from the net, and there is none: nothing is left of the setup.
    set_it_up();
    window.sees("body", "Back to the questions");
    assert!(!settings.exists() && !folder.exists(), "{}", window.text());
    window.press(next, "Back to the questions");

    // The test gives rules of its own. All else is what the page asks for.
    let rules = window.file("rules.yaml");
    std::fs::write(&rules, "plugins: []\n").unwrap();
    let script = "const [rules, send] = [arguments[0], window.fetch];\
                  window.fetch = (to, how) => {\
                    const sent = String(to).endsWith('/start') ? JSON.parse(how.body) : null;\
                    if (!sent?.ask.request?.folder) return send(to, how);\
                    sent.ask.request.masterlist = rules;\
                    return send(to, { ...how, body: JSON.stringify(sent) }) }; done()";
    window.script(script, &json!([rules]));
    set_it_up();
    window.sees("body", "main is ready to play");
    let text = std::fs::read_to_string(&settings).unwrap();
    assert!(text.contains("current = \"main\""), "{text}");
    assert!(folder.join("nvmod-instance.json").is_file());
    window.press(next, "Done");
    window.page("home", "Engine: original");
    // What `raul play --dry-run` shows.
    window.start(&json!({"phase": "plan", "job": "play", "request": {}}));
    let planned = window.end();
    let lines = planned["plan"]["changes"].to_string();
    assert!(
        lines.contains("start the game with `original`"),
        "{planned}"
    );
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn a_key_that_is_typed_is_where_keys_are_kept_and_nowhere_else() {
    const KEY: &str = "made-up-key-0123456789";
    const WRONG: &str = "made-up key";
    let window = Window::open();
    window.page("settings", "Files of one");
    let in_the_page = |text: &str| {
        let script = "const all = [document.documentElement.outerHTML, JSON.stringify(localStorage),\
                      JSON.stringify(sessionStorage), ...[...document.querySelectorAll('input')].map((e) => e.value)];\
                      done(all.some((one) => one.includes(arguments[0])))";
        window.script(script, &json!([text])) == true
    };
    window.type_into("#nexusKey", WRONG);
    assert!(in_the_page(WRONG), "it is found where it is");
    window.press("button", "Save");
    window.sees("[role=alert]", "nothing was saved");
    window.holds("#nexusKey", "");
    assert!(!in_the_page(WRONG), "{}", window.text());

    window.type_into("#nexusKey", KEY);
    window.press("button", "Save");
    window.sees("body", "The key is saved in a file");
    window.holds("#nexusKey", "");
    assert!(!in_the_page(KEY));
    let log = window.log();
    assert!(log.contains("account_nexus_key_set"), "{log}");
    let kept = window.file("config").join("nexus-api-key");
    for (text, files) in [(KEY, vec![kept]), (WRONG, vec![])] {
        let mut found = Vec::new();
        files_with(window.root.path(), text, &mut found);
        assert_eq!(found, files, "{text}");
    }
    let ask = json!({"phase": "run", "job": "account_nexus_key_set", "request": {}});
    let refused = window.start(&ask);
    assert!(
        refused.contains("no job"),
        "a request cannot save one: {refused}"
    );
}

/// One record of a made-up plugin, with its fields.
fn record(signature: [u8; 4], id: u32, fields: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut data = Vec::new();
    for (name, bytes) in fields {
        data.extend(name);
        data.extend(u16::try_from(bytes.len()).unwrap().to_le_bytes());
        data.extend(bytes);
    }
    let mut record = signature.to_vec();
    record.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
    record.extend(u32::from(signature == *b"TES4").to_le_bytes());
    record.extend(id.to_le_bytes());
    record.extend([0; 8]);
    record.extend(data);
    record
}

/// One group of a made-up plugin, with what is in it.
fn group(kind: u32, label: [u8; 4], inside: &[Vec<u8>]) -> Vec<u8> {
    let inside = inside.concat();
    let mut group = b"GRUP".to_vec();
    group.extend(u32::try_from(inside.len() + 24).unwrap().to_le_bytes());
    group.extend(label);
    group.extend(kind.to_le_bytes());
    group.extend([0; 8]);
    group.extend(inside);
    group
}

/// A made-up plugin with nothing in it but its header.
fn empty_plugin() -> Vec<u8> {
    let head = [1.34_f32.to_le_bytes(), [0; 4], 0x800_u32.to_le_bytes()].concat();
    record(*b"TES4", 0, &[(*b"HEDR", head)])
}

/// A made-up world of one cell: a flat land at the height 128.
fn small_world() -> Vec<u8> {
    let (world, cell) = (0x800_u32, 0x801_u32);
    let heights = [16_f32.to_le_bytes().to_vec(), vec![0; 33 * 33 + 3]].concat();
    let land = [(*b"DATA", vec![1, 0, 0, 0]), (*b"VHGT", heights)];
    let land = group(9, cell.to_le_bytes(), &[record(*b"LAND", 0x802, &land)]);
    let place = [(*b"DATA", vec![0]), (*b"XCLC", vec![0; 12])];
    let cells = [
        record(*b"CELL", cell, &place),
        group(6, cell.to_le_bytes(), &[land]),
    ];
    let block = group(4, [0; 4], &[group(5, [0; 4], &cells)]);
    let name = [(*b"EDID", b"SmallWorld\0".to_vec())];
    let worlds = [
        record(*b"WRLD", world, &name),
        group(1, world.to_le_bytes(), &[block]),
    ];
    [empty_plugin(), group(0, *b"WRLD", &worlds)].concat()
}

#[test]
#[ignore = "needs a screen and the web view: docs/features/desktop-window.md has the command"]
fn a_profile_that_was_never_put_together_is_sorted_and_gets_lod_by_clicks_alone() {
    let window = Window::open();
    // What curl says without a connection, so that nothing here reaches the net.
    let curl = window.file("bin/curl");
    std::fs::write(&curl, "#!/bin/sh\nexit 6\n").unwrap();
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&curl, mode).unwrap();
    let profile = window.file("instance/profiles/Default");
    let hills = window.file("instance/mods/Hills");
    std::fs::create_dir(&hills).unwrap();
    std::fs::write(window.file("game/Data/FalloutNV.esm"), empty_plugin()).unwrap();
    std::fs::write(hills.join("Hills.esm"), small_world()).unwrap();
    std::fs::write(profile.join("modlist.txt"), "+Hills\n-Lantern\n+Rain\n").unwrap();
    for name in ["Patch.esm", "Base.esm"] {
        std::fs::write(hills.join(name), empty_plugin()).unwrap();
    }
    let order = profile.join("loadorder.txt");
    for list in ["plugins.txt", "loadorder.txt"] {
        let names = "FalloutNV.esm\nHills.esm\nPatch.esm\nBase.esm\n";
        std::fs::write(profile.join(list), names).unwrap();
    }
    // The test gives rules of its own, which are not the ones that Raul fetches. All else is what the page asks for.
    let rules = window.file("rules.yaml");
    std::fs::write(
        &rules,
        "plugins:\n  - {name: Patch.esm, after: [Base.esm]}\n",
    )
    .unwrap();
    let script = "const [rules, send] = [arguments[0], window.fetch];\
                  window.fetch = (to, how) => {\
                    const sent = String(to).endsWith('/start') ? JSON.parse(how.body) : null;\
                    if (!['sort', 'sort_check'].includes(sent?.ask.job) || !sent.ask.request) return send(to, how);\
                    sent.ask.request.masterlist = rules;\
                    return send(to, { ...how, body: JSON.stringify(sent) }) }; done()";
    window.script(script, &json!([rules]));

    window.page("far", "Something else comes first");
    window.page("load", "Load order");
    window.press("button", "Sort…");
    window.sees("[role=dialog]", "has no Staging tree");
    let tree = window.file("instance/staging/Default/data");
    window.press(
        "[role=dialog] button",
        "Build the Staging tree of a Profile",
    );
    window.sees("[role=dialog]", "After it you are asked: Sort");
    assert!(!tree.exists(), "nothing is done without a yes");
    window.press("[role=dialog] button", "Go on");
    window.sees("[role=dialog]", "Patch.esm");
    assert!(tree.is_dir());
    let sorted = || {
        let order = std::fs::read_to_string(&order).unwrap();
        order.find("Base.esm").unwrap() < order.find("Patch.esm").unwrap()
    };
    assert!(!sorted(), "a plan changes nothing");
    window.press("[role=dialog] button", "Sort");
    wait("the sorted Load order", || sorted().then_some(()));

    window.page("far", "Not built");
    window.press("[data-test=lod-build]", "Build LOD");
    window.sees("[role=dialog]", "Build the LOD?");
    window.press("[role=dialog] button", "Build");
    window.sees("[data-test=lod-build]", "Rebuild");
    window.press("button", "Check now");
    window.sees(".ui-row", "Terrain");
}
