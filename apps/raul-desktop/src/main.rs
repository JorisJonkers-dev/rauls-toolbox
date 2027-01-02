// SPDX-License-Identifier: GPL-3.0-only

//! The window of Raul: the front end in the web view of the system. What it does is in the library; this connects it to
//! Tauri. The page may call the seven commands below and nothing else (`capabilities/page.json`).

#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use raul_desktop::calls::{Ask, Calls, Close, Refused};
use raul_desktop::folder::Dialog;
use raul_desktop::link::{self, Lead};
use raul_desktop::only::OnlyWindow;
use raul_desktop::size::{LEAST, Size};
use raul_desktop::{log, machine};
use raul_jobs::{RunEvent, TypedKey};
use raul_runner::STOP_GRACE;
use serde_json::Value;
use tauri::ipc::Channel;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{
    AppHandle, Manager, RunEvent as AppEvent, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

/// The only window, and the name that its rights are given to.
const MAIN: &str = "main";
const TITLE: &str = "Raul's Toolbox";
/// How often the window looks whether another start asked for it.
const LOOK: Duration = Duration::from_millis(500);
/// The exit code of a command that did not do its work.
const FAILED: u8 = 4;

/// All that the page may call.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands the arguments over by value"
)]
mod page {
    use raul_desktop::folder;
    use rfd::AsyncFileDialog;

    use super::{
        Arc, Ask, Calls, Channel, Dialog, Refused, RunEvent, State, TypedKey, Value, WebviewWindow,
    };

    /// The jobs, as `raul schema` prints them.
    #[tauri::command(async)]
    pub fn describe(calls: State<'_, Arc<Calls>>) -> Result<Value, Refused> {
        calls.describe()
    }

    /// Starts a run and gives its id. Its events go to the channel.
    #[tauri::command(async)]
    pub fn start(
        calls: State<'_, Arc<Calls>>,
        ask: Ask,
        events: Channel<RunEvent>,
    ) -> Result<String, Refused> {
        calls.start(ask, move |event| {
            // The page may be gone, and nobody else wants to hear of it.
            let _ = events.send(event);
        })
    }

    /// Saves the key of Nexus Mods that the player typed, and gives the id of the run. No request has the key, so it is an
    /// argument of its own.
    #[tauri::command(async)]
    pub fn save_nexus_key(
        calls: State<'_, Arc<Calls>>,
        key: TypedKey,
        events: Channel<RunEvent>,
    ) -> Result<String, Refused> {
        calls.save_nexus_key(key, move |event| {
            let _ = events.send(event);
        })
    }

    /// Starts to sign in to a store and gives the id of the run. What the store asks comes through the channel.
    #[tauri::command(async)]
    pub fn sign_in(
        calls: State<'_, Arc<Calls>>,
        request: Value,
        events: Channel<RunEvent>,
    ) -> Result<String, Refused> {
        calls.sign_in(&request, move |event| {
            let _ = events.send(event);
        })
    }

    /// Hands what the player typed to the sign-in that asked for it. It is in no request and in no event.
    #[tauri::command(async)]
    pub fn answer(calls: State<'_, Arc<Calls>>, run: &str, text: String) {
        calls.answer(run, text);
    }

    /// Asks a run to stop.
    #[tauri::command(async)]
    pub fn cancel(calls: State<'_, Arc<Calls>>, run: &str) {
        calls.cancel(run);
    }

    /// Whether the settings of GTK's dialog are installed. GTK ends the whole program when it opens the dialog without them.
    #[cfg(target_os = "linux")]
    fn has_dialog() -> bool {
        gio::SettingsSchemaSource::default()
            .is_some_and(|all| all.lookup("org.gtk.Settings.FileChooser", true).is_some())
    }

    #[cfg(not(target_os = "linux"))]
    fn has_dialog() -> bool {
        true
    }

    /// Asks the player for a folder in the dialog of the system, and gives its path, or nothing when they chose none.
    #[tauri::command]
    pub async fn choose_folder(
        window: WebviewWindow,
        dialog: State<'_, Dialog>,
    ) -> Result<Option<String>, Refused> {
        let _open = dialog.open(has_dialog())?;
        let asked = AsyncFileDialog::new()
            .set_title("Choose a folder")
            .set_parent(&window)
            .pick_folder();
        folder::chosen(asked.await.map(|folder| folder.path().to_owned()))
    }
}

/// Shows an address in the browser of the player, when it is one of the web.
fn lead_out(address: &str) {
    if let Lead::Browser(browser) = link::lead(address)
        && let Err(error) = link::open(&browser)
    {
        tracing::warn!("the browser did not open: {error}");
    }
}

fn open_window(app: &tauri::App, size: Size) -> tauri::Result<WebviewWindow> {
    let calls = Arc::clone(&app.state::<Arc<Calls>>());
    // How Tauri is told that a test drives the page (tests/window.rs). A web view that keeps nothing cannot be driven.
    let is_driven = std::env::var_os("TAURI_WEBVIEW_AUTOMATION").is_some();
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .title(TITLE)
        .inner_size(size.width.into(), size.height.into())
        .min_inner_size(LEAST.0.into(), LEAST.1.into())
        .maximized(size.maximized)
        // The web view keeps nothing between two starts.
        .incognito(!is_driven)
        // In no build: the same page opens in a browser as the demo, which has better ones.
        .devtools(false)
        .on_navigation(|address| {
            let own = link::lead(address.as_str()) == Lead::Own;
            if !own {
                lead_out(address.as_str());
            }
            own
        })
        .on_new_window(|address, _| {
            lead_out(address.as_str());
            NewWindowResponse::Deny
        })
        .on_download(|_, _| false)
        .on_page_load(move |_, page| {
            if page.event() == PageLoadEvent::Started {
                calls.page_left();
            }
        })
        .build()
}

/// Keeps the size of the window. One that is maximised keeps the size that it has without that.
fn keep_size(window: &WebviewWindow, file: &Path) {
    let before = Size::read(file);
    let size = match (
        window.is_maximized(),
        window.inner_size(),
        window.scale_factor(),
    ) {
        (Ok(true), ..) => Size {
            maximized: true,
            ..before
        },
        (Ok(false), Ok(size), Ok(scale)) => {
            let size = size.to_logical::<u32>(scale);
            Size {
                width: size.width,
                height: size.height,
                maximized: false,
            }
        }
        _ => return,
    };
    if let Err(error) = size.write(file) {
        tracing::warn!("the size of the window is not kept: {error}");
    }
}

/// The window, the system or a signal asks the program to end.
fn close(app: &AppHandle) {
    let calls = Arc::clone(&app.state::<Arc<Calls>>());
    match calls.close(Instant::now()) {
        Close::Now => app.exit(0),
        Close::Patience => {}
        Close::Wait => {
            let app = app.clone();
            std::thread::spawn(move || {
                calls.until_it_may_go(|text| {
                    if let Some(window) = app.get_webview_window(MAIN) {
                        let _ = window.set_title(&format!("{TITLE}: {text}"));
                    }
                });
                app.exit(0);
            });
        }
        Close::End => {
            tracing::error!("ended before a safe point; work may be left half done");
            app.exit(FAILED.into());
        }
    }
}

/// Shows the window when another start asked for it.
fn come_to_front_when_asked(app: AppHandle, only: OnlyWindow) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(LOOK);
            if only.was_asked_for()
                && let Some(window) = app.get_webview_window(MAIN)
            {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }
    });
}

/// Opens the window and gives the exit code of the program once it is gone.
fn run(only: Option<OnlyWindow>, size_file: PathBuf) -> i32 {
    let size = Size::read(&size_file);
    let built = tauri::Builder::default()
        .manage(Calls::new(machine::runner))
        .manage(Dialog::default())
        .invoke_handler(tauri::generate_handler![
            page::describe,
            page::start,
            page::save_nexus_key,
            page::sign_in,
            page::answer,
            page::cancel,
            page::choose_folder
        ])
        .setup(move |app| {
            open_window(app, size)?;
            if let Some(only) = only {
                come_to_front_when_asked(app.handle().clone(), only);
            }
            let handle = app.handle().clone();
            if let Err(error) = ctrlc::set_handler(move || close(&handle)) {
                tracing::warn!("a signal ends the window without a safe point: {error}");
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    let app = match built {
        Ok(app) => app,
        Err(error) => {
            tracing::error!("the window does not open: {error}");
            return FAILED.into();
        }
    };
    app.run_return(move |app, event| match event {
        AppEvent::WindowEvent {
            event: WindowEvent::CloseRequested { api, .. },
            ..
        } => {
            api.prevent_close();
            if let Some(window) = app.get_webview_window(MAIN) {
                keep_size(&window, &size_file);
            }
            close(app);
        }
        // The system asks, such as with Cmd-Q. An exit with a code is our own.
        AppEvent::ExitRequested {
            code: None, api, ..
        } => {
            api.prevent_exit();
            close(app);
        }
        _ => {}
    })
}

/// Whether there is a screen to open a window on. Only Linux has sessions without one; the web view would end the program.
fn has_screen() -> bool {
    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    !cfg!(target_os = "linux") || is_set("WAYLAND_DISPLAY") || is_set("DISPLAY")
}

fn main() -> ExitCode {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if let Some(code) = raul_desktop::args::early_exit(&args) {
        return code;
    }
    if !has_screen() {
        eprintln!("raul-desktop: there is no screen here. In a terminal, `raul` does the same");
        return ExitCode::from(FAILED);
    }
    let folder = nvdiag_log::state_dir().join("window");
    let only = match OnlyWindow::take(&folder) {
        Ok(Some(only)) => Some(only),
        Ok(None) => {
            eprintln!(
                "raul-desktop: the window is open already, and was asked to come to the front"
            );
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("raul-desktop: cannot tell whether a window is open already: {error}");
            None
        }
    };
    let session = log::start(&machine::env());
    machine::settle_update();
    let code = run(only, folder.join("size.json"));
    // A program that a run had started was asked to end, and must not go on writing into an Instance that nobody holds.
    machine::programs_ended(STOP_GRACE + Duration::from_secs(1));
    let code = u8::try_from(code).unwrap_or(1);
    session.finish(code);
    ExitCode::from(code)
}
