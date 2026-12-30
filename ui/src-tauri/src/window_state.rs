use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{App, LogicalSize, Manager, Window, WindowEvent};

#[derive(Deserialize, Serialize)]
struct Geometry {
    size: Option<[f64; 2]>,
    maximized: bool,
}

struct WindowState {
    path: Option<PathBuf>,
    normal_size: Mutex<Option<[f64; 2]>>,
}

pub fn restore(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| std::io::Error::other("Main window was not created"))?;
    let path = app
        .path()
        .app_config_dir()
        .inspect_err(|error| eprintln!("Couldn't locate the window settings: {error}"))
        .ok()
        .map(|dir| dir.join("window-state.json"));
    let saved: Option<Geometry> = path
        .as_ref()
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let size = saved
        .as_ref()
        .and_then(|geometry| geometry.size)
        .filter(|size| size.iter().all(|value| value.is_finite() && *value > 0.0));
    app.manage(WindowState {
        path,
        normal_size: Mutex::new(size),
    });

    if let Some([width, height]) = size
        && let Err(error) = window.set_size(LogicalSize::new(width, height))
    {
        eprintln!("Couldn't restore the window size: {error}");
    }
    if saved.is_none_or(|geometry| geometry.maximized)
        && let Err(error) = window.maximize()
    {
        eprintln!("Couldn't maximize the window: {error}");
    }
    window.show()?;
    Ok(())
}

pub fn record(window: &Window, event: &WindowEvent) {
    if window.label() != "main"
        || !matches!(
            event,
            WindowEvent::Resized(_) | WindowEvent::CloseRequested { .. }
        )
    {
        return;
    }
    let Some(state) = window.try_state::<WindowState>() else {
        return;
    };
    if let Err(error) = record_geometry(
        window,
        &state,
        matches!(event, WindowEvent::CloseRequested { .. }),
    ) {
        eprintln!("Couldn't record the window size: {error}");
    }
}

fn record_geometry(
    window: &Window,
    state: &WindowState,
    closing: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let maximized = window.is_maximized()?;
    let mut normal_size = state.normal_size.lock().unwrap();
    if !maximized && !window.is_minimized()? && !window.is_fullscreen()? {
        let size = window
            .inner_size()?
            .to_logical::<f64>(window.scale_factor()?);
        if size.width > 0.0 && size.height > 0.0 {
            *normal_size = Some([size.width, size.height]);
        }
    }
    if closing && let Some(path) = &state.path {
        save(
            path,
            &Geometry {
                size: *normal_size,
                maximized,
            },
        )?;
    }
    Ok(())
}

fn save(path: &Path, geometry: &Geometry) -> Result<(), Box<dyn std::error::Error>> {
    let directory = path.parent().unwrap();
    fs::create_dir_all(directory)?;
    let mut temp = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer(temp.as_file_mut(), geometry)?;
    temp.persist(path)?;
    Ok(())
}
