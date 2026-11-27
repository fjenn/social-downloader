use crate::binaries::binaries_manager::BinariesManager;
use tauri::State;

/// Installs/updates the given tools. If the startup sync is already running,
/// this waits for it and then only installs what is still missing.
#[tauri::command]
pub async fn binaries_ensure(
  binaries_manager: State<'_, BinariesManager>,
  tools: Option<Vec<String>>,
) -> Result<(), String> {
  binaries_manager
    .ensure(tools.as_deref())
    .await
    .map_err(|e| e.to_string())
}
