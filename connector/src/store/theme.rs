//! Only edit the two supported appearance entries. Never retain a whole copy
//! of config.toml, which may contain unrelated private provider configuration.
use super::*;
use toml_edit::{DocumentMut, InlineTable, Item, Value as Tv};
use zeroize::Zeroizing;

const KEYS: [&str; 2] = ["appearanceLightChromeTheme", "appearanceDarkChromeTheme"];
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    // Two small, theme-only TOML documents. A pending journal covers either
    // side of an interrupted atomic config replacement.
    original: String,
    last: String,
    next: String,
    created: bool,
}

fn read_text(path: &Path, limit: u64) -> Result<Zeroizing<String>> {
    platform::reject_links(path)?;
    if !path.try_exists()? {
        return Ok(Zeroizing::new(String::new()));
    }
    ensure!(
        path.is_file() && path.metadata()?.len() <= limit,
        "Check the size of the Codex settings."
    );
    Ok(Zeroizing::new(fs::read_to_string(path)?))
}
fn subset(doc: &DocumentMut) -> String {
    let mut themes = DocumentMut::new();
    for key in KEYS {
        if let Some(value) = doc.get(key) {
            themes[key] = value.clone()
        }
    }
    themes.to_string()
}
fn matches(a: &str, b: &str) -> Result<bool> {
    let left = toml::from_str::<toml::Table>(a)?;
    let right = toml::from_str::<toml::Table>(b)?;
    ensure!(
        right.keys().all(|k| KEYS.contains(&k.as_str())),
        "Unexpected saved theme entries."
    );
    Ok(left == right)
}
fn blend(color: &str, base: u8, weight: u16) -> Result<String> {
    ensure!(super::visual::valid_color(color), "Invalid accent color.");
    let mut out = "#".to_owned();
    for i in [1, 3, 5] {
        let v = u16::from(u8::from_str_radix(&color[i..i + 2], 16)?);
        out.push_str(&format!(
            "{:02x}",
            (v * weight + u16::from(base) * (100 - weight)) / 100
        ));
    }
    Ok(out)
}
fn paint(doc: &mut DocumentMut, accent: &str) -> Result<()> {
    for (i, key) in KEYS.iter().enumerate() {
        let dark = i == 1;
        let accent = blend(
            accent,
            if dark { 255 } else { 0 },
            if dark { 74 } else { 81 },
        )?;
        let surface = blend(
            &accent,
            if dark { 17 } else { 255 },
            if dark { 8 } else { 5 },
        )?;
        if !doc.contains_key(key) {
            let mut theme = InlineTable::new();
            theme.insert("contrast", Tv::from(if dark { 60 } else { 45 }));
            theme.insert("opaqueWindows", Tv::from(true));
            // App accepts full font names. TOML has no null, retain explicit
            // fonts for a new theme and preserve user-supplied fields on edits.
            let mut fonts = InlineTable::new();
            fonts.insert(
                "ui",
                Tv::from(if cfg!(windows) {
                    "Segoe UI"
                } else {
                    "Helvetica Neue"
                }),
            );
            fonts.insert(
                "code",
                Tv::from(if cfg!(windows) { "Consolas" } else { "Menlo" }),
            );
            theme.insert("fonts", Tv::InlineTable(fonts));
            let mut semantic = InlineTable::new();
            for (k, v) in [
                ("diffAdded", if dark { "#6ee7a1" } else { "#137340" }),
                ("diffRemoved", if dark { "#ff9393" } else { "#b42234" }),
                ("skill", if dark { "#bcadff" } else { "#6545bf" }),
            ] {
                semantic.insert(k, Tv::from(v));
            }
            theme.insert("semanticColors", Tv::InlineTable(semantic));
            doc[key] = Item::Value(Tv::InlineTable(theme));
        }
        let table = doc
            .get_mut(key)
            .and_then(Item::as_table_like_mut)
            .context("Unsupported theme format. Your Codex theme was left alone.")?;
        for (field, value) in [
            ("accent", accent.as_str()),
            ("accentSource", "custom"),
            ("surface", surface.as_str()),
            ("ink", if dark { "#f4f4f5" } else { "#1b1c20" }),
        ] {
            table.insert(field, toml_edit::value(value));
        }
    }
    Ok(())
}
impl Store {
    pub(super) fn apply_theme(&self, color: Option<&str>) -> Result<()> {
        let marker = self.root.join("theme-journal.json");
        platform::reject_links(&marker)?;
        if color.is_none() && !marker.try_exists()? {
            return Ok(());
        }
        let file = self.active.join("config.toml");
        let raw = read_text(&file, 4 * 1024 * 1024)?;
        let bom = if raw.starts_with('\u{feff}') {
            "\u{feff}"
        } else {
            ""
        };
        let mut doc = raw.trim_start_matches('\u{feff}').parse::<DocumentMut>()?;
        let current = subset(&doc);
        ensure!(current.len() < 32000, "Unexpected Codex theme size.");
        let mut log = if marker.try_exists()? {
            let prev: Journal = serde_json::from_str(&read_text(&marker, 256 * 1024)?)?;
            if !matches(&current, &prev.last)? && !matches(&current, &prev.next)? {
                // The user edited their own theme. Retain that choice instead
                // of replacing a changed value with a stale original.
                fs::remove_file(&marker)?;
                bail!("Your Codex theme changed independently. We kept your change.");
            }
            prev
        } else {
            Journal {
                original: current.clone(),
                last: current.clone(),
                next: current.clone(),
                created: !file.try_exists()?,
            }
        };
        let orig = log.original.parse::<DocumentMut>()?;
        ensure!(
            orig.iter().all(|(k, _)| KEYS.contains(&k)),
            "Unexpected theme journal."
        );
        for key in KEYS {
            if let Some(v) = orig.get(key) {
                doc[key] = v.clone()
            } else {
                doc.remove(key);
            }
        }
        if let Some(c) = color {
            paint(&mut doc, c)?
        }
        let next = Zeroizing::new(format!("{bom}{doc}"));
        let _: toml::Table = toml::from_str(next.trim_start_matches('\u{feff}'))?;
        log.last = current;
        log.next = subset(&doc);
        platform::atomic_write(&marker, &serde_json::to_vec(&log)?)?;
        ensure!(
            read_text(&file, 4 * 1024 * 1024)?.as_str() == raw.as_str(),
            "Your Codex settings changed while switching. The theme was left alone."
        );
        if color.is_none() && log.created && next.trim().is_empty() {
            if file.try_exists()? {
                fs::remove_file(&file)?;
            }
        } else if next != raw {
            platform::atomic_write(&file, next.as_bytes())?;
        }
        if color.is_none() {
            fs::remove_file(&marker)?;
        } else {
            log.last = log.next.clone();
            platform::atomic_write(&marker, &serde_json::to_vec(&log)?)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colors_round_trip_and_preserve_manual_edits() -> Result<()> {
        let tmp = crate::codex::tempdir()?;
        let store = Store {
            root: tmp.path().join("db"),
            active: tmp.path().join("codex"),
        };
        platform::private_dir(&store.active)?;
        let file = store.active.join("config.toml");
        let old = "\u{feff}# local note\nmodel = 'sample'\nappearanceTheme = 'system'\n[appearanceDarkChromeTheme]\naccent='#abc123'\ncontrast=52\n[projects.sample]\ntrust_level='trusted'\n";
        fs::write(&file, old)?;
        store.apply_theme(Some("#1566cc"))?;
        let tint = fs::read_to_string(&file)?;
        assert!(tint.contains("accentSource") && tint.contains("# local note"));
        assert!(
            !fs::read_to_string(store.root.join("theme-journal.json"))?.contains("trust_level")
        );
        store.apply_theme(Some("#991114"))?;
        store.apply_theme(None)?;
        let restored = fs::read_to_string(&file)?;
        assert!(restored.starts_with('\u{feff}'));
        assert_eq!(
            toml::from_str::<toml::Table>(&restored[3..])?,
            toml::from_str::<toml::Table>(&old[3..])?
        );
        store.apply_theme(Some("#2468ff"))?;
        fs::write(&file, "appearanceTheme = 'light'\n")?;
        assert!(store.apply_theme(None).is_err());
        assert_eq!(fs::read_to_string(&file)?, "appearanceTheme = 'light'\n");
        Ok(())
    }
    #[test]
    fn no_theme_writes_by_default() -> Result<()> {
        let tmp = crate::codex::tempdir()?;
        let store = Store {
            root: tmp.path().join("db"),
            active: tmp.path().join("new"),
        };
        store.apply_theme(None)?;
        assert!(!store.active.exists());
        assert!(store.apply_theme(Some("not-a-color")).is_err());
        store.apply_theme(Some("#123456"))?;
        assert!(store.active.join("config.toml").exists());
        store.apply_theme(None)?;
        assert!(!store.active.join("config.toml").exists());
        Ok(())
    }
}
