//! Harmless stand-ins for commands whose backends were removed.
//!
//! Social Downloader ships without login/cookie storage (Stronghold). The commands
//! stay registered so an older frontend that still invokes them keeps working; they never store or fetch anything.
//! Remove them once the frontend no longer calls them.

use serde::Serialize;
use std::collections::HashMap;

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
