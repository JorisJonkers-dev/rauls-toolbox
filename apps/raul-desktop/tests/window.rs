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
        // In the place of the browser of the player: it keeps the addresses that it is given.
        let browser = at.join("bin/xdg-open");
        std::fs::create_dir(at.join("bin")).unwrap();
        let script = format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\n",
            at.join("opened").display()
        );
        std::fs::write(&browser, script).unwrap();
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&browser, mode).unwrap();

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
            .env_remove("NVMOD_RUN_ID")
            // What the driver of Tauri sets, so that the web view can be driven.
            .env("TAURI_AUTOMATION", "true")
            .env("TAURI_WEBVIEW_AUTOMATION", "true")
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
        wait("the page", || {
            window.text().contains("Installed").then_some(())
        });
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

    fn click(&self, name: &str) {
        let script = "document.querySelector(`[data-tour=\"${arguments[0]}\"]`).click(); done()";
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
fn a_page_has_three_commands_and_no_way_out() {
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
    assert!(
        window.text().contains("Engine: original"),
        "the page is still there"
    );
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
        ("far", "No LOD yet"),
        ("vers", "No saved version yet"),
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
fn a_page_asks_for_a_choice_when_there_are_several_instances() {
    let window = Window::open_with(&["one", "two"]);
    for page in ["home", "mods", "load"] {
        window.page(page, "No Instance is chosen");
        window.sees("body", "There are several: one, two.");
        assert!(!window.text().contains("Lantern"), "{page}");
    }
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
