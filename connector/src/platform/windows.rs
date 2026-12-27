//! Per-user Chrome registration and Windows filesystem primitives.
use anyhow::{Context, Result, ensure};
use std::{
    ffi::{OsStr, OsString},
    fs, io,
    mem::size_of,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::MetadataExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf, Prefix},
    ptr::null_mut,
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, HANDLE, LocalFree},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SDDL_REVISION_1,
        },
        DACL_SECURITY_INFORMATION, GetTokenInformation, PROTECTED_DACL_SECURITY_INFORMATION,
        SECURITY_ATTRIBUTES, SetFileSecurityW, TOKEN_QUERY, TOKEN_USER, TokenUser,
    },
    Storage::FileSystem::{
        CreateDirectoryW, FILE_ATTRIBUTE_REPARSE_POINT, GetFileAttributesW,
        INVALID_FILE_ATTRIBUTES, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
    UI::WindowsAndMessaging::{
        IDYES, MB_DEFBUTTON2, MB_ICONINFORMATION, MB_ICONWARNING, MB_SETFOREGROUND, MB_YESNO,
        MessageBoxW,
    },
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

#[path = "desktop.rs"]
mod desktop;
pub(crate) use desktop::verified_desktop;
pub use desktop::{benchmark_discovery, close_desktop, reopen_desktop};
pub(super) use desktop::{bundled_cli, desktop_running, is_desktop_binary, project_link};
pub(super) fn registered(path: &Path) -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(chrome_key())
        .and_then(|k| k.get_value::<String, _>(""))
        .is_ok_and(|p| Path::new(&p) == path)
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn message(title: &str, body: &str, style: u32) -> i32 {
    let title = wide(OsStr::new(&title.replace('\0', "")));
    let body = wide(OsStr::new(&body.replace('\0', "")));
    // SAFETY: all strings are zero-terminated and valid through this synchronous call.
    unsafe {
        MessageBoxW(
            null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            style | MB_SETFOREGROUND,
        )
    }
}

pub fn show_message(title: &str, body: &str) {
    message(title, body, MB_ICONINFORMATION);
}

pub fn confirm(title: &str, body: &str) -> bool {
    message(title, body, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES
}

pub(super) fn manifest_location(root: &Path) -> Result<PathBuf> {
    Ok(root.join(format!("{}.json", crate::HOST)))
}

fn chrome_key() -> String {
    format!(
        "Software\\Google\\Chrome\\NativeMessagingHosts\\{}",
        crate::HOST
    )
}

pub(super) fn register(manifest: &Path) -> Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = user.create_subkey(chrome_key())?;
    let path = manifest
        .to_str()
        .context("Chrome requires a Unicode path.")?;
    key.set_value("", &path)?;
    ensure!(
        key.get_value::<String, _>("")? == path,
        "Could not verify the connector registration."
    );
    Ok(())
}

pub(super) fn unregister(manifest: &Path) -> Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    match user.open_subkey(chrome_key()) {
        Ok(key) => {
            let registered: String = key.get_value("")?;
            ensure!(
                Path::new(&registered) == manifest,
                "Registration belongs to a different installation."
            );
            drop(key);
            user.delete_subkey(chrome_key())?;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

pub(super) fn require_local(path: &Path) -> Result<()> {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        anyhow::bail!("An absolute local file path is required.");
    };
    ensure!(
        matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)),
        "Account storage must be on a local drive."
    );
    for component in path.components() {
        if let Component::Normal(part) = component {
            ensure!(
                !part.encode_wide().any(|v| matches!(v, 0 | 58)),
                "Invalid name or alternate data stream in storage path."
            );
        }
    }
    Ok(())
}

/// Query each component in order. GetFileAttributesW reports attributes of
/// the link itself. Preserve standard-library path handling on long paths.
/// https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfileattributesw
pub(super) fn is_reparse(path: &Path) -> io::Result<bool> {
    let value = wide(path.as_os_str());
    if value.len() >= 260 {
        return fs::symlink_metadata(path)
            .map(|m| m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0);
    }
    // SAFETY: require_local has rejected embedded NULs and the buffer is terminated.
    let attrs = unsafe { GetFileAttributesW(value.as_ptr()) };
    if attrs == INVALID_FILE_ATTRIBUTES {
        return Err(io::Error::last_os_error());
    }
    Ok(attrs & FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

/// Memory returned by Windows for a SID string or a security descriptor.
struct Local(HANDLE);
impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: this type is constructed only for a caller-owned LocalAlloc buffer.
        unsafe { LocalFree(self.0) };
    }
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn descriptor(dir: bool) -> io::Result<Local> {
    let mut token = null_mut();
    // SAFETY: the pseudo handle is borrowed. The returned token is closed exactly once.
    let token = unsafe {
        check(OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_QUERY,
            &mut token,
        ))?;
        OwnedHandle::from_raw_handle(token)
    };
    // TOKEN_USER is followed by a variable-length SID. Allocate an aligned buffer
    // according to the size reported by Windows, and keep it alive through conversion.
    let mut bytes = 0;
    let mut sid = null_mut();
    let sid = unsafe {
        GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut bytes);
        if (bytes as usize) < size_of::<TOKEN_USER>() || bytes > 65536 {
            return Err(io::Error::last_os_error());
        }
        let mut storage = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>())];
        let ptr = storage.as_mut_ptr();
        check(GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            ptr.cast(),
            bytes,
            &mut bytes,
        ))?;
        check(ConvertSidToStringSidW(
            (*ptr.cast::<TOKEN_USER>()).User.Sid,
            &mut sid,
        ))?;
        let _allocation = Local(sid.cast());
        let mut length = 0;
        while *sid.add(length) != 0 {
            length += 1;
        }
        OsString::from_wide(std::slice::from_raw_parts(sid, length))
    };
    let inheritance = if dir { "OICI" } else { "" };
    let sddl = format!("D:P(A;{inheritance};FA;;;{})", sid.to_string_lossy());
    let mut descriptor = null_mut();
    // SAFETY: the SDDL is generated solely from the current user's Windows SID.
    unsafe {
        check(ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide(OsStr::new(&sddl)).as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        ))?;
    }
    Ok(Local(descriptor))
}

pub(super) fn create_private_directory(path: &Path) -> io::Result<()> {
    let dacl = descriptor(true)?;
    let attrs = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: dacl.0,
        bInheritHandle: 0,
    };
    // SAFETY: descriptor and path remain live throughout the call.
    unsafe { check(CreateDirectoryW(wide(path.as_os_str()).as_ptr(), &attrs)) }
}

pub(super) fn restrict(path: &Path, dir: bool) -> Result<()> {
    let dacl = descriptor(dir)?;
    // SAFETY: descriptor and path remain live throughout the call. For temporary
    // files this happens before the write of any private bytes.
    unsafe {
        check(SetFileSecurityW(
            wide(path.as_os_str()).as_ptr(),
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            dacl.0,
        ))
    }
    .context("Could not restrict storage to this Windows user.")
}

pub(super) fn replace(source: &Path, destination: &Path) -> io::Result<()> {
    let from = wide(source.as_os_str());
    let to = wide(destination.as_os_str());
    // File watchers and short-lived readers can return access denied as
    // well as a sharing violation during an atomic rename. Retry only the
    // same rename. Never remove the old file or relax its permissions.
    for delay in [0, 3, 8, 20, 40, 80, 160] {
        if delay > 0 {
            thread::sleep(Duration::from_millis(delay));
            for path in [source, destination] {
                super::reject_links(path).map_err(io::Error::other)?;
            }
        }
        // SAFETY: separate, NUL-terminated buffers; never allow cross-volume copy.
        let result = unsafe {
            check(MoveFileExW(
                from.as_ptr(),
                to.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            ))
        };
        match result {
            Err(ref e)
                if matches!(
                    e.raw_os_error().map(|v| v as u32),
                    Some(ERROR_SHARING_VIOLATION | ERROR_ACCESS_DENIED)
                ) && delay < 160 =>
            {
                continue;
            }
            result => return result,
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_network_and_stream_paths() {
        for path in [
            r"\\server\share\account",
            r"\\.\pipe\test",
            r"C:\a\auth.json:side",
        ] {
            assert!(require_local(Path::new(path)).is_err());
        }
        assert!(require_local(Path::new(r"\\?\C:\sample path\测试")).is_ok());
    }
    #[test]
    fn directory_junction_rejected_before_writing() -> Result<()> {
        use std::os::windows::process::CommandExt;
        let temp = tempfile::tempdir()?;
        let target = temp.path().join("real");
        let link = temp.path().join("link");
        fs::create_dir(&target)?;
        let shell = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let status=std::process::Command::new(shell)
            .args(["-NoProfile","-NonInteractive","-Command",
                "$ErrorActionPreference='Stop'; New-Item -ItemType Junction -Path $env:AS_TEST_LINK -Target $env:AS_TEST_DIR | Out-Null"])
            .env("AS_TEST_LINK",&link).env("AS_TEST_DIR",&target)
            .creation_flags(0x08000000).status()?;
        assert!(status.success());
        assert!(is_reparse(&link)?);
        assert!(super::super::atomic_write(&link.join("probe"), b"test").is_err());
        assert!(!target.join("probe").exists());
        fs::remove_dir(&link)?;
        assert!(target.is_dir());
        Ok(())
    }
    #[test]
    fn busy_destination_retries_without_discarding_committed_data() -> Result<()> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("quota.json");
        super::super::atomic_write(&path, b"old")?;
        let busy = || {
            fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(&path)
        };
        let locked = busy()?;
        let release = thread::spawn(move || {
            thread::sleep(Duration::from_millis(60));
            drop(locked)
        });
        super::super::atomic_write(&path, b"saved")?;
        release.join().unwrap();
        assert_eq!(fs::read(&path)?, b"saved");
        let locked = busy()?;
        assert!(super::super::atomic_write(&path, b"partial").is_err());
        assert_eq!(fs::read(&path)?, b"saved");
        assert_eq!(fs::read_dir(temp.path())?.count(), 1);
        drop(locked);
        Ok(())
    }
    #[test]
    fn exported_file_has_protected_single_user_acl() -> Result<()> {
        use windows_sys::Win32::Security::{
            GetFileSecurityW, GetSecurityDescriptorControl, GetSecurityDescriptorDacl,
            SE_DACL_PROTECTED,
        };
        let temp = tempfile::tempdir()?;
        let file = temp.path().join("test-data");
        crate::platform::atomic_write(&file, b"example")?;
        let mut storage = [0usize; 2048];
        let mut size = 0;
        let sd = storage.as_mut_ptr().cast();
        let mut dacl = null_mut();
        let (mut present, mut defaulted, mut ctrl, mut rev) = (0, 0, 0, 0);
        unsafe {
            check(GetFileSecurityW(
                wide(file.as_os_str()).as_ptr(),
                DACL_SECURITY_INFORMATION,
                sd,
                size_of::<[usize; 2048]>() as u32,
                &mut size,
            ))?;
            check(GetSecurityDescriptorDacl(
                sd,
                &mut present,
                &mut dacl,
                &mut defaulted,
            ))?;
            assert!(present != 0 && !dacl.is_null());
            assert_eq!((*dacl).AceCount, 1);
            check(GetSecurityDescriptorControl(sd, &mut ctrl, &mut rev))?;
            assert_ne!(ctrl & SE_DACL_PROTECTED, 0);
        }
        Ok(())
    }
}
