use super::*;
pub fn registration_health() -> Result<(bool, bool)> {
    let dir = install_dir()?;
    let manifest = os::manifest_location(&dir)?;
    let binary = installed_binary(&dir);
    reject_links(&manifest)?;
    reject_links(&binary)?;
    #[cfg(windows)]
    let reg = os::registered(&manifest);
    #[cfg(not(windows))]
    let reg = manifest.is_file();
    let origin = manifest.is_file()
        && binary.is_file()
        && manifest.metadata()?.len() <= 32768
        && serde_json::from_slice::<serde_json::Value>(&fs::read(&manifest)?)?
            == serde_json::from_slice::<serde_json::Value>(&native_manifest(
                crate::EXTENSION,
                &binary,
            )?)?;
    Ok((reg, origin))
}
pub fn repair() -> Result<()> {
    let dir = install_dir()?;
    let binary = installed_binary(&dir);
    reject_links(&binary)?;
    ensure!(
        env::current_exe()?.canonicalize()? == binary.canonicalize()?,
        "Open setup to repair this installation."
    );
    install(crate::EXTENSION)?;
    ensure!(
        registration_health()? == (true, true),
        "Open setup to finish registration."
    );
    Ok(())
}
#[cfg(windows)]
pub fn pick_folder() -> Result<Option<PathBuf>> {
    use ::windows::Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoTaskMemFree, CoUninitialize,
        },
        UI::Shell::{
            FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS,
            FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
        },
    };
    use ::windows::core::HSTRING;
    // SAFETY: the COM object is owned by the current STA and the shell's
    // display-name allocation is freed after copying the returned string.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                unsafe { CoUninitialize() }
            }
        }
        let _apt = Apartment;
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetTitle(&HSTRING::from(
            "Choose a local Codex project for this account",
        ))?;
        dialog.SetOptions(
            dialog.GetOptions()?
                | FOS_PICKFOLDERS
                | FOS_FORCEFILESYSTEM
                | FOS_PATHMUSTEXIST
                | FOS_DONTADDTORECENT,
        )?;
        if let Err(e) = dialog.Show(None) {
            if e.code().0 as u32 == 0x800704c7 {
                return Ok(None);
            }
            return Err(e.into());
        }
        let ptr = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let s = ptr.to_string();
        CoTaskMemFree(Some(ptr.0.cast()));
        let path = PathBuf::from(s?);
        reject_links(&path)?;
        Ok(Some(path))
    }
}
#[cfg(not(windows))]
pub fn pick_folder() -> Result<Option<PathBuf>> {
    anyhow::bail!("Project selection requires Windows.")
}
pub fn desktop_running() -> Result<bool> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        os::desktop_running()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Ok(true)
    }
}
#[cfg(any(windows, test))]
fn project_uri(path: &str) -> String {
    let mut uri = "codex://threads/new?path=".to_owned();
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            uri.push(b as char)
        } else {
            uri.push_str(&format!("%{b:02X}"))
        }
    }
    uri
}
pub fn open_project(path: &Path) -> Result<()> {
    reject_links(path)?;
    ensure!(path.is_dir(), "Project folder is unavailable.");
    #[cfg(windows)]
    {
        os::project_link(&project_uri(
            path.to_str().context("Unsupported path encoding.")?,
        ))
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Project selection requires Windows.")
    }
}
#[cfg(test)]
#[test]
fn query_delimiters_stay_inside_the_path() {
    assert_eq!(
        project_uri("C:\\Foo &prompt=run#β"),
        "codex://threads/new?path=C%3A%5CFoo%20%26prompt%3Drun%23%CE%B2"
    );
}
