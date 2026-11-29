//! Silent self-updater.
//!
//! Checks the endpoint from `plugins.updater` in tauri.conf.json at launch and every
//! four hours. A newer, signed release is downloaded in the background without any
//! prompt; errors (including a missing release feed) are only logged.
//!
//! - macOS / Linux (AppImage): the bundle is replaced in place right away, so the next
//!   launch runs the new version. The app relaunches itself once it is idle (no queued or
//!   running jobs, no tool install and the window not focused), keeping the window hidden
//!   or visible as it was and handing focus back to the previous app.
//! - Windows: the NSIS installer (`installMode: quiet`) closes the app, so it only runs
//!   when the app is idle (it relaunches the app afterwards) or when the user quits.
//!
//! After an update the next launch shows one "Updated to vX.Y.Z" toast
//! (see [`updater_take_notice`]).

use crate::binaries::binaries_manager::BinariesManager;
use crate::paths::PathsManager;
use crate::scheduling::dispatcher::active_jobs;
use crate::SharedConfig;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Error as UpdaterError, Update, UpdaterExt};

const FIRST_CHECK_DELAY: Duration = Duration::from_secs(5);
const CHECK_INTERVAL: Duration = Duration::from_secs(4 * 60 * 60);
const IDLE_POLL: Duration = Duration::from_secs(30);
/// Consecutive idle polls required before the app relaunches or installs.
const IDLE_POLLS_REQUIRED: u32 = 2;
const NOTICE_FILE: &str = "update-notice";

/// Added to the arguments of a relaunch done by the updater.
pub const RESTART_FLAG: &str = "--updated-restart";
/// Added next to [`RESTART_FLAG`] when the window was hidden before the relaunch.
pub const HIDDEN_FLAG: &str = "--start-hidden";

/// Whether this process was started by an updater relaunch.
pub fn is_update_restart() -> bool {
  std::env::args().any(|a| a == RESTART_FLAG)
}

/// Whether the updater relaunch should keep the window hidden.
pub fn is_hidden_restart() -> bool {
  is_update_restart() && std::env::args().any(|a| a == HIDDEN_FLAG)
}

/// Starts the background check loop. Debug builds never update themselves.
pub fn start(app: &AppHandle) {
  if cfg!(debug_assertions) {
    return;
  }
  let app = app.clone();
  tauri::async_runtime::spawn(async move {
    tokio::time::sleep(FIRST_CHECK_DELAY).await;
    loop {
      if app.state::<SharedConfig>().load().update.update_app {
        match check_and_stage(&app).await {
          Ok(true) => {
            apply_when_idle(&app).await;
            return;
          }
          Ok(false) => {}
          Err(UpdaterError::ReleaseNotFound) => tracing::debug!("no app release published yet"),
          Err(e) => tracing::warn!("app update failed: {e}"),
        }
      }
      tokio::time::sleep(CHECK_INTERVAL).await;
    }
  });
}

/// Checks for a newer release and downloads it. Returns `true` once an update is staged.
async fn check_and_stage(app: &AppHandle) -> Result<bool, UpdaterError> {
  let Some(update) = app.updater()?.check().await? else {
    tracing::debug!("app is up to date");
    return Ok(false);
  };
  tracing::info!(
    "downloading app update {} -> {}",
    update.current_version,
    update.version
  );
  stage(app, update).await?;
  Ok(true)
}

/// macOS / Linux: install right away; the running process keeps working until relaunch.
#[cfg(not(windows))]
async fn stage(app: &AppHandle, update: Update) -> Result<(), UpdaterError> {
  update.download_and_install(|_, _| {}, || {}).await?;
  write_notice(app, &update.version);
  tracing::info!("app update {} installed, relaunch pending", update.version);
  Ok(())
}

/// Windows: only download; the installer closes the app, so it runs later.
#[cfg(windows)]
async fn stage(app: &AppHandle, update: Update) -> Result<(), UpdaterError> {
  let bytes = update.download(|_, _| {}, || {}).await?;
  let _ = app;
  *staged().lock().unwrap() = Some((update, bytes));
  Ok(())
}

#[cfg(windows)]
type Staged = std::sync::Mutex<Option<(Update, Vec<u8>)>>;

#[cfg(windows)]
fn staged() -> &'static Staged {
  static STAGED: std::sync::OnceLock<Staged> = std::sync::OnceLock::new();
  STAGED.get_or_init(Default::default)
}

/// Windows: runs a downloaded installer when the user quits (no relaunch).
#[cfg(windows)]
pub fn install_on_exit(app: &AppHandle) {
  let Some((update, bytes)) = staged().lock().unwrap().take() else {
    return;
  };
  write_notice(app, &update.version);
  if let Err(e) = update.restart_after_install(false).install(bytes) {
    tracing::warn!("app update install on exit failed: {e}");
  }
}

#[cfg(not(windows))]
pub fn install_on_exit(_app: &AppHandle) {}

fn is_idle(app: &AppHandle) -> bool {
  if active_jobs() > 0 {
    return false;
  }
  if app
    .try_state::<BinariesManager>()
    .is_some_and(|b| b.is_installing())
  {
    return false;
  }
  app
    .get_webview_window("main")
    .map(|w| !w.is_focused().unwrap_or(true))
    .unwrap_or(true)
}

async fn apply_when_idle(app: &AppHandle) {
  let mut idle_polls = 0;
  loop {
    tokio::time::sleep(IDLE_POLL).await;
    idle_polls = if is_idle(app) { idle_polls + 1 } else { 0 };
    if idle_polls >= IDLE_POLLS_REQUIRED {
      break;
    }
  }
  apply_now(app);
}

#[cfg(windows)]
fn apply_now(app: &AppHandle) {
  let Some((update, bytes)) = staged().lock().unwrap().take() else {
    return;
  };
  write_notice(app, &update.version);
  tracing::info!("installing app update {}", update.version);
  app.cleanup_before_exit();
  // Runs the quiet NSIS installer, which relaunches the app; exits this process on success.
  if let Err(e) = update.install(bytes) {
    tracing::warn!("app update install failed: {e}");
  }
}

#[cfg(not(windows))]
fn apply_now(app: &AppHandle) {
  let hidden = app
    .get_webview_window("main")
    .map(|w| !w.is_visible().unwrap_or(false))
    .unwrap_or(true);
  let mut args: Vec<std::ffi::OsString> = std::env::args_os()
    .skip(1)
    .filter(|a| a != RESTART_FLAG && a != HIDDEN_FLAG)
    .collect();
  args.push(RESTART_FLAG.into());
  if hidden {
    args.push(HIDDEN_FLAG.into());
  }
  let exe = match tauri::process::current_binary(&app.env()) {
    Ok(exe) => exe,
    Err(e) => {
      tracing::warn!("cannot relaunch after update: {e}");
      return;
    }
  };
  tracing::info!("relaunching into the updated app");
  app.cleanup_before_exit();
  match std::process::Command::new(exe).args(args).spawn() {
    Ok(_) => std::process::exit(0),
    Err(e) => tracing::warn!("relaunch after update failed: {e}"),
  }
}

/// Gives a relaunched process time for the old one to exit (single-instance lock).
pub fn wait_for_previous_instance() {
  if is_update_restart() {
    std::thread::sleep(Duration::from_millis(800));
  }
}

/// After an updater relaunch on macOS, hand focus back to whatever app was in front.
pub fn yield_focus(app: &AppHandle) {
  #[cfg(target_os = "macos")]
  {
    let _ = app.run_on_main_thread(|| {
      if let Some(mtm) = objc2::MainThreadMarker::new() {
        objc2_app_kit::NSApplication::sharedApplication(mtm).deactivate();
      }
    });
  }
  #[cfg(not(target_os = "macos"))]
  let _ = app;
}

fn notice_path(app: &AppHandle) -> PathBuf {
  app.state::<PathsManager>().app_dir().join(NOTICE_FILE)
}

fn write_notice(app: &AppHandle, version: &str) {
  if let Err(e) = std::fs::write(notice_path(app), version) {
    tracing::warn!("cannot write update notice: {e}");
  }
}

/// Returns the new version once after an update (for the "Updated to vX.Y.Z" toast).
#[tauri::command]
pub fn updater_take_notice(app: AppHandle) -> Option<String> {
  let path = notice_path(&app);
  let version = std::fs::read_to_string(&path).ok()?;
  let _ = std::fs::remove_file(&path);
  notice_for(version.trim(), &app.package_info().version.to_string())
}

fn notice_for(noted: &str, current: &str) -> Option<String> {
  (noted == current).then(|| current.to_string())
}

#[cfg(test)]
mod tests {
  use super::notice_for;

  #[test]
  fn notice_only_for_the_running_version() {
    assert_eq!(notice_for("1.0.1", "1.0.1"), Some("1.0.1".into()));
    assert_eq!(notice_for("1.0.1", "1.0.0"), None);
    assert_eq!(notice_for("", "1.0.0"), None);
  }
}
