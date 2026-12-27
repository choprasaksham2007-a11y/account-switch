//! A companion belongs to a Chrome connection or to the standalone Windows app.
//! The image is drawn only on our own non-activating, input-transparent
//! window. No handles to another process are used for drawing or mutation.
use super::*;
use crate::platform;
mod locator;
mod tracking;
mod tray;
use anyhow::{Context, ensure};
pub(crate) use locator::locate;
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
    path::Path,
    ptr::{null, null_mut},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use tracking::{DesktopTracker, Frame};
use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
            SetThreadDpiAwarenessContext,
        },
        Shell::{
            NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
            Shell_NotifyIconW,
        },
        WindowsAndMessaging::*,
    },
};

static RUNNING: AtomicBool = AtomicBool::new(false);
static THREAD: Mutex<Option<thread::JoinHandle<()>>> = Mutex::new(None);
const TRAY: u32 = WM_APP + 157;
const LAYER: usize = 1;
const WIDGET: usize = 2;
const LOCATOR: usize = 4;
const ANCHOR: usize = 3;
thread_local! {
    static PAINT:RefCell<Surface>=RefCell::new(Surface::default());
    static COMMAND:Cell<u32>=const{Cell::new(0)};
    static PAUSED:Cell<bool>=const{Cell::new(false)};
    static HIDDEN:Cell<bool>=const{Cell::new(false)};
    static LOCKABLE:Cell<bool>=const{Cell::new(false)};
    static WATCHED:Cell<(usize,usize)>=const{Cell::new((0,0))};
    static HAS_IMAGE:Cell<bool>=const{Cell::new(false)};
    static PAINTED:Cell<bool>=const{Cell::new(false)};
    static HAS_WIDGET:Cell<bool>=const{Cell::new(false)};
}
#[derive(Default)]
struct Surface {
    picture: Option<Picture>,
    label: String,
    detail: String,
    limit: Option<u8>,
    accent: u32,
}
struct Picture {
    width: i32,
    height: i32,
    bgra: Vec<u8>,
}
impl Picture {
    fn rgb((w, h, pixels): (u16, u16, Vec<u8>)) -> Option<Self> {
        if w == 0 || h == 0 || pixels.len() != w as usize * h as usize * 3 {
            return None;
        }
        let mut bgra = Vec::with_capacity(w as usize * h as usize * 4);
        for p in pixels.as_chunks::<3>().0 {
            bgra.extend_from_slice(&[p[2], p[1], p[0], 255]);
        }
        Some(Self {
            width: w.into(),
            height: h.into(),
            bgra,
        })
    }
    fn cover(&self, w: i32, h: i32) -> (i32, i32, i32, i32) {
        let scale =
            (f64::from(w) / f64::from(self.width)).max(f64::from(h) / f64::from(self.height));
        let dw = (f64::from(self.width) * scale).ceil() as i32;
        let dh = (f64::from(self.height) * scale).ceil() as i32;
        ((w - dw) / 2, (h - dh) / 2, dw, dh)
    }
    fn draw(&self, dc: HDC, w: i32, h: i32) {
        let bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: self.width,
                biHeight: -self.height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let (x, y, dw, dh) = self.cover(w, h);
        // SAFETY: the top-down DIB is exactly four bytes per source pixel.
        unsafe {
            SetStretchBltMode(dc, HALFTONE);
            SetBrushOrgEx(dc, 0, 0, null_mut());
            let lines = StretchDIBits(
                dc,
                x,
                y,
                dw,
                dh,
                0,
                0,
                self.width,
                self.height,
                self.bgra.as_ptr().cast(),
                &bi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            PAINTED.set(lines != 0 && lines != -1);
        }
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn fill(dc: HDC, r: RECT, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(color);
        if !brush.is_null() {
            FillRect(dc, &r, brush);
            DeleteObject(brush);
        }
    }
}
fn label(dc: HDC, text: &str, r: &mut RECT, color: u32, size: i32, bold: bool) {
    let text = wide(text);
    unsafe {
        let font = CreateFontW(
            -size,
            0,
            0,
            0,
            if bold { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        if font.is_null() {
            return;
        }
        let old = SelectObject(dc, font);
        SetTextColor(dc, color);
        SetBkMode(dc, TRANSPARENT as i32);
        DrawTextW(
            dc,
            text.as_ptr(),
            -1,
            r,
            DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | DT_VCENTER,
        );
        SelectObject(dc, old);
        DeleteObject(font);
    }
}
fn paint_window(hwnd: HWND, kind: usize) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut r = RECT::default();
        if !dc.is_null() && GetClientRect(hwnd, &mut r) != 0 {
            PAINT.with_borrow(|ui| {
                if kind == LAYER {
                    if let Some(img) = &ui.picture {
                        img.draw(dc, r.right, r.bottom);
                    }
                } else if kind == WIDGET {
                    let u = |v: i32| v * r.right / 234;
                    fill(dc, r, 0x00281811);
                    let row = |y, height| RECT {
                        left: u(13),
                        right: r.right - u(12),
                        top: u(y),
                        bottom: u(y + height),
                    };
                    label(dc, &ui.label, &mut row(5, 21), 0xfafafa, u(14), true);
                    label(dc, &ui.detail, &mut row(26, 17), 0xe7dac7, u(12), false);
                    let mut bar = row(50, 4);
                    fill(dc, bar, 0x56483e);
                    if let Some(v) = ui.limit {
                        bar.right = bar.left + (bar.right - bar.left) * i32::from(v) / 100;
                        fill(dc, bar, if v < 15 { 0x7164fe } else { ui.accent });
                    }
                }
            });
        }
        EndPaint(hwnd, &ps);
    }
}
fn menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let items = [
            (1, tray::text(0)),
            (2, tray::text(1)),
            (3, tray::text(if PAUSED.get() { 2 } else { 3 })),
            (4, tray::text(if HIDDEN.get() { 4 } else { 5 })),
            (5, tray::text(6)),
            (7, tray::text(8)),
            (6, tray::text(7)),
            (8, tray::text(9)),
        ];
        for (id, s) in items {
            if (id == 8 && !cfg!(feature = "desktop"))
                || (id == 3 && !HAS_IMAGE.get())
                || (id == 4 && !HAS_WIDGET.get())
                || (id == 5 && !LOCKABLE.get())
            {
                continue;
            }
            AppendMenuW(menu, MF_STRING, id, wide(s).as_ptr());
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
        if cmd != 0 {
            COMMAND.set(cmd as u32);
        }
        PostMessageW(hwnd, WM_NULL, 0, 0);
    }
}
unsafe extern "system" fn window_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: the window class is private and all state is thread-local.
    unsafe {
        let kind = GetWindowLongPtrW(h, GWLP_USERDATA) as usize;
        if kind == ANCHOR && tray::restarted(m) {
            return 0;
        }
        match m {
            WM_PAINT if kind == LOCATOR => {
                locator::paint(h);
                0
            }
            WM_PAINT => {
                paint_window(h, kind);
                0
            }
            WM_ERASEBKGND => 1,
            WM_NCHITTEST if kind == LAYER || kind == LOCATOR => HTTRANSPARENT as LRESULT,
            WM_NCHITTEST if kind == WIDGET => HTCAPTION as LRESULT,
            WM_MOUSEACTIVATE if kind == LAYER || kind == LOCATOR => MA_NOACTIVATE as LRESULT,
            WM_NCRBUTTONUP | WM_CONTEXTMENU if kind == WIDGET => {
                menu(h);
                0
            }
            WM_NCLBUTTONDBLCLK if kind == WIDGET => {
                COMMAND.set(1);
                0
            }
            WM_CLOSE => {
                if kind == WIDGET {
                    HIDDEN.set(true);
                } else {
                    PAUSED.set(true);
                }
                0
            }
            TRAY => {
                match l as u32 {
                    WM_LBUTTONUP => COMMAND.set(1),
                    WM_RBUTTONUP => menu(h),
                    _ => {}
                }
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
// Out-of-process foreground notifications reach our own message pump.
// No screen contents, keystrokes, window titles or other apps' data are read.
// Never change another application's window, owner or input queue.
struct ForegroundGuard(HWINEVENTHOOK);
impl ForegroundGuard {
    fn new() -> Option<Self> {
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                null_mut(),
                Some(focus_changed),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if hook.is_null() {
            None
        } else {
            Some(Self(hook))
        }
    }
}
impl Drop for ForegroundGuard {
    fn drop(&mut self) {
        WATCHED.set((0, 0));
        unsafe {
            UnhookWinEvent(self.0);
        }
    }
}
unsafe extern "system" fn focus_changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let (own, target) = WATCHED.get();
    let foreground = unsafe { GetForegroundWindow() };
    if own != 0
        && foreground as usize != target
        && (foreground.is_null()
            || !tracking::eligible(target as HWND)
            || !tracking::adjacent(own as HWND, target as HWND))
    {
        // Never leave a promoted window over another app. The main loop
        // restores it at the verified background position on its next tick.
        hide_picture(own as HWND);
    }
}
fn hide_picture(own: HWND) {
    WATCHED.set((0, 0));
    park_picture(own);
}

// Hide and lower our own surface in one operation. A successful call alone
// does not prove the topmost bit cleared when other windows are moving.
// Recheck the result before a passive placement can make it visible again.
fn park_picture(own: HWND) -> bool {
    unsafe {
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
        let raised = || GetWindowLongPtrW(own, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
        if raised() {
            SetWindowPos(own, HWND_BOTTOM, 0, 0, 0, 0, flags | SWP_HIDEWINDOW);
        }
        if IsWindowVisible(own) != 0 {
            ShowWindow(own, SW_HIDE);
        }
        if raised() {
            SetWindowPos(own, HWND_NOTOPMOST, 0, 0, 0, 0, flags);
        }
        IsWindow(own) != 0 && IsWindowVisible(own) == 0 && !raised()
    }
}
fn raise_picture(own: HWND, target: usize) -> bool {
    unsafe {
        if target == 0 || GetForegroundWindow() as usize != target {
            return false;
        }
        let moved = SetWindowPos(
            own,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        ) != 0;
        moved && GetForegroundWindow() as usize == target && !behind_target(own, target)
    }
}
struct Window(HWND);
impl Window {
    fn new(kind: usize, cls: &[u16]) -> Result<Self> {
        let ex = WS_EX_TOOLWINDOW
            | match kind {
                LAYER | LOCATOR => WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED,
                WIDGET => WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                _ => 0,
            };
        let win = unsafe {
            CreateWindowExW(
                ex,
                cls.as_ptr(),
                wide("Codex and Antigravity Account Switcher").as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        ensure!(!win.is_null(), "Windows could not create the companion.");
        unsafe {
            SetWindowLongPtrW(win, GWLP_USERDATA, kind as isize);
        }
        Ok(Self(win))
    }
    fn hide(&self) {
        if WATCHED.get().0 == self.0 as usize {
            hide_picture(self.0);
            return;
        }
        unsafe {
            if IsWindowVisible(self.0) != 0 {
                ShowWindow(self.0, SW_HIDE);
            }
        }
    }
    fn redraw(&self) {
        unsafe {
            InvalidateRect(self.0, null(), 0);
            UpdateWindow(self.0);
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
fn register_class() -> Result<Vec<u16>> {
    let cls = wide("AccountSwitch.PrivateSurface.2");
    unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
            hInstance: GetModuleHandleW(null()),
            lpszClassName: cls.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        let registered = RegisterClassW(&wc);
        ensure!(
            registered != 0 || std::io::Error::last_os_error().raw_os_error() == Some(1410),
            "Could not register a private overlay window."
        );
    }
    Ok(cls)
}
use tray::Tray;
#[cfg(feature = "desktop")]
pub(crate) fn can_hide() -> bool {
    tray::CAN_HIDE.load(Ordering::Acquire)
}

type Stamp = Option<(u64, SystemTime)>;
fn stamp(p: &Path) -> Stamp {
    let data = p.metadata().ok()?;
    Some((data.len(), data.modified().ok()?))
}
// Windows can raise an already-focused window on click without moving it.
// Only repair the order when the verified target itself covers our image.
// The bound prevents loops if another process rearranges its windows.
fn behind_target(layer: HWND, target: usize) -> bool {
    if unsafe { GetWindow(target as HWND, GW_HWNDPREV) } == layer {
        return false;
    }
    let mut w = layer;
    for _ in 0..24 {
        w = unsafe { GetWindow(w, GW_HWNDPREV) };
        if w.is_null() {
            return false;
        }
        if w as usize == target {
            return true;
        }
    }
    false
}
fn layer_alpha(percentage: u64) -> u8 {
    ((percentage.min(50) * 255 + 50) / 100) as u8
}
fn rgb_color(hex: &str) -> u32 {
    let raw = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x64acef);
    (raw & 255) << 16 | (raw & 0xff00) | (raw >> 16) & 255
}
#[derive(Default)]
struct Status {
    image: Option<(Uuid, Stamp, Stamp)>,
    alpha: u8,
    widget: bool,
    initial_position: bool,
    tracker: DesktopTracker,
    foreground_only: bool,
    had_focus: bool,
    watch: Option<ForegroundGuard>,
    prev_bounds: Option<Frame>,
    offscreen_test: bool,
    saw_eligible: bool,
    saw_layer: bool,
}
impl Status {
    fn clear(&mut self, layer: &Window, widget: &Window) {
        self.image = None;
        self.prev_bounds = None;
        self.widget = false;
        HAS_IMAGE.set(false);
        HAS_WIDGET.set(false);
        PAINT.with_borrow_mut(|ui| *ui = Surface::default());
        layer.hide();
        widget.hide();
        HAS_WIDGET.set(false);
    }
    fn update(
        &mut self,
        store: &Store,
        layer: &Window,
        widget: &Window,
        tray: &mut Tray,
    ) -> Result<()> {
        let state = store.state()?;
        if state["locked"] == true {
            self.clear(layer, widget);
            tray.update(&state, "Account Switcher");
            return Ok(());
        }
        let settings = &state["settings"];
        LOCKABLE.set(state["security"]["pin"] == true);
        let active = state["accounts"].as_array().and_then(|a| {
            a.iter()
                .find(|r| r["provider"] == "codex" && r["active"] == true)
                .or_else(|| a.iter().find(|r| r["active"] == true))
        });
        let Some(row) = active else {
            self.clear(layer, widget);
            tray.update(&state, "Account Switcher");
            return Ok(());
        };
        let id = Uuid::parse_str(row["id"].as_str().context("Missing profile.")?)?;
        let style = &row["style"];
        let fallback = if row["provider"] == "codex" {
            "Codex"
        } else {
            "Antigravity"
        };
        let label = if settings["privacy"] == true {
            fallback
        } else {
            style["label"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or(fallback)
        };
        let usage = &row["usage"];
        let mut limit = None;
        let mut info = vec![];
        if row["error"].is_null() {
            for (k, t) in [("five", "5h"), ("weekly", "7d"), ("thirty", "30d")] {
                if let Some(value) = usage[k].as_f64() {
                    let n = value.round().clamp(0., 100.) as u8;
                    limit = Some(limit.map_or(n, |old: u8| old.min(n)));
                    info.push(format!("{t}  {n}%"));
                }
            }
        }
        let detail = if info.is_empty() {
            "Refresh usage in Account Switcher".to_owned()
        } else {
            info.join("    ·    ")
        };
        let accent = rgb_color(style["accent"].as_str().unwrap_or("#2457ED"));
        let changed = PAINT.with_borrow_mut(|ui| {
            let changed = ui.label != label || ui.detail != detail || ui.accent != accent;
            ui.label = label.to_owned();
            ui.detail = detail.clone();
            ui.limit = limit;
            ui.accent = accent;
            changed
        });
        tray.update(&state, &format!("Account Switcher · {label} · {detail}"));
        self.widget = settings["widget"] == true;
        HAS_WIDGET.set(self.widget);
        if changed && self.widget {
            widget.redraw();
        }
        let content = store
            .root
            .join("profiles")
            .join(id.to_string())
            .join("photos.json");
        let next =
            (style["overlay"] == true && style["intensity"] != 0 && settings["privacy"] != true)
                .then(|| (id, stamp(&content), stamp(&store.active.join("auth.json"))));
        let alpha = layer_alpha(style["intensity"].as_u64().unwrap_or(8));
        if self.image != next {
            self.prev_bounds = None;
            layer.hide();
            let img = if next.is_some() {
                store.wallpaper(id)?.and_then(Picture::rgb)
            } else {
                None
            };
            self.image = next.filter(|_| img.is_some());
            HAS_IMAGE.set(self.image.is_some());
            PAINT.with_borrow_mut(|ui| ui.picture = img);
        }
        if self.alpha != alpha {
            self.alpha = alpha;
            unsafe {
                ensure!(
                    SetLayeredWindowAttributes(layer.0, 0, alpha, LWA_ALPHA) != 0,
                    "Cannot change overlay intensity."
                );
            }
        }
        Ok(())
    }
    fn draw_layer(&mut self, layer: &Window, enabled: bool) -> bool {
        let bounds = if enabled && !PAUSED.get() {
            self.tracker.bounds(!self.foreground_only)
        } else {
            None
        };
        self.saw_eligible |= bounds.is_some();
        // The private kit's self-check uses this exact drawing path on a
        // small surface entirely outside the virtual desktop.
        let bounds = if self.offscreen_test {
            bounds.map(|(hwnd, _, _, _, _)| unsafe {
                (
                    hwnd,
                    GetSystemMetrics(SM_XVIRTUALSCREEN) - 96,
                    GetSystemMetrics(SM_YVIRTUALSCREEN) - 96,
                    64,
                    40,
                )
            })
        } else {
            bounds
        };
        let Some(frame @ (target, x, y, w, h)) = bounds else {
            layer.hide();
            self.watch = None;
            self.prev_bounds = None;
            return false;
        };
        let own = layer.0;
        let focused = unsafe { GetForegroundWindow() as usize == target };
        let hidden = unsafe { IsWindowVisible(own) == 0 };
        let reorder = if focused {
            behind_target(own, target)
        } else {
            !tracking::adjacent(own, target as HWND)
        };
        if hidden || self.prev_bounds != Some(frame) || self.had_focus != focused || reorder {
            if self.watch.is_none() {
                self.watch = ForegroundGuard::new();
            }
            if self.watch.is_none() {
                layer.hide();
                self.prev_bounds = None;
                return false;
            }
            if self.prev_bounds.is_some_and(|(id, ..)| id != target) {
                layer.hide();
            }
            WATCHED.set((own as usize, target));
            let ok = if focused {
                // A Chrome-launched host may be constrained to sit behind
                // the foreground app. Promote only while it has focus.
                unsafe {
                    GetForegroundWindow() as usize == target
                        && tracking::eligible(target as HWND)
                        && SetWindowPos(
                            own,
                            HWND_TOP,
                            x,
                            y,
                            w,
                            h,
                            SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
                        ) != 0
                        && GetForegroundWindow() as usize == target
                        && (!behind_target(own, target) || raise_picture(own, target))
                }
            } else {
                !self.foreground_only && tracking::passive(own, frame)
            };
            if !ok || WATCHED.get() != (own as usize, target) {
                layer.hide();
                self.prev_bounds = None;
                return false;
            }
            layer.redraw();
            self.had_focus = focused;
            self.prev_bounds = Some(frame);
        }
        let shown = unsafe { IsWindowVisible(own) != 0 };
        self.saw_layer |= shown;
        shown && PAINTED.get()
    }
    fn draw(&mut self, layer: &Window, widget: &Window) {
        self.draw_layer(layer, self.image.is_some());
        if self.widget && !HIDDEN.get() {
            if !self.initial_position {
                unsafe {
                    let mut r = RECT::default();
                    if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0)
                        != 0
                    {
                        let scale = GetDpiForWindow(widget.0).max(96) as i32;
                        let (w, h) = (234 * scale / 96, 64 * scale / 96);
                        SetWindowPos(
                            widget.0,
                            HWND_TOPMOST,
                            r.right - w - 18,
                            r.bottom - h - 18,
                            w,
                            h,
                            SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                        self.initial_position = true;
                    }
                }
            }
            unsafe {
                if IsWindowVisible(widget.0) == 0 {
                    ShowWindow(widget.0, SW_SHOWNOACTIVATE);
                }
            }
        } else {
            widget.hide();
        }
    }
}
fn emit(event: &str) -> Result<()> {
    #[cfg(feature = "desktop")]
    if crate::desktop::event(event) {
        return Ok(());
    }
    crate::write_frame(
        &mut std::io::stdout().lock(),
        &serde_json::json!({"event":event}),
    )?;
    Ok(())
}
// A private Windows kit can demonstrate the actual foreground effect before
// setup. It reads only the factory presets beside the unpacked setup.
// No Store, profile, CLI, desktop settings, registry or network calls.
fn preview_images(folder: &Path) -> Result<Vec<Picture>> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    [
        "summit.jpg",
        "tide.jpg",
        "dune.jpg",
        "grove.jpg",
        "aurora.jpg",
    ]
    .into_iter()
    .map(|name| {
        let path = folder.join(name);
        platform::reject_links(&path)?;
        ensure!(
            path.is_file() && path.metadata()?.len() <= 449_900,
            "Extract the entire Windows kit to preview wallpapers."
        );
        let raw = std::fs::read(path)?;
        let data = format!("data:image/jpeg;base64,{}", STANDARD.encode(raw));
        Picture::rgb(crate::store::visual::jpeg(&data, false)?)
            .context("Check the bundled wallpapers.")
    })
    .collect()
}
pub(crate) fn preview(offscreen: bool) -> Result<()> {
    let here = std::env::current_exe()?;
    let path = here
        .parent()
        .context("Missing setup folder.")?
        .join("extension/assets");
    let scenes = preview_images(&path)?;
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let cls = register_class()?;
    let layer = Window::new(LAYER, &cls)?;
    ensure!(
        unsafe {
            SetLayeredWindowAttributes(
                layer.0,
                0,
                layer_alpha(if offscreen { 50 } else { 9 }),
                LWA_ALPHA,
            )
        } != 0,
        "Could not configure wallpaper transparency."
    );
    let mut ui = Status {
        offscreen_test: offscreen,
        foreground_only: !offscreen,
        ..Default::default()
    };
    let scene_length = if offscreen {
        Duration::from_millis(180)
    } else {
        Duration::from_secs(8)
    };
    let max = Duration::from_secs(if offscreen { 3 } else { 60 });
    let started = Instant::now();
    let mut achieved = 0u32;
    for picture in scenes {
        PAINTED.set(false);
        PAINT.with_borrow_mut(|s| s.picture = Some(picture));
        layer.redraw();
        let mut shown = Duration::ZERO;
        let mut measured = false;
        while shown < scene_length && started.elapsed() < max && !PAUSED.get() {
            let now = Instant::now();
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if msg.message == WM_QUIT {
                        return Ok(());
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            let visible = ui.draw_layer(&layer, true);
            unsafe {
                MsgWaitForMultipleObjects(0, null(), 0, 55, QS_ALLINPUT);
            }
            if visible {
                shown += now.elapsed().min(Duration::from_millis(100));
                if !measured && shown >= scene_length.min(Duration::from_millis(500)) {
                    measured = true;
                    achieved += 1;
                }
            }
        }
    }
    layer.hide();
    PAINT.with_borrow_mut(|s| s.picture = None);
    println!(
        "{}",
        serde_json::json!({"offscreen":offscreen,"matchedCodex":ui.saw_eligible,
        "windowShown":ui.saw_layer,"paintedScenes":achieved})
    );
    Ok(())
}

fn run(db: Store, ready: mpsc::SyncSender<Result<()>>) -> Result<()> {
    // An extension and the desktop app may read the same profile store.
    // Only one of them should paint the wallpaper and own the tray at a time.
    platform::private_dir(&db.root)?;
    let path = db.root.join("companion.lock");
    platform::reject_links(&path)?;
    let lease = std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    lease
        .try_lock()
        .context("The other edition is already displaying the companion.")?;
    // The thread creates, pumps and destroys all three of its own windows.
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let class = register_class()?;
    let anchor = Window::new(ANCHOR, &class)?;
    let layer = Window::new(LAYER, &class)?;
    let widget = Window::new(WIDGET, &class)?;
    let mut tray = Tray::new(anchor.0);
    let mut ui = Status::default();
    ui.update(&db, &layer, &widget, &mut tray)?;
    let mut update = Instant::now();
    let mut rev = stamp(&db.root.join("index.json"));
    let _ = ready.send(Ok(()));
    while RUNNING.load(Ordering::Acquire) {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return Ok(());
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        match COMMAND.replace(0) {
            1 => emit("dashboard")?,
            2 => emit("refresh")?,
            3 => PAUSED.set(!PAUSED.get()),
            4 => HIDDEN.set(!HIDDEN.get()),
            5 => emit("lock")?,
            7 => locate(),
            8 if cfg!(feature = "desktop") => {
                emit("quit")?;
                break;
            }
            6 => {
                emit("stop")?;
                break;
            }
            _ => (),
        }
        let next = stamp(&db.root.join("index.json"));
        if next != rev || update.elapsed() >= Duration::from_secs(2) {
            if ui.update(&db, &layer, &widget, &mut tray).is_err() {
                ui.clear(&layer, &widget);
                tray.remove();
            }
            rev = next;
            update = Instant::now();
        }
        ui.draw(&layer, &widget);
        let millis = if ui.image.is_some() { 66 } else { 250 };
        unsafe {
            MsgWaitForMultipleObjects(0, null(), 0, millis, QS_ALLINPUT);
        }
    }
    Ok(())
}
pub(super) fn control(db: &Store, action: &str) -> Result<()> {
    if action == "stop" {
        stop();
        return Ok(());
    }
    ensure!(action == "start", "Unknown companion action.");
    let mut thread = THREAD
        .lock()
        .map_err(|_| anyhow::anyhow!("Companion is busy."))?;
    if thread.as_ref().is_some_and(|t| !t.is_finished()) {
        return Ok(());
    }
    let store = db.clone();
    let (tx, rx) = mpsc::sync_channel(1);
    RUNNING.store(true, Ordering::Release);
    *thread = Some(
        thread::Builder::new()
            .name("profile-visuals".into())
            .spawn(move || {
                let result = run(store, tx.clone());
                if result.is_err() {
                    let _ = tx.try_send(result);
                }
                RUNNING.store(false, Ordering::Release);
            })?,
    );
    rx.recv_timeout(Duration::from_secs(8))
        .context("The companion could not start.")?
}
pub(super) fn stop() {
    RUNNING.store(false, Ordering::Release);
    if let Ok(mut handle) = THREAD.lock()
        && let Some(t) = handle.take()
    {
        let _ = t.join();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    // Offscreen windows still occupy the desktop's real z-order. Two test
    // threads using HWND_TOPMOST or HWND_BOTTOM can move each other's anchors
    // between the SetWindowPos call and the adjacent-window assertions.
    static WINDOW_ORDER: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn isolated_window_order() -> std::sync::MutexGuard<'static, ()> {
        WINDOW_ORDER.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn opacity_has_half_strength_ceiling() {
        assert_eq!(layer_alpha(0), 0);
        assert_eq!(layer_alpha(1), 3);
        assert_eq!(layer_alpha(9), 23);
        assert_eq!(layer_alpha(18), 46);
        assert_eq!(layer_alpha(50), 128);
        assert_eq!(layer_alpha(u64::MAX), 128);
    }
    #[test]
    fn standalone_preview_uses_only_five_bundled_scenes() -> Result<()> {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("extension/assets");
        let pics = preview_images(&assets)?;
        assert_eq!(pics.len(), 5);
        for p in &pics {
            assert_eq!((p.width, p.height), (1600, 728));
        }
        for (i, current) in pics.iter().enumerate() {
            for earlier in &pics[..i] {
                assert_ne!(current.bgra, earlier.bgra);
            }
        }
        let empty = tempfile::tempdir()?;
        assert!(preview_images(empty.path()).is_err());
        Ok(())
    }
    #[test]
    fn crop_keeps_aspect_ratio() {
        let image = Picture::rgb((2, 1, vec![0, 10, 20, 30, 40, 50])).unwrap();
        assert_eq!(image.bgra, [20, 10, 0, 255, 50, 40, 30, 255]);
        assert_eq!(image.cover(100, 100), (-50, 0, 200, 100));
        assert_eq!(image.cover(200, 50), (0, -25, 200, 100));
    }
    #[test]
    fn wallpaper_pixels_reach_an_offscreen_windows_bitmap() {
        let picture = Picture::rgb((
            2,
            2,
            vec![201, 20, 31, 23, 224, 34, 18, 25, 190, 213, 212, 217],
        ))
        .unwrap();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 8,
                biHeight: -8,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        // Real GDI drawing into our own memory. Never show a window, sample
        // the screen or change the current user’s desktop.
        let pixels = unsafe {
            let dc = CreateCompatibleDC(null_mut());
            assert!(!dc.is_null());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bitmap.is_null() && !bits.is_null());
            let previous = SelectObject(dc, bitmap);
            assert!(!previous.is_null());
            picture.draw(dc, 8, 8);
            GdiFlush();
            let snapshot = std::slice::from_raw_parts(bits.cast::<u8>(), 8 * 8 * 4).to_vec();
            SelectObject(dc, previous);
            DeleteObject(bitmap);
            DeleteDC(dc);
            snapshot
        };
        let channel = |x: usize, y: usize, c: usize| pixels[4 * (y * 8 + x) + c];
        assert!(
            channel(0, 0, 2) > 170 && channel(0, 0, 0) < 65,
            "top left must be red"
        );
        assert!(channel(7, 0, 1) > 180, "top right must be green");
        assert!(channel(0, 7, 0) > 160, "bottom left must be blue");
        assert!(
            (0..3).all(|c| channel(7, 7, c) > 180),
            "bottom right must stay pale"
        );
    }
    #[test]
    #[ignore = "read-only foreground diagnostic. Requires a focused Codex window"]
    fn live_desktop_bounds_read_only() {
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let bounds = DesktopTracker::default().bounds(false);
        println!(
            "Verified foreground Codex geometry available = {}",
            bounds.is_some()
        );
        assert!(bounds.is_some());
    }
    #[test]
    fn background_layer_stays_under_other_apps_and_tracks_resize() -> Result<()> {
        let _order = isolated_window_order();
        // Use independent windows wholly outside the virtual desktop. They
        // model a second app covering a corner of a still-visible Codex.
        let cls = register_class()?;
        let target = Window::new(ANCHOR, &cls)?;
        let other = Window::new(ANCHOR, &cls)?;
        let layer = Window::new(LAYER, &cls)?;
        let _watch = ForegroundGuard::new().context("No foreground observer")?;
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_null() {
                return Ok(());
            }
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN) - 240;
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN) - 240;
            let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
            assert_ne!(SetWindowPos(other.0, HWND_BOTTOM, x, y, 40, 32, flags), 0);
            assert_ne!(SetWindowPos(target.0, HWND_BOTTOM, x, y, 140, 80, flags), 0);
            assert!(tracking::eligible(target.0));
            assert_eq!(tracking::visible_above(target.0), other.0);
            assert_ne!(SetLayeredWindowAttributes(layer.0, 0, 128, LWA_ALPHA), 0);
            assert_ne!(SetWindowPos(layer.0, HWND_TOPMOST, x, y, 8, 8, flags), 0);
            let id = target.0 as usize;
            WATCHED.set((layer.0 as usize, id));
            for w in [128, 102, 112] {
                assert!(tracking::passive(layer.0, (id, x + 6, y + 6, w, 65)));
                assert!(tracking::adjacent(layer.0, target.0));
                assert_eq!(tracking::visible_above(layer.0), other.0);
                assert_eq!(GetForegroundWindow(), fg);
                let mut rect = RECT::default();
                assert_ne!(GetWindowRect(layer.0, &mut rect), 0);
                assert_eq!(
                    (rect.left, rect.top, rect.right - rect.left),
                    (x + 6, y + 6, w)
                );
                assert_eq!(
                    SendMessageW(layer.0, WM_NCHITTEST, 0, 0),
                    HTTRANSPARENT as LRESULT
                );
                focus_changed(null_mut(), EVENT_SYSTEM_FOREGROUND, fg, 0, 0, 0, 0);
                assert_ne!(IsWindowVisible(layer.0), 0);
            }
            target.hide();
            focus_changed(null_mut(), EVENT_SYSTEM_FOREGROUND, fg, 0, 0, 0, 0);
            assert_eq!(IsWindowVisible(layer.0), 0);
            assert!(!tracking::passive(layer.0, (id, x, y, 64, 40)));
        }
        Ok(())
    }
    #[test]
    fn hidden_and_visible_layers_lose_topmost_before_reuse() -> Result<()> {
        let _order = isolated_window_order();
        let cls = register_class()?;
        let layer = Window::new(LAYER, &cls)?;
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN) - 128;
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN) - 128;
            assert_ne!(SetLayeredWindowAttributes(layer.0, 0, 128, LWA_ALPHA), 0);
            for _ in 0..4 {
                for mode in [SWP_SHOWWINDOW, SWP_HIDEWINDOW] {
                    assert_ne!(
                        SetWindowPos(layer.0, HWND_TOPMOST, x, y, 8, 8, SWP_NOACTIVATE | mode),
                        0
                    );
                    assert_ne!(
                        GetWindowLongPtrW(layer.0, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST,
                        0
                    );
                    assert!(park_picture(layer.0));
                    assert_eq!(IsWindowVisible(layer.0), 0);
                    assert_eq!(
                        GetWindowLongPtrW(layer.0, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST,
                        0
                    );
                }
            }
        }
        Ok(())
    }
    #[test]
    fn guarded_layer_demotes_on_focus_loss() -> Result<()> {
        let _order = isolated_window_order();
        let cls = register_class()?;
        let layer = Window::new(LAYER, &cls)?;
        let watch = ForegroundGuard::new().context("No foreground observer")?;
        unsafe {
            let foreground = GetForegroundWindow() as usize;
            if foreground == 0 {
                return Ok(());
            }
            assert_ne!(SetLayeredWindowAttributes(layer.0, 0, 128, LWA_ALPHA), 0);
            assert_ne!(
                SetWindowPos(
                    layer.0,
                    HWND_TOP,
                    -32000,
                    -32000,
                    1,
                    1,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW
                ),
                0
            );
            WATCHED.set((layer.0 as usize, foreground));
            assert!(raise_picture(layer.0, foreground));
            assert!(!behind_target(layer.0, foreground));
            assert_ne!(
                GetWindowLongPtrW(layer.0, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST,
                0
            );
            assert_eq!(GetForegroundWindow() as usize, foreground);
            assert_eq!(
                SendMessageW(layer.0, WM_NCHITTEST, 0, 0),
                HTTRANSPARENT as LRESULT
            );
            // Simulate a change of focus without touching a user's windows.
            WATCHED.set((layer.0 as usize, usize::MAX));
            focus_changed(watch.0, EVENT_SYSTEM_FOREGROUND, null_mut(), 0, 0, 0, 0);
            assert_eq!(WATCHED.get(), (0, 0));
            assert_eq!(IsWindowVisible(layer.0), 0);
            assert_eq!(
                GetWindowLongPtrW(layer.0, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST,
                0
            );
            assert!(!raise_picture(layer.0, 0));
        }
        Ok(())
    }
    #[test]
    fn isolated_offscreen_layer_becomes_visible_without_activation() -> Result<()> {
        let _order = isolated_window_order();
        // Check WS_VISIBLE with the real style flags outside the visible desktop.
        let cls = register_class()?;
        let win = Window::new(LAYER, &cls)?;
        unsafe {
            assert_ne!(SetLayeredWindowAttributes(win.0, 0, 23, LWA_ALPHA), 0);
            assert_ne!(
                SetWindowPos(
                    win.0,
                    HWND_TOP,
                    -32000,
                    -32000,
                    1,
                    1,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW
                ),
                0
            );
            assert_ne!(GetForegroundWindow(), win.0);
            assert_ne!(IsWindowVisible(win.0), 0);
            win.hide();
            assert_eq!(IsWindowVisible(win.0), 0);
        }
        Ok(())
    }
    #[test]
    #[ignore = "read-only check of the installed Codex Desktop window type"]
    fn live_desktop_window_class_read_only() -> Result<()> {
        // Enumerate handles and verify only executable identity and class.
        // No title, screenshot, account, folder name or window text is read.
        unsafe extern "system" fn find(hwnd: HWND, out: LPARAM) -> i32 {
            unsafe {
                if IsWindowVisible(hwnd) == 0 {
                    return 1;
                }
                let mut cls = [0u16; 96];
                let n = GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32);
                if n > 0
                    && cls[..n as usize]
                        .iter()
                        .copied()
                        .eq("Chrome_WidgetWin_1".encode_utf16())
                {
                    let mut pid = 0;
                    if GetWindowThreadProcessId(hwnd, &mut pid) != 0
                        && platform::verified_desktop(pid)
                    {
                        *(out as *mut bool) = true;
                        return 0;
                    }
                }
                1
            }
        }
        let mut found = false;
        unsafe {
            EnumWindows(Some(find), (&mut found as *mut bool) as LPARAM);
        }
        ensure!(found, "No eligible Codex Desktop window detected.");
        Ok(())
    }
    #[test]
    fn noninteractive_layer_is_independent_and_does_not_take_focus() -> Result<()> {
        let _order = isolated_window_order();
        let cls = register_class()?;
        let layer = Window::new(LAYER, &cls)?;
        unsafe {
            let bits = GetWindowLongPtrW(layer.0, GWL_EXSTYLE) as u32;
            for required in [
                WS_EX_TOOLWINDOW,
                WS_EX_LAYERED,
                WS_EX_NOACTIVATE,
                WS_EX_TRANSPARENT,
            ] {
                assert_ne!(bits & required, 0);
            }
            assert_eq!(bits & WS_EX_TOPMOST, 0);
            assert_eq!(
                SendMessageW(layer.0, WM_NCHITTEST, 0, 0),
                HTTRANSPARENT as LRESULT
            );
            assert_eq!(
                SendMessageW(layer.0, WM_MOUSEACTIVATE, 0, 0),
                MA_NOACTIVATE as LRESULT
            );
            assert_eq!(IsWindowVisible(layer.0), 0);
        }
        assert!(!platform::verified_desktop(std::process::id()));
        Ok(())
    }
}
