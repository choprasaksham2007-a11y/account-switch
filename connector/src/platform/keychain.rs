//! macOS uses one random Keychain secret, never a key stored beside the data.
//! The file format is local to macOS. Password-encrypted exports are portable.
use anyhow::{Result, bail, ensure};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{AeadInPlace, OsRng, rand_core::RngCore},
};
use zeroize::Zeroizing;
const MAGIC: &[u8; 8] = b"ASMAC01\n";
const HEADER: usize = MAGIC.len() + 24;

#[cfg(target_os = "macos")]
fn key(create: bool) -> Result<Zeroizing<Vec<u8>>> {
    const ERROR: &str = "Unlock your Mac login keychain to access saved profiles.";
    let entry = keyring::Entry::new("com.accountswitch.protection", "profile-key-v1")
        .map_err(|_| anyhow::anyhow!(ERROR))?;
    let key = match entry.get_secret() {
        Ok(k) => Zeroizing::new(k),
        Err(keyring::Error::NoEntry) if create => {
            let mut random = Zeroizing::new(vec![0; 32]);
            OsRng
                .try_fill_bytes(&mut random)
                .map_err(|_| anyhow::anyhow!("Could not initialize Keychain protection."))?;
            entry
                .set_secret(&random)
                .map_err(|_| anyhow::anyhow!(ERROR))?;
            let stored = Zeroizing::new(entry.get_secret().map_err(|_| anyhow::anyhow!(ERROR))?);
            ensure!(stored == random, "Keychain entry changed unexpectedly.");
            stored
        }
        _ => bail!(ERROR),
    };
    ensure!(key.len() == 32, "Invalid Account Switcher Keychain entry.");
    Ok(key)
}

#[cfg(target_os = "macos")]
pub(super) fn transform(data: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    crypt(&key(encrypt)?, data, encrypt)
}

fn crypt(key: &[u8], bytes: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    ensure!(
        !bytes.is_empty() && bytes.len() <= 4 * 1024 * 1024,
        "Invalid protected record size."
    );
    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|_| anyhow::anyhow!("Invalid protection key."))?;
    if encrypt {
        let mut header = [0u8; HEADER];
        header[..8].copy_from_slice(MAGIC);
        OsRng
            .try_fill_bytes(&mut header[8..])
            .map_err(|_| anyhow::anyhow!("Could not protect the saved profile."))?;
        let mut data = Zeroizing::new(bytes.to_vec());
        cipher
            .encrypt_in_place(XNonce::from_slice(&header[8..]), &header, &mut *data)
            .map_err(|_| anyhow::anyhow!("Could not protect the saved profile."))?;
        Ok(Zeroizing::new([header.as_slice(), &data].concat()))
    } else {
        if !bytes.starts_with(MAGIC) || bytes.len() <= HEADER + 16 {
            bail!("Invalid protected record.")
        }
        let (header, ciphertext) = bytes.split_at(HEADER);
        let mut data = Zeroizing::new(ciphertext.to_vec());
        cipher
            .decrypt_in_place(XNonce::from_slice(&header[8..]), header, &mut *data)
            .map_err(|_| {
                anyhow::anyhow!("Cannot open the protected profile with this Mac Keychain.")
            })?;
        Ok(data)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_envelope_round_trip_does_not_use_a_real_keychain() {
        let k = [2u8; 32];
        let a = crypt(&k, b"fictional mac login", true).unwrap();
        let b = crypt(&k, b"fictional mac login", true).unwrap();
        assert_ne!(a, b);
        assert_eq!(&**crypt(&k, &a, false).unwrap(), b"fictional mac login");
        assert!(crypt(&[3; 32], &a, false).is_err());
        assert!(crypt(&k, &a[..HEADER], false).is_err());
    }
}
