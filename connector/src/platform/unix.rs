use anyhow::{Context, Result, ensure};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
};

pub(super) fn create_private_directory(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new().mode(0o700).create(path)
}

pub(super) fn restrict(path: &Path, dir: bool) -> Result<()> {
    fs::set_permissions(
        path,
        fs::Permissions::from_mode(if dir { 0o700 } else { 0o600 }),
    )?;
    Ok(())
}

pub(super) fn replace(source: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(source, destination)?;
    if let Some(parent) = destination.parent() {
        fs::File::open(parent)?.sync_all()?;
    }
    Ok(())
}

pub(super) fn manifest_location(_root: &Path) -> Result<PathBuf> {
    let config = dirs::config_dir().context("Chrome profile directory is unavailable.")?;
    #[cfg(target_os = "macos")]
    let hosts = config.join("Google/Chrome/NativeMessagingHosts");
    #[cfg(not(target_os = "macos"))]
    let hosts = config.join("google-chrome/NativeMessagingHosts");
    Ok(hosts.join(format!("{}.json", crate::HOST)))
}

pub(super) fn register(location: &Path) -> Result<()> {
    ensure!(location.is_file(), "Chrome host manifest is missing.");
    Ok(())
}

pub(super) fn unregister(_location: &Path) -> Result<()> {
    // On macOS, the native host manifest is itself the registration.
    Ok(())
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::{
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };

    // The programs below are constants. All user-visible display text goes in
    // argv, never in the script. AppKit matches the installed bundle identifier.
    const FIND: &str = r#"
        ObjC.import('AppKit')
        let url = $.NSWorkspace.sharedWorkspace.URLForApplicationWithBundleIdentifier('com.openai.codex');
        url.isNil() ? '' : ObjC.unwrap(url.path);
    "#;
    const DESKTOP: &str = r#"
        ObjC.import('AppKit')
        function run(argv) {
            const apps = $.NSRunningApplication.runningApplicationsWithBundleIdentifier('com.openai.codex');
            const count = Number(apps.count);
            if (argv[0] === 'quit' || argv[0] === 'force') {
                for (let n=0;n<count;n++) {
                    const app = apps.objectAtIndex(n);
                    if (argv[0] === 'force') app.forceTerminate;
                    else app.terminate;
                }
            }
            return String(count);
        }
    "#;
    const DIALOG: &str = r#"
        function run(argv) {
            const app = Application.currentApplication();
            app.includeStandardAdditions = true;
            const confirm = argv[2] === 'confirm';
            const answer = app.displayDialog(argv[1], {
                withTitle: argv[0],
                buttons: confirm ? ['Cancel', 'Continue'] : ['OK'],
                defaultButton: 1,
                cancelButton: 1
            });
            return answer.buttonReturned;
        }
    "#;

    fn appkit(script: &str, arguments: &[&str]) -> Result<String> {
        let out = Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", script, "--"])
            .args(arguments)
            .stdin(Stdio::null())
            .output()?;
        ensure!(
            out.status.success(),
            "macOS could not complete the Desktop request."
        );
        Ok(String::from_utf8(out.stdout)?.trim().to_string())
    }

    fn running(action: &str) -> Result<bool> {
        Ok(appkit(DESKTOP, &[action])?.parse::<usize>()? != 0)
    }

    fn selected_application() -> Result<Option<PathBuf>> {
        let path = appkit(FIND, &[])?;
        if path.is_empty() {
            return Ok(None);
        }
        let path = PathBuf::from(path);
        ensure!(
            path.is_absolute() && path.is_dir(),
            "Invalid Desktop bundle location."
        );
        Ok(Some(path))
    }

    pub fn benchmark_discovery() -> Result<bool> {
        Ok(selected_application()?.is_some())
    }

    pub(in crate::platform) fn bundled_cli() -> Result<Option<PathBuf>> {
        let Some(app) = selected_application()? else {
            return Ok(None);
        };
        let resources = app.join("Contents/Resources");
        Ok(["codex-cli/CodexCLI.app/Contents/MacOS/codex", "codex"]
            .iter()
            .map(|p| resources.join(p))
            .find(|p| p.is_file()))
    }

    pub(in crate::platform) fn desktop_running() -> Result<bool> {
        running("status")
    }

    pub fn close_desktop(force: bool) -> Result<bool> {
        if !running("quit")? {
            return Ok(false);
        }
        let start = Instant::now();
        let mut forced = false;
        while running("status")? {
            if force && !forced && start.elapsed() >= Duration::from_secs(3) {
                running("force")?;
                forced = true;
            }
            ensure!(
                start.elapsed() < Duration::from_secs(30),
                "Quit Codex manually. Account unchanged."
            );
            thread::sleep(Duration::from_millis(100));
        }
        Ok(true)
    }

    pub fn reopen_desktop() -> Result<()> {
        let status = Command::new("/usr/bin/open")
            .args(["-b", "com.openai.codex"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        ensure!(status.success(), "Open Codex Desktop manually.");
        Ok(())
    }

    pub fn confirm(title: &str, body: &str) -> bool {
        appkit(DIALOG, &[title, body, "confirm"]).is_ok_and(|s| s == "Continue")
    }
    pub fn show_message(title: &str, body: &str) {
        let _ = appkit(DIALOG, &[title, body, "info"]);
    }
}

#[cfg(target_os = "macos")]
pub use mac::{benchmark_discovery, close_desktop, confirm, reopen_desktop, show_message};
#[cfg(target_os = "macos")]
pub(super) use mac::{bundled_cli, desktop_running};

// No Linux Desktop integration is advertised. Tests on Linux must not
// inadvertently activate an account by assuming that Desktop is closed.
#[cfg(not(target_os = "macos"))]
pub fn close_desktop(_force: bool) -> Result<bool> {
    anyhow::bail!("Desktop account switching requires Windows or macOS.")
}
#[cfg(not(target_os = "macos"))]
pub fn reopen_desktop() -> Result<()> {
    anyhow::bail!("Unsupported desktop.")
}
#[cfg(not(target_os = "macos"))]
pub fn benchmark_discovery() -> Result<bool> {
    Ok(false)
}
#[cfg(not(target_os = "macos"))]
pub(super) fn bundled_cli() -> Result<Option<PathBuf>> {
    Ok(None)
}
#[cfg(not(target_os = "macos"))]
pub fn show_message(title: &str, body: &str) {
    eprintln!("{title}\n{body}");
}
#[cfg(not(target_os = "macos"))]
pub fn confirm(_title: &str, _body: &str) -> bool {
    false
}
