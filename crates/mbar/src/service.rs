//! Client-side extensions for mbar.app: `mbar --restart` and `mbar --app`.
//!
//! Both act locally (launchd, LaunchServices) instead of messaging the daemon: a restart
//! must work when the daemon hangs, and the management window belongs to the app.

use std::process::Command;

/// The default bar's login item (`gui/<uid>/<label>`).
fn agent_target() -> String {
    // SAFETY: `getuid` has no preconditions.
    let uid = unsafe { libc::getuid() };
    format!("gui/{uid}/{}", mbar_app::BUNDLE_ID)
}

/// `mbar --restart`: restarts the default bar's login item (`launchctl kickstart -k`).
/// Returns the exit code.
pub fn restart(bar_name: &str) -> i32 {
    if !cfg!(target_os = "macos") {
        eprintln!("[!] Restart: only available on macOS (launchd)");
        return 1;
    }
    if bar_name != mbar_ipc::DEFAULT_BAR_NAME {
        eprintln!(
            "[!] Restart: only the default bar '{}' runs as a login item; use --exit and start '{bar_name}' again",
            mbar_ipc::DEFAULT_BAR_NAME
        );
        return 1;
    }
    let target = agent_target();
    let loaded = Command::new("/bin/launchctl")
        .args(["print", &target])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !loaded {
        eprintln!(
            "[!] Restart: the login item {target} is not loaded; open mbar.app (mbar --app) to set it up"
        );
        return 1;
    }
    match Command::new("/bin/launchctl")
        .args(["kickstart", "-k", &target])
        .status()
    {
        Ok(s) if s.success() => 0,
        Ok(s) => {
            eprintln!("[!] Restart: launchctl kickstart failed ({s})");
            1
        }
        Err(e) => {
            eprintln!("[!] Restart: cannot run launchctl: {e}");
            1
        }
    }
}

/// `mbar --app`: opens (or brings up) the management window of mbar.app. A running daemon
/// of the bundle forwards the reopen to the UI (`mbar_macos::sys::apps`).
pub fn open_app() -> i32 {
    if !cfg!(target_os = "macos") {
        eprintln!("[!] App: mbar.app is only available on macOS");
        return 1;
    }
    match Command::new("/usr/bin/open")
        .args(["-b", mbar_app::BUNDLE_ID])
        .status()
    {
        Ok(s) if s.success() => 0,
        Ok(_) => {
            eprintln!("[!] App: mbar.app not found (see docs/INSTALL.md)");
            1
        }
        Err(e) => {
            eprintln!("[!] App: cannot run open: {e}");
            1
        }
    }
}
