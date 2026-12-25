// SPDX-License-Identifier: GPL-3.0-only

//! The window of Raul: the front end in the web view of the system. What it does is in the library; this connects it to
//! Tauri. The page may call the three commands below and nothing else (`capabilities/page.json`).

#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;
use std::sync::Arc;

use raul_desktop::calls::{Ask, Calls, Refused};
use raul_desktop::link::{self, Lead};
use raul_desktop::machine;
use raul_jobs::RunEvent;
use serde_json::Value;
use tauri::ipc::Channel;
use tauri::webview::NewWindowResponse;
use tauri::{State, WebviewUrl, WebviewWindowBuilder};

/// The only window, and the name that its rights are given to.
const MAIN: &str = "main";
const TITLE: &str = "Raul's Toolbox";
/// The exit code of a command that did not do its work.
const FAILED: u8 = 4;

/// All that the page may call.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands the arguments over by value"
)]
mod page {
    use super::{Arc, Ask, Calls, Channel, Refused, RunEvent, State, Value};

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

    /// Asks a run to stop.
    #[tauri::command(async)]
    pub fn cancel(calls: State<'_, Arc<Calls>>, run: &str) {
        calls.cancel(run);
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

fn open_window(app: &tauri::App) -> tauri::Result<()> {
    // How Tauri is told that a test drives the page (tests/window.rs). A web view that keeps nothing cannot be driven.
    let is_driven = std::env::var_os("TAURI_WEBVIEW_AUTOMATION").is_some();
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .title(TITLE)
        .inner_size(1280.0, 800.0)
        .min_inner_size(800.0, 560.0)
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
        .build()?;
    Ok(())
}

/// Opens the window and gives the exit code of the program once it is gone.
fn run() -> i32 {
    let built = tauri::Builder::default()
        .manage(Calls::new(machine::runner))
        .invoke_handler(tauri::generate_handler![
            page::describe,
            page::start,
            page::cancel
        ])
        .setup(|app| Ok(open_window(app)?))
        .build(tauri::generate_context!());
    match built {
        Ok(app) => app.run_return(|_, _| {}),
        Err(error) => {
            eprintln!("raul-desktop: the window does not open: {error}");
            FAILED.into()
        }
    }
}

/// Whether there is a screen to open a window on. Only Linux has sessions without one; the web view would end the program.
fn has_screen() -> bool {
    let is_set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    !cfg!(target_os = "linux") || is_set("WAYLAND_DISPLAY") || is_set("DISPLAY")
}

fn main() -> ExitCode {
    if !has_screen() {
        eprintln!("raul-desktop: there is no screen here. In a terminal, `raul` does the same");
        return ExitCode::from(FAILED);
    }
    ExitCode::from(u8::try_from(run()).unwrap_or(1))
}
