//! Harmless stand-ins for commands whose backends were removed.
//!
//! Social Downloader ships without login/cookie storage (Stronghold) and without the
//! upstream self-updater. The commands stay registered so an older frontend
//! that still invokes them keeps working; they never store or fetch anything.
//! Remove them once the frontend no longer calls them.

use serde::Serialize;
use std::collections::HashMap;
use tauri::AppHandle;

#[derive(Serialize)]
pub struct VaultStatus {
  pub unlocked: bool,
  pub init_error: Option<String>,
}

const VAULT_OPEN: VaultStatus = VaultStatus {
  unlocked: true,
  init_error: None,
};

#[tauri::command]
pub async fn stronghold_init() -> Result<VaultStatus, String> {
  Ok(VAULT_OPEN)
}

#[tauri::command]
pub async fn stronghold_status() -> Result<VaultStatus, String> {
  Ok(VAULT_OPEN)
}

#[tauri::command]
pub async fn stronghold_keys() -> Result<Vec<Vec<u8>>, String> {
  Ok(Vec::new())
}

#[tauri::command]
pub async fn stronghold_get(keys: Vec<String>) -> Result<HashMap<String, Option<Vec<u8>>>, String> {
  Ok(keys.into_iter().map(|key| (key, None)).collect())
}

/// Accepts and discards writes: Social Downloader keeps no credentials.
#[tauri::command]
pub async fn stronghold_set(entries: HashMap<String, Option<Vec<u8>>>) -> Result<(), String> {
  let _ = entries;
  Ok(())
}

#[derive(Serialize)]
pub struct UpdateCheck {
  pub available: bool,
  pub current_version: String,
  pub available_version: Option<String>,
}

// TODO(updater): re-enable the app self-updater once Social Downloader has its own signing
// key and release endpoint: add `tauri-plugin-updater` back, register it in
// lib.rs, restore `updater:default` in capabilities/default.json and the
// `plugins.updater` block (pubkey + endpoints) in tauri.conf.json, then replace
// these stubs with real check/download/install commands.
const UPDATES_DISABLED: &str = "App updates are not available in this build.";

#[tauri::command]
pub async fn updater_check(app: AppHandle) -> Result<UpdateCheck, String> {
  Ok(UpdateCheck {
    available: false,
    current_version: app.package_info().version.to_string(),
    available_version: None,
  })
}

#[tauri::command]
pub async fn updater_download() -> Result<(), String> {
  Err(UPDATES_DISABLED.into())
}

#[tauri::command]
pub async fn updater_install() -> Result<(), String> {
  Err(UPDATES_DISABLED.into())
}
