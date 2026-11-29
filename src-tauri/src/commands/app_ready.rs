use crate::updater;
use crate::SharedConfig;
use std::env::args;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn app_ready(app: AppHandle, cfg_handle: State<'_, SharedConfig>) {
  let args: Vec<String> = args().collect();
  let is_autostart = args.contains(&"--auto-start".to_string());
  let cfg = cfg_handle.load();

  // A relaunch by the updater keeps the window as it was and never takes focus.
  if updater::is_update_restart() {
    if !updater::is_hidden_restart() {
      app.get_webview_window("main").unwrap().show().unwrap();
    }
    updater::yield_focus(&app);
    return;
  }

  if cfg.system.auto_start_minimised && is_autostart {
    return;
  }

  app.get_webview_window("main").unwrap().show().unwrap();
  #[cfg(target_os = "macos")]
  {
    app.get_webview_window("main").unwrap().set_focus().unwrap();
  }
}
