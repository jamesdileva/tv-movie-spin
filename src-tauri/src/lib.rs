pub mod commands;
pub mod config;
pub mod draw;
pub mod reveal;
pub mod store;
pub mod tmdb;

use commands::AppState;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Documented local-data home: %LocalAppData%\tv-movie-spin\
            // (docs 03/06), rather than Tauri's identifier-named folder.
            let data_dir = match std::env::var_os("LOCALAPPDATA") {
                Some(base) if !base.is_empty() => {
                    std::path::PathBuf::from(base).join("tv-movie-spin")
                }
                _ => app.path().app_data_dir()?,
            };
            let db = Arc::new(store::Db::open(&data_dir.join(store::DB_FILENAME))?);
            let tmdb: Arc<dyn tmdb::TmdbClient> = Arc::new(tmdb::TmdbHttpClient::new()?);
            app.manage(AppState { db, data_dir, tmdb });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_token_status,
            commands::set_tmdb_token,
            commands::draw_mystery,
            commands::reveal_title,
            commands::record_history,
            commands::open_external,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
