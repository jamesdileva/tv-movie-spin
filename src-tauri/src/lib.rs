use serde::Serialize;

#[derive(Serialize)]
struct AppInfo {
    name: &'static str,
    version: &'static str,
}

/// Returns static app metadata so the frontend can prove the Tauri bridge
/// works (and display the version) before any feature commands land (Sprint 2+).
#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "TV Movie Spin",
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::app_info;

    #[test]
    fn app_info_returns_product_name_and_version() {
        let info = app_info();
        assert_eq!(info.name, "TV Movie Spin");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }
}
