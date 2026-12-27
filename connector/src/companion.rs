use crate::store::Store;
use anyhow::Result;
#[cfg(windows)]
mod windows;
pub fn request(db: &Store, action: &str) -> Result<()> {
    #[cfg(windows)]
    {
        windows::control(db, action)
    }
    #[cfg(not(windows))]
    {
        let _ = (db, action);
        anyhow::bail!("The desktop companion requires Windows.")
    }
}
pub fn stop() {
    #[cfg(windows)]
    windows::stop();
}
#[cfg(windows)]
pub(crate) use windows::preview;
