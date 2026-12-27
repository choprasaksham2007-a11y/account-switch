use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use jpeg_decoder::{Decoder, PixelFormat};

pub fn valid_color(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Scene {
    Summit,
    Tide,
    Dune,
    Grove,
    Aurora,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Style {
    pub(super) label: String,
    pub(super) folder: String,
    pub(super) accent: String,
    pub(super) slot: u8,
    pub(super) overlay: bool,
    pub(super) intensity: u8,
    pub(super) match_theme: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    preset: Option<Scene>,
    has_avatar: bool,
    has_wallpaper: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            label: String::new(),
            folder: String::new(),
            accent: "#2457ED".into(),
            slot: 0,
            overlay: false,
            intensity: 8,
            match_theme: false,
            preset: None,
            has_avatar: false,
            has_wallpaper: false,
        }
    }
}
impl Style {
    pub(super) fn check(&self, provider: Provider) -> Result<()> {
        ensure!(
            self.label.chars().count() <= 40
                && self.folder.chars().count() <= 28
                && !self
                    .label
                    .chars()
                    .chain(self.folder.chars())
                    .any(|c| c.is_control()
                        || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')),
            "Choose a shorter one-line name and folder."
        );
        ensure!(
            self.slot <= 3 && valid_color(&self.accent) && self.intensity <= 50,
            "Invalid profile style."
        );
        ensure!(
            provider == Provider::Codex || (!self.overlay && !self.match_theme && self.slot == 0),
            "Desktop appearance and shortcuts are for Codex profiles."
        );
        ensure!(
            (!self.overlay && self.preset.is_none()) || self.has_wallpaper,
            "Add an image before turning on the overlay."
        );
        Ok(())
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Photos {
    avatar: Option<String>,
    wallpaper: Option<String>,
}

pub(crate) fn jpeg(data: &str, avatar: bool) -> Result<(u16, u16, Vec<u8>)> {
    ensure!(
        data.len() <= if avatar { 42000 } else { 600000 },
        "Image too large. Try a smaller image."
    );
    let encoded = data
        .strip_prefix("data:image/jpeg;base64,")
        .context("Only local JPEG images are accepted.")?;
    let bytes = STANDARD
        .decode(encoded)
        .context("Invalid image encoding.")?;
    ensure!(
        bytes.starts_with(&[0xff, 0xd8]) && bytes.ends_with(&[0xff, 0xd9]),
        "Invalid JPEG image."
    );
    let mut decoder = Decoder::new(bytes.as_slice());
    decoder.set_max_decoding_buffer_size(1600 * 1000 * 3);
    decoder.read_info().context("Could not read this image.")?;
    let info = decoder.info().context("Missing JPEG dimensions.")?;
    let (w, h) = (info.width, info.height);
    let fits = if avatar {
        w <= 192 && h <= 192
    } else {
        w <= 1600 && h <= 1000
    };
    ensure!(
        w > 0 && h > 0 && fits && info.pixel_format == PixelFormat::RGB24,
        "Resize the image and try again."
    );
    let pixels = decoder.decode().context("Could not decode this JPEG.")?;
    ensure!(
        pixels.len() == w as usize * h as usize * 3,
        "Invalid image size."
    );
    Ok((w, h, pixels))
}
fn path(dir: &Path) -> PathBuf {
    dir.join("photos.json")
}
fn read(dir: &Path) -> Result<Photos> {
    let p = path(dir);
    platform::reject_links(&p)?;
    if !p.try_exists()? {
        return Ok(Photos::default());
    }
    ensure!(
        p.is_file() && p.metadata()?.len() <= 643000,
        "Check the local photos."
    );
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
impl Store {
    pub(super) fn copy_photos(&self, a: &Account, to: &Path) -> Result<()> {
        if a.style.has_avatar || a.style.has_wallpaper {
            platform::atomic_write(&path(to), &serde_json::to_vec(&read(&self.home(a.id))?)?)?;
        }
        Ok(())
    }
    pub(super) fn style(
        &self,
        db: &mut Index,
        id: Uuid,
        mut style: Style,
        avatar: Option<String>,
        wallpaper: Option<String>,
    ) -> Result<Value> {
        let i = db.pos(id)?;
        ensure!(
            style.slot == 0
                || !db
                    .accounts
                    .iter()
                    .any(|a| a.id != id && a.style.slot == style.slot),
            "That keyboard shortcut is already assigned."
        );
        style.label = style.label.trim().to_owned();
        style.folder = style.folder.trim().to_owned();
        let dir = self.home(id);
        let mut photos = read(&dir)?;
        let updated = avatar.is_some() || wallpaper.is_some();
        let old = serde_json::to_vec(&photos)?;
        for (target, input, is_avatar) in [
            (&mut photos.avatar, avatar, true),
            (&mut photos.wallpaper, wallpaper, false),
        ] {
            if let Some(data) = input {
                *target = if data.is_empty() {
                    None
                } else {
                    jpeg(&data, is_avatar)?;
                    Some(data)
                };
            }
        }
        style.has_avatar = photos.avatar.is_some();
        style.has_wallpaper = photos.wallpaper.is_some();
        style.check(db.accounts[i].provider)?;
        if style.intensity == 0 {
            style.overlay = false;
        }
        if style.overlay {
            ensure!(cfg!(windows), "The image overlay requires Windows.")
        }
        db.accounts[i].style = style;
        db.validate()?;
        if updated {
            platform::atomic_write(&path(&dir), &serde_json::to_vec(&photos)?)?;
        }
        if let Err(e) = self.save(db) {
            if updated {
                platform::atomic_write(&path(&dir), &old)?;
            }
            return Err(e);
        }
        Ok(db.view())
    }
    pub(super) fn asset(&self, db: &Index, id: Uuid, kind: &str) -> Result<Value> {
        db.pos(id)?;
        let photos = read(&self.home(id))?;
        let (data, avatar) = match kind {
            "avatar" => (photos.avatar, true),
            "wallpaper" => (photos.wallpaper, false),
            _ => bail!("Unknown image type."),
        };
        if let Some(ref text) = data {
            jpeg(text, avatar)?;
        }
        Ok(json!({"asset":data}))
    }
    #[cfg(windows)]
    pub fn wallpaper(&self, id: Uuid) -> Result<Option<(u16, u16, Vec<u8>)>> {
        let db = self.read()?;
        if db.security.locked() || db.settings.privacy {
            return Ok(None);
        }
        let a = &db.accounts[db.pos(id)?];
        if a.active
            && a.provider == Provider::Codex
            && a.style.overlay
            && a.style.intensity > 0
            && codex::identity(&self.active)?["key"] == a.key
        {
            return read(&self.home(id))?
                .wallpaper
                .map(|s| jpeg(&s, false))
                .transpose();
        }
        Ok(None)
    }
    pub(super) fn project(&self, db: &mut Index, id: Uuid, action: &str) -> Result<()> {
        let i = db.pos(id)?;
        ensure!(
            db.accounts[i].provider == Provider::Codex,
            "Select a Codex account."
        );
        match action {
            "clear" => db.accounts[i].project = None,
            "choose" => {
                if let Some(path) = platform::pick_folder()? {
                    ensure!(
                        path.is_absolute() && path.is_dir() && !path.starts_with(&self.root),
                        "Choose a local project folder."
                    );
                    platform::reject_links(&path)?;
                    db.accounts[i].project = Some(path);
                }
            }
            _ => bail!("Unknown project action."),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuse_invalid_images_and_settings() {
        for intensity in [0, 1, 9, 18, 19, 25, 49, 50, 51, 100, 255] {
            let s = Style {
                intensity,
                overlay: true,
                has_wallpaper: true,
                ..Style::default()
            };
            assert_eq!(s.check(Provider::Codex).is_ok(), intensity <= 50);
        }
        assert!(!valid_color("#00000Ã©"));
        assert!(!valid_color("url(x)"));
        for name in ["summit", "tide", "dune", "grove", "aurora"] {
            let preset: Style =
                serde_json::from_value(json!({"preset":name,"hasWallpaper":true})).unwrap();
            assert!(preset.check(Provider::Codex).is_ok());
            assert_eq!(serde_json::to_value(preset).unwrap()["preset"], name);
        }
        assert!(serde_json::from_value::<Style>(json!({"preset":"file:///not-a-scene"})).is_err());
        for bad in [
            "https://invalid.local/a.jpg",
            "data:image/svg+xml;base64,QUJD",
            "data:image/jpeg;base64,/9j/2Q==",
        ] {
            assert!(jpeg(bad, false).is_err())
        }
        assert!(
            Style {
                overlay: true,
                ..Style::default()
            }
            .check(Provider::Codex)
            .is_err()
        );
        assert!(
            Style {
                slot: 1,
                ..Style::default()
            }
            .check(Provider::Antigravity)
            .is_err()
        );
    }
}
