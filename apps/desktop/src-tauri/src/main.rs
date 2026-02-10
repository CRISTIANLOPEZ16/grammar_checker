mod commands;
mod di;
mod state;

use di::container::build_app_state;

fn main() {
    let app_state = build_app_state();

    let app = tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::v1::check::check_text_v1,
            commands::v1::health::health_v1,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = app {
        eprintln!("failed to run tauri app: {error}");
    }
}
