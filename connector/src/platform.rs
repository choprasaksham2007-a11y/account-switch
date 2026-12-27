//! OS boundaries. The extension supplies no paths, commands, install targets or process IDs.
use anyhow::{Context, Result, ensure};
use std::{
    env, fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
};

mod integrations;
mod preferences;
pub(crate) use preferences::{open_release, set_startup, startup_enabled};
#[cfg(any(target_os = "macos", test))]
mod keychain;
mod protection;
pub use integrations::{desktop_running, open_project, pick_folder, registration_health, repair};
#[cfg(windows)]
pub(crate) use windows::verified_desktop;
pub fn protect(bytes: &[u8]) -> Result<zeroize::Zeroizing<Vec<u8>>> {
    protection::transform(bytes, true)
}
pub fn unprotect(bytes: &[u8]) -> Result<zeroize::Zeroizing<Vec<u8>>> {
    protection::transform(bytes, false)
}
pub fn hello() -> Result<()> {
    protection::hello()
}
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as os;
#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as os;

pub use os::{benchmark_discovery, close_desktop, confirm, reopen_desktop, show_message};

/// Walk from root to leaf, so an ancestor redirect is caught before its children
/// are consulted. Missing files are allowed during enrollment and first launch.
pub fn reject_links(path: &Path) -> Result<()> {
    ensure!(
        path.is_absolute() && !path.components().any(|c| c == Component::ParentDir),
        "Account storage requires an absolute, normalized path."
    );
    #[cfg(windows)]
    os::require_local(path)?;
    let mut cursor = PathBuf::new();
    for component in path.components() {
        cursor.push(component);
        if matches!(component, Component::RootDir | Component::Prefix(_)) {
            continue;
        }
        #[cfg(windows)]
        let attrs = os::is_reparse(&cursor);
        #[cfg(unix)]
        let attrs = fs::symlink_metadata(&cursor).map(|m| m.file_type().is_symlink());
        match attrs {
            Ok(linked) => {
                ensure!(
                    !linked,
                    "Refusing a symbolic link or junction in account storage."
                );
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(e).context("Cannot verify an account storage path."),
        }
    }
    Ok(())
}

/// Harden only the app-owned target and newly created ancestors. Never reset the
/// permissions of a pre-existing parent (for example the user's home or .codex).
pub fn private_dir(path: &Path) -> Result<()> {
    reject_links(path)?;
    ensure!(
        path.file_name().is_some(),
        "Cannot use a volume as account storage."
    );
    if let Some(parent) = path.parent()
        && !parent.try_exists()?
    {
        private_dir(parent)?;
    }
    if !path.try_exists()?
        && let Err(error) = os::create_private_directory(path)
        && error.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(error).context("Could not create private account storage.");
    }
    reject_links(path)?;
    ensure!(path.is_dir(), "Account storage must be a directory.");
    os::restrict(path, true)
}

/// Create a private temporary beside the destination, then replace in one
/// same-volume operation. Never open or truncate the old file for writing.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    write_file(path, bytes, false)
}

fn write_file(path: &Path, bytes: &[u8], executable: bool) -> Result<()> {
    reject_links(path)?;
    let parent = path.parent().context("Account file has no parent.")?;
    if !parent.try_exists()? {
        private_dir(parent)?;
    }
    if path.try_exists()? {
        ensure!(
            path.is_file(),
            "Expected a regular file in account storage."
        );
    }
    let mut tmp = tempfile::Builder::new()
        .prefix(".as-")
        .tempfile_in(parent)?;
    os::restrict(tmp.path(), false)?;
    tmp.write_all(bytes)?;
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(windows)]
    let _ = executable;
    tmp.as_file().sync_all()?;
    let temp_path = tmp.into_temp_path();
    reject_links(path)?;
    os::replace(&temp_path, path)?;
    Ok(())
}

fn install_dir() -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("Current user application data directory is unavailable.")?
        .join("Account Switch")
        .join("connector"))
}

fn installed_binary(dir: &Path) -> PathBuf {
    dir.join(format!("account-switch{}", env::consts::EXE_SUFFIX))
}

fn native_manifest(extension_id: &str, binary: &Path) -> Result<Vec<u8>> {
    ensure!(
        extension_id.len() == 32 && extension_id.bytes().all(|b| (b'a'..=b'p').contains(&b)),
        "The extension ID must be 32 lowercase letters from a through p."
    );
    ensure!(
        binary.is_absolute(),
        "A native connector requires an absolute path."
    );
    Ok(serde_json::to_vec_pretty(&serde_json::json!({
        "name": crate::HOST,
        "description": "Codex and Antigravity Account Switcher local connector",
        "path": binary.to_str().context("Unsupported installation path.")?,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{extension_id}/")],
    }))?)
}

pub fn install(extension_id: &str) -> Result<PathBuf> {
    let root = install_dir()?;
    let binary = installed_binary(&root);
    let manifest = native_manifest(extension_id, &binary)?;
    let location = os::manifest_location(&root)?;
    reject_links(&location)?;
    private_dir(&root)?;
    reject_links(&binary)?;
    let current = env::current_exe()?;
    if !binary.try_exists()? || current.canonicalize()? != binary.canonicalize()? {
        let source = fs::read(current)?;
        if !binary.is_file() || fs::read(&binary)? != source {
            write_file(&binary, &source, true)
                .context("Cannot update the connector. Close Account Switcher and try again.")?;
            ensure!(
                fs::read(&binary)? == source,
                "Connector verification failed."
            );
        }
    }
    atomic_write(&location, &manifest)?;
    os::register(&location)?;
    Ok(binary)
}

/// Remove only our host registration and executable. Accounts, settings and
/// the user's Codex home are deliberately outside the uninstaller's scope.
pub fn uninstall() -> Result<()> {
    let root = install_dir()?;
    let binary = installed_binary(&root);
    let location = os::manifest_location(&root)?;
    reject_links(&binary)?;
    reject_links(&location)?;
    os::unregister(&location)?;
    if location.try_exists()? {
        fs::remove_file(location)?;
    }
    if binary.try_exists()? {
        #[cfg(windows)]
        if env::current_exe()?.canonicalize()? == binary.canonicalize()? {
            // This running EXE is locked. Registration is gone; it is now inert.
            return Ok(());
        }
        fs::remove_file(binary)?;
    }
    // Never recursively delete a path supplied by the file system.
    let _ = fs::remove_dir(root);
    Ok(())
}

// Some desktop launchers pass the installed Codex CLI as an absolute path.
// Treat this as the ordinary installation only if both paths independently
// resolve to the same native binary. A custom CLI must handle its own routing.
pub(crate) fn standard_usage_cli() -> bool {
    let Some(value) = env::var_os("CODEX_CLI_PATH").filter(|s| !s.is_empty()) else {
        return true;
    };
    let candidate = Path::new(&value);
    os::bundled_cli()
        .ok()
        .flatten()
        .is_some_and(|bundled| same_bundled_cli(candidate, &bundled))
}

fn same_bundled_cli(candidate: &Path, bundled: &Path) -> bool {
    candidate.is_absolute()
        && bundled.is_absolute()
        && native_cli(bundled).is_some_and(|bin| {
            candidate
                .canonicalize()
                .is_ok_and(|resolved| resolved == bin)
        })
}

/// Resolve the CLI directly instead of passing a browser string through a shell.
/// Never use relative PATH entries or launch a .cmd/.ps1 wrapper as Codex.
pub fn codex_cli() -> Result<PathBuf> {
    let name = if cfg!(windows) { "codex.exe" } else { "codex" };
    if let Some(value) = env::var_os("CODEX_CLI_PATH").filter(|s| !s.is_empty()) {
        let candidate = PathBuf::from(value);
        if candidate.is_absolute() {
            return native_cli(&candidate)
                .context("CODEX_CLI_PATH is not a native Codex executable.");
        }
        ensure!(
            candidate == Path::new("codex") || candidate == Path::new(name),
            "Use an absolute executable path for CODEX_CLI_PATH."
        );
    } else if let Some(path) = os::bundled_cli()?
        && let Some(found) = native_cli(&path)
    {
        return Ok(found);
    }
    let mut dirs: Vec<PathBuf> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect();
    #[cfg(windows)]
    if let Some(appdata) = dirs::data_local_dir() {
        dirs.push(appdata.join("Programs/OpenAI/Codex/bin"));
    }
    #[cfg(unix)]
    dirs.extend([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]);
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/bin"));
    }
    for dir in dirs {
        let candidate = dir.join(name);
        if let Some(found) = native_cli(&candidate) {
            return Ok(found);
        }
        for root in [dir.join("node_modules"), dir.join("../lib/node_modules")] {
            if let Some(found) = npm_cli(&root, name) {
                return Ok(found);
            }
        }
    }
    anyhow::bail!("Install Codex Desktop or the Codex CLI to add accounts and refresh usage.")
}

fn native_cli(candidate: &Path) -> Option<PathBuf> {
    use std::io::Read;
    let path = candidate.canonicalize().ok()?;
    if !path.is_file() {
        return None;
    }
    let mut hdr = [0; 4];
    fs::File::open(&path).ok()?.read_exact(&mut hdr).ok()?;
    #[cfg(windows)]
    let native = &hdr[..2] == b"MZ"
        && path.extension()?.eq_ignore_ascii_case("exe")
        && !os::is_desktop_binary(&path);
    #[cfg(unix)]
    let native = {
        use std::os::unix::fs::PermissionsExt;
        let mach = matches!(
            u32::from_be_bytes(hdr),
            0xfeedface
                | 0xcefaedfe
                | 0xfeedfacf
                | 0xcffaedfe
                | 0xcafebabe
                | 0xbebafeca
                | 0xcafebabf
                | 0xbfbafeca
        );
        fs::metadata(&path).ok()?.permissions().mode() & 0o111 != 0 && (mach || &hdr == b"\x7fELF")
    };
    native.then_some(path)
}

fn npm_cli(node_modules: &Path, name: &str) -> Option<PathBuf> {
    let root = node_modules.join("@openai/codex");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("package.json")).ok()?).ok()?;
    if manifest.get("name")?.as_str()? != "@openai/codex" {
        return None;
    }
    let arch = match env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return None,
    };
    let (platform, suffix) = match env::consts::OS {
        "windows" => ("win32", "pc-windows-msvc"),
        "macos" => ("darwin", "apple-darwin"),
        "linux" => ("linux", "unknown-linux-musl"),
        _ => return None,
    };
    let dep = format!("@openai/codex-{platform}-{arch}");
    let triple = format!("{}-{suffix}", env::consts::ARCH);
    for package in [
        root.join("node_modules").join(&dep),
        node_modules.join(&dep),
        root,
    ] {
        for leaf in ["bin", "codex"] {
            let bin = package.join("vendor").join(&triple).join(leaf).join(name);
            if let Some(native) = native_cli(&bin) {
                return Some(native);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_pins_one_origin() {
        let path = env::temp_dir().join("account switch").join("host");
        let id = "abcdefghijklmnopabcdefghijklmnop";
        let json: serde_json::Value =
            serde_json::from_slice(&native_manifest(id, &path).unwrap()).unwrap();
        assert_eq!(json["type"], "stdio");
        assert_eq!(json["path"], path.to_str().unwrap());
        assert_eq!(
            json["allowed_origins"],
            serde_json::json!([format!("chrome-extension://{id}/")])
        );
        for invalid in [
            "*",
            "",
            "chrome-extension://example/",
            "abcdefghijklmnopabcdefghijklmnox",
        ] {
            assert!(native_manifest(invalid, &path).is_err());
        }
        assert!(native_manifest(id, Path::new("relative.exe")).is_err());
    }

    #[test]
    fn atomic_replacement_is_private_and_clean() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp
            .path()
            .canonicalize()?
            .join("non ascii é 资料")
            .join("private");
        private_dir(&root)?;
        let file = root.join("test.json");
        atomic_write(&file, b"original data")?;
        atomic_write(&file, b"next")?;
        assert_eq!(fs::read(&file)?, b"next");
        assert_eq!(fs::read_dir(&root)?.count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&root)?.permissions().mode() & 0o777, 0o700);
            assert_eq!(fs::metadata(&file)?.permissions().mode() & 0o777, 0o600);
        }
        assert!(atomic_write(&root, b"no").is_err());
        // PathBuf::join normalizes '..' away for Windows verbatim paths.
        #[cfg(windows)]
        let unnormalized = Path::new(r"C:\example\..\other.json");
        #[cfg(unix)]
        let unnormalized = Path::new("/example/../other.json");
        assert!(reject_links(unnormalized).is_err());
        assert!(reject_links(Path::new("relative")).is_err());
        Ok(())
    }

    #[test]
    fn bundled_usage_route_requires_the_same_native_file() -> Result<()> {
        let here = env::current_exe()?;
        assert!(same_bundled_cli(&here, &here));
        assert!(same_bundled_cli(&here.canonicalize()?, &here));
        let temp = tempfile::tempdir()?;
        let fake = temp.path().join("codex.exe");
        fs::write(&fake, b"echo fake")?;
        assert!(!same_bundled_cli(&fake, &here));
        assert!(!same_bundled_cli(&fake, &fake));
        assert!(!same_bundled_cli(Path::new("codex"), &here));
        assert!(!same_bundled_cli(&temp.path().join("missing"), &here));
        Ok(())
    }

    #[test]
    fn rejects_script_as_cli() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let fake = temp.path().join("codex.exe");
        fs::write(&fake, b"echo fake")?;
        assert!(native_cli(&fake).is_none());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn linked_ancestor_is_rejected() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().canonicalize()?;
        std::os::unix::fs::symlink(&dir, dir.join("link"))?;
        assert!(atomic_write(&dir.join("link/sub/file"), b"test").is_err());
        assert!(!dir.join("sub").exists());
        Ok(())
    }
}
