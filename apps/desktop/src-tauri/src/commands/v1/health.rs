#[tauri::command]
pub async fn health_v1() -> Result<String, String> {
    Ok("ok".to_string())
}
