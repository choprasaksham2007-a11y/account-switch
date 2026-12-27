//! Desktop-only integrations. The binary and public release link are fixed.
//! The browser edition cannot opt a user into startup or open a URL.
use super::*;

#[cfg(all(feature = "desktop", windows))]
mod startup {
    use super::*;
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE},
    };
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "Account Switch Desktop";
    fn executable() -> Result<String> {
        let exe = env::current_exe()?;
        reject_links(&exe)?;
        let text = exe
            .to_str()
            .context("Use a folder with a Windows file name.")?;
        ensure!(
            !text.contains('"') && text.encode_utf16().count() < 250,
            "Choose a shorter folder for launch at login."
        );
        Ok(format!("\"{text}\""))
    }
    pub(super) fn status() -> Result<bool> {
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(KEY, KEY_READ)?;
        Ok(key.get_value::<String, _>(NAME).ok().as_ref() == Some(&executable()?))
    }
    pub(super) fn change(enabled: bool) -> Result<()> {
        let command = executable()?;
        let key = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(KEY, KEY_WRITE | KEY_READ)
            .context("Windows could not open your launch at login settings.")?;
        if enabled {
            key.set_value(NAME, &command)
                .context("Could not enable launch at login.")?;
        } else if key.get_value::<String, _>(NAME).ok().as_ref() == Some(&command) {
            key.delete_value(NAME)
                .context("Could not disable launch at login.")?;
        }
        ensure!(
            status()? == enabled,
            "Windows did not confirm your startup preference."
        );
        Ok(())
    }
}
pub(crate) fn startup_enabled() -> bool {
    #[cfg(all(feature = "desktop", windows))]
    {
        startup::status().unwrap_or(false)
    }
    #[cfg(not(all(feature = "desktop", windows)))]
    {
        false
    }
}
pub(crate) fn set_startup(enabled: bool) -> Result<()> {
    #[cfg(all(feature = "desktop", windows))]
    {
        startup::change(enabled)
    }
    #[cfg(not(all(feature = "desktop", windows)))]
    {
        let _ = enabled;
        // The macOS parent checks the unlocked result before changing SMAppService.
        ensure!(
            cfg!(all(target_os = "macos", feature = "desktop")),
            "Launch at login requires the desktop app."
        );
        Ok(())
    }
}
pub(crate) fn open_release() -> Result<()> {
    ensure!(
        cfg!(feature = "desktop"),
        "Open releases in Account Switcher Desktop."
    );
    let url = crate::online::RELEASES;
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let null = std::ptr::null();
        let target = url.encode_utf16().chain([0]).collect::<Vec<_>>();
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                null,
                target.as_ptr(),
                null,
                null,
                SW_SHOWNORMAL,
            )
        };
        ensure!(
            result as isize > 32,
            "Open the Account Switcher releases page in your browser."
        );
    }
    #[cfg(target_os = "macos")]
    {
        ensure!(
            std::process::Command::new("/usr/bin/open")
                .arg(url)
                .status()?
                .success(),
            "Open the Account Switcher releases page in your browser."
        );
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = url;
    }
    Ok(())
}
