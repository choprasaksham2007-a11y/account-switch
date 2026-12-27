//! Keep the notification area icon meaningful without exposing a name in an
//! alert. Low-usage alerts require two samples of the same account and period.
use super::*;
use serde_json::Value;
use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_INFO, NIIF_NOSOUND};

pub(super) static CAN_HIDE: AtomicBool = AtomicBool::new(false);
thread_local! {
    static LANGUAGE:Cell<usize>=const{Cell::new(0)};
    static RESTORE:Cell<u32>=const{Cell::new(0)};
    static LOST:Cell<bool>=const{Cell::new(false)};
}
fn language(code: &str) -> usize {
    let mut buf = [0u16; 85];
    let system = if code == "system" {
        unsafe {
            windows_sys::Win32::Globalization::GetUserDefaultLocaleName(buf.as_mut_ptr(), 85)
        };
        String::from_utf16_lossy(&buf[..2])
    } else {
        code.to_owned()
    };
    match system.split('-').next() {
        Some("hi") => 1,
        Some("es") => 2,
        Some("it") => 3,
        Some("zh") => 4,
        _ => 0,
    }
}
pub(super) fn text(id: usize) -> &'static str {
    let rows = [
        [
            "Account Switcher",
            "Account Switcher",
            "Account Switcher",
            "Account Switcher",
            "Account Switcher",
        ],
        [
            "Refresh usage",
            "उपयोग जाँचें",
            "Actualizar uso",
            "Aggiorna utilizzo",
            "刷新用量",
        ],
        [
            "Resume wallpaper",
            "वॉलपेपर फिर दिखाएँ",
            "Reanudar fondo",
            "Riprendi sfondo",
            "恢复壁纸",
        ],
        [
            "Pause wallpaper",
            "वॉलपेपर रोकें",
            "Pausar fondo",
            "Sospendi sfondo",
            "暂停壁纸",
        ],
        [
            "Show usage widget",
            "विजेट दिखाएँ",
            "Mostrar widget",
            "Mostra widget",
            "显示用量小组件",
        ],
        [
            "Hide usage widget",
            "विजेट छिपाएँ",
            "Ocultar widget",
            "Nascondi widget",
            "隐藏用量小组件",
        ],
        [
            "Lock profiles",
            "प्रोफ़ाइल लॉक करें",
            "Bloquear perfiles",
            "Blocca profili",
            "锁定配置",
        ],
        [
            "Stop until next launch",
            "अगली बार तक रोकें",
            "Detener hasta reiniciar",
            "Ferma fino al riavvio",
            "暂停至下次启动",
        ],
        [
            "Find pointer",
            "कर्सर खोजें",
            "Localizar puntero",
            "Trova puntatore",
            "查找指针",
        ],
        [
            "Quit Account Switcher",
            "Account Switcher बंद करें",
            "Salir de Account Switcher",
            "Esci da Account Switcher",
            "退出 Account Switcher",
        ],
        [
            "Usage remaining",
            "शेष उपयोग",
            "Uso restante",
            "Utilizzo residuo",
            "剩余用量",
        ],
    ];
    rows[id][LANGUAGE.get()]
}
pub(super) fn restarted(message: u32) -> bool {
    if message != 0 && message == RESTORE.get() {
        LOST.set(true);
        CAN_HIDE.store(false, Ordering::Release);
        return true;
    }
    false
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Reading {
    id: Uuid,
    period: &'static str,
    n: u8,
    low: u8,
}
fn reading(state: &Value) -> Option<Reading> {
    if state["locked"] == true {
        return None;
    }
    let settings = &state["settings"];
    let rows = state["accounts"].as_array()?;
    for provider in ["codex", "antigravity"] {
        let Some(row) = rows
            .iter()
            .find(|a| a["active"] == true && a["provider"] == provider && a["error"].is_null())
        else {
            continue;
        };
        let primary = if settings["window"] == "five" {
            "five"
        } else {
            "weekly"
        };
        for key in [primary, "weekly", "five", "thirty"] {
            let Some(x) = row["usage"][key]
                .as_f64()
                .filter(|v| (0.0..=100.).contains(v))
            else {
                continue;
            };
            let low = if settings["monitor"] == true {
                settings["low"].as_u64()?.min(99) as u8
            } else {
                0
            };
            return Some(Reading {
                id: Uuid::parse_str(row["id"].as_str()?).ok()?,
                period: key,
                n: x.round() as u8,
                low,
            });
        }
    }
    None
}
fn crossing(old: Option<Reading>, new: Reading) -> bool {
    old.is_some_and(|prev| {
        prev.id == new.id
            && prev.period == new.period
            && prev.low == new.low
            && new.low > 0
            && prev.n > new.low
            && new.n <= new.low
    })
}

// Pixel-aligned numerals stay legible even in a 16 px taskbar. Each glyph
// has a one-pixel gap. Three digits fit without cropping the value 100.
const DIGITS: [[u8; 7]; 10] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [30, 1, 1, 14, 1, 1, 30],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 16, 30, 1, 1, 30],
    [14, 16, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 1, 14],
];
fn bitmap(n: u8, warning: bool) -> Vec<u32> {
    let mut px = vec![
        if warning {
            0xffa93126u32
        } else {
            0xff09594du32
        };
        32 * 32
    ];
    let digits = n.to_string();
    let mut x = if n == 100 {
        1
    } else {
        (32 - (digits.len() * 12 - 2)) / 2
    };
    for (index, d) in digits.bytes().enumerate() {
        let skinny = n == 100 && index == 0;
        for (y, bits) in DIGITS[(d - b'0') as usize].iter().enumerate() {
            for i in 0..5 {
                if bits & (16 >> i) == 0 {
                    continue;
                }
                let offset = if skinny { i - 1 } else { i };
                for dx in 0..2 {
                    for dy in 0..3 {
                        px[(5 + y * 3 + dy) * 32 + x + offset * 2 + dx] = 0xffffffff;
                    }
                }
            }
        }
        x += if skinny { 8 } else { 12 };
    }
    px
}
fn number_icon(n: u8, warning: bool) -> Option<HICON> {
    let pixels = bitmap(n, warning);
    let blank = [0u8; 128];
    unsafe {
        let color = CreateBitmap(32, 32, 1, 32, pixels.as_ptr().cast());
        let mask = CreateBitmap(32, 32, 1, 1, blank.as_ptr().cast());
        let result = if !color.is_null() && !mask.is_null() {
            let icon = CreateIconIndirect(&ICONINFO {
                fIcon: 1,
                hbmMask: mask,
                hbmColor: color,
                ..Default::default()
            });
            (!icon.is_null()).then_some(icon)
        } else {
            None
        };
        if !color.is_null() {
            DeleteObject(color);
        }
        if !mask.is_null() {
            DeleteObject(mask);
        }
        result
    }
}
fn copy_label(dest: &mut [u16], text: &str) {
    dest.fill(0);
    let mut i = 0;
    for c in text.chars() {
        let count = c.len_utf16();
        if i + count >= dest.len() {
            break;
        }
        c.encode_utf16(&mut dest[i..i + count]);
        i += count;
    }
}

pub(super) struct Tray {
    icon: NOTIFYICONDATAW,
    normal: HICON,
    number: Option<(u8, bool)>,
    last: Option<Reading>,
    present: bool,
}
impl Tray {
    pub(super) fn new(anchor: HWND) -> Self {
        let mut normal = unsafe {
            LoadIconW(
                GetModuleHandleW(null()),
                std::ptr::without_provenance::<u16>(1),
            )
        };
        if normal.is_null() {
            normal = unsafe { LoadIconW(null_mut(), IDI_APPLICATION) }
        }
        RESTORE.set(unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) });
        let icon = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: anchor,
            hIcon: normal,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            ..Default::default()
        };
        Self {
            icon,
            normal,
            number: None,
            last: None,
            present: false,
        }
    }
    fn update_icon(&mut self, next: Option<(u8, bool)>) {
        if self.number == next {
            return;
        }
        let image = next.and_then(|(n, warning)| number_icon(n, warning));
        if self.number.is_some() {
            unsafe {
                DestroyIcon(self.icon.hIcon);
            }
        }
        self.number = next.filter(|_| image.is_some());
        self.icon.hIcon = image.unwrap_or(self.normal);
    }
    pub(super) fn update(&mut self, state: &Value, tip: &str) {
        let settings = &state["settings"];
        LANGUAGE.set(language(settings["language"].as_str().unwrap_or("system")));
        if settings["tray"] != true {
            self.remove();
            return;
        }
        if LOST.replace(false) {
            self.present = false;
        }
        let sample = reading(state);
        let number = sample
            .filter(|_| settings["badge"] == true)
            .map(|r| (r.n, r.low > 0 && r.n <= r.low));
        let mut label = [0u16; 128];
        copy_label(&mut label, tip);
        // Chrome owns its browser notifications. Avoid a second Windows alert.
        let alarm = sample.filter(|r| cfg!(feature = "desktop") && crossing(self.last, *r));
        self.last = sample;
        if !self.present || self.icon.szTip != label || self.number != number {
            self.update_icon(number);
            self.icon.szTip = label;
            self.present = unsafe {
                Shell_NotifyIconW(if self.present { NIM_MODIFY } else { NIM_ADD }, &self.icon) != 0
            };
        }
        CAN_HIDE.store(
            self.present && settings["hideOnClose"] == true,
            Ordering::Release,
        );
        if let Some(r) = alarm
            && self.present
        {
            let mut notice = self.icon;
            notice.uFlags = NIF_INFO;
            notice.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
            copy_label(
                &mut notice.szInfoTitle,
                "Codex and Antigravity Account Switcher",
            );
            let period = match r.period {
                "five" => "5h",
                "weekly" => "7d",
                _ => "30d",
            };
            copy_label(
                &mut notice.szInfo,
                &format!("{} · {} · {}%", text(10), period, r.n),
            );
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &notice);
            }
        }
    }
    pub(super) fn remove(&mut self) {
        CAN_HIDE.store(false, Ordering::Release);
        self.last = None;
        if self.present {
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &self.icon);
            }
            self.present = false;
        }
        self.update_icon(None);
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        self.remove();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn number_icons_include_zero_and_one_hundred() {
        for value in 0..=100 {
            let image = bitmap(value, false);
            assert_eq!(image.len(), 1024);
            assert!(image.contains(&0xffffffff));
        }
        let icon = number_icon(100, false).unwrap();
        unsafe {
            DestroyIcon(icon);
        }
    }
    #[test]
    fn crossing_requires_matching_window_threshold_and_identity() {
        let id = Uuid::new_v4();
        let mut state = serde_json::json!({"settings":{"window":"five","low":15,"monitor":true},
            "accounts":[{"id":id,"active":true,"provider":"codex","usage":{"weekly":23,"five":17}}]});
        let previous = reading(&state).unwrap();
        assert_eq!(previous.n, 17);
        state["accounts"][0]["usage"]["five"] = 15.into();
        let now = reading(&state).unwrap();
        assert!(crossing(Some(previous), now));
        assert!(!crossing(Some(now), now));
        assert!(!crossing(
            Some(previous),
            Reading {
                id: Uuid::new_v4(),
                ..now
            }
        ));
        assert!(!crossing(Some(previous), Reading { low: 16, ..now }));
        state["accounts"][0]["usage"]["five"] = Value::Null;
        assert_eq!(reading(&state).unwrap().period, "weekly");
        state["accounts"][0]["usage"]["weekly"] = Value::Null;
        state["accounts"].as_array_mut().unwrap().push(serde_json::json!({"id":Uuid::new_v4(),"active":true,"provider":"antigravity","usage":{"weekly":51}}));
        assert_eq!(reading(&state).unwrap().n, 51);
        state["locked"] = true.into();
        assert!(reading(&state).is_none());
    }
}
