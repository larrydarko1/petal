//! The desktop's own colours, for what CSS can't see: the GTK theme on Linux, the accent on macOS.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::{Error, Result};

/// The event that hands the window the desktop's colours after they changed.
pub const THEME_CHANGED: &str = "theme:changed";

/// The colours the desktop names, each `#rrggbb`.
///
/// What is `None`, the webview's CSS system colours already know.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemTheme {
    pub accent: Option<String>,
    pub surfaces: Option<Surfaces>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Surfaces {
    pub is_dark: bool,
    pub background: String,
    pub text: String,
    pub toolbar: String,
    pub toolbar_text: String,
}

/// The last theme read, or `None` when the desktop has none Petal can use.
#[derive(Default)]
pub struct CurrentTheme(pub Mutex<Option<SystemTheme>>);

#[tauri::command]
pub fn read_system_theme(current: State<'_, CurrentTheme>) -> Result<Option<SystemTheme>> {
    let theme = current
        .0
        .lock()
        .map_err(|_| Error::StatePoisoned)
        .inspect_err(|err| {
            log::error!(command = "read_system_theme", err:? = err; "Command failed");
        })?;
    Ok(theme.clone())
}

/// Keeps `theme` for the window to ask for, and announces it if it differs from the last one.
pub fn update_theme(app: &AppHandle, theme: Option<SystemTheme>) {
    match app.state::<CurrentTheme>().0.lock() {
        Ok(current) if *current == theme => return,
        Ok(mut current) => current.clone_from(&theme),
        Err(_) => {
            log::error!("Theme lock poisoned; a theme change was dropped");
            return;
        }
    }
    if let Err(err) = app.emit(THEME_CHANGED, &theme) {
        log::warn!(err:? = err; "Could not announce a theme change; the window keeps its colours");
    }
}
