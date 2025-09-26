use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Turso;
#[cfg(mobile)]
use mobile::Turso;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the turso APIs.
pub trait TursoExt<R: Runtime> {
    fn turso(&self) -> &Turso<R>;
}

impl<R: Runtime, T: Manager<R>> crate::TursoExt<R> for T {
    fn turso(&self) -> &Turso<R> {
        self.state::<Turso<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("turso")
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::connect,
            commands::execute,
            commands::query,
            commands::sync,
            commands::close
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let turso = mobile::init(app, api)?;
            #[cfg(desktop)]
            let turso = desktop::init(app, api)?;
            app.manage(turso);
            Ok(())
        })
        .build()
}
