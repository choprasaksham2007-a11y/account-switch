//! Windows data protection is bound to the interactive account. There is no
//! machine-wide flag, exported encryption key or Windows password prompt.
use anyhow::Result;
#[cfg(windows)]
use anyhow::{Context, ensure};
#[cfg(windows)]
use zeroize::Zeroize;
use zeroize::Zeroizing;
#[cfg(windows)]
pub(super) fn transform(bytes: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    };
    ensure!(
        !bytes.is_empty() && bytes.len() <= 4 * 1024 * 1024,
        "Invalid protected record size."
    );
    let src = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI reads src during the call and returns a LocalAlloc buffer.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &src,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &src,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        ensure!(
            ok != 0 && !out.pbData.is_null(),
            "Windows could not protect or open this login under the current user."
        );
        let data = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let copy = Zeroizing::new(data.to_vec());
        data.zeroize();
        LocalFree(out.pbData.cast());
        Ok(copy)
    }
}
#[cfg(target_os = "macos")]
pub(super) fn transform(bytes: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    super::keychain::transform(bytes, encrypt)
}
#[cfg(not(any(windows, target_os = "macos")))]
pub(super) fn transform(_bytes: &[u8], _encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    anyhow::bail!("Windows login protection requires Windows.")
}
#[cfg(windows)]
pub(super) fn hello() -> Result<()> {
    use windows::{
        Security::Credentials::UI::{
            UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
        },
        Win32::{
            System::WinRT::{
                IUserConsentVerifierInterop, RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize,
            },
            UI::WindowsAndMessaging::GetForegroundWindow,
        },
        core::{HSTRING, factory},
    };
    use windows_future::IAsyncOperation;
    // WinRT needs an MTA on the calling thread. The user-initiated browser
    // command is the only entry point. No biometric data enters this app.
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED).context("Unable to start Windows Hello.")?;
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                unsafe { RoUninitialize() }
            }
        }
        let _apt = Apartment;
        let ready = UserConsentVerifier::CheckAvailabilityAsync()?.join()?;
        ensure!(
            ready == UserConsentVerifierAvailability::Available,
            "Windows Hello is unavailable. Use the Account Switcher PIN."
        );
        let window = GetForegroundWindow();
        ensure!(
            !window.0.is_null(),
            "Open Account Switcher and try Windows Hello again."
        );
        let interop = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
        let op: IAsyncOperation<UserConsentVerificationResult> = interop
            .RequestVerificationForWindowAsync(
                window,
                &HSTRING::from("Confirm your identity to open Account Switcher"),
            )?;
        ensure!(
            op.join()? == UserConsentVerificationResult::Verified,
            "Windows Hello was canceled or could not verify your identity."
        );
        Ok(())
    }
}
#[cfg(not(windows))]
pub(super) fn hello() -> Result<()> {
    anyhow::bail!("Windows Hello requires Windows.")
}
