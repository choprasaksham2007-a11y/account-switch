//! Track a verified main window without using input hooks, capturing pixels,
//! modifying another process, or attaching to its input queue. A passive
//! image is an ordinary window immediately above Codex in the Z order.
use super::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
pub(super) type Frame = (usize, i32, i32, i32, i32);
pub(super) fn eligible(h: HWND) -> bool {
    unsafe {
        if h.is_null() || IsWindow(h) == 0 || IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return false;
        }
        // A cloaked window may be on another Windows virtual desktop.
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(
            h,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            size_of::<u32>() as u32,
        ) >= 0
            && cloaked == 0
    }
}
fn candidate_id(h: HWND) -> Option<u32> {
    unsafe {
        if h.is_null()
            || IsWindowVisible(h) == 0
            || IsIconic(h) != 0
            || GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
        {
            return None;
        }
        let mut cls = [0u16; 96];
        let len = GetClassNameW(h, cls.as_mut_ptr(), cls.len() as i32);
        if len <= 0
            || !cls[..len as usize]
                .iter()
                .copied()
                .eq("Chrome_WidgetWin_1".encode_utf16())
        {
            return None;
        }
        let mut pid = 0;
        if GetWindowThreadProcessId(h, &mut pid) == 0 || pid == 0 {
            return None;
        }
        Some(pid)
    }
}
fn geometry(h: HWND) -> Option<Frame> {
    unsafe {
        if !eligible(h) {
            return None;
        }
        let mut r = RECT::default();
        let mut p = POINT::default();
        if GetClientRect(h, &mut r) == 0 || ClientToScreen(h, &mut p) == 0 {
            return None;
        }
        let scale = GetDpiForWindow(h).max(96) as i32;
        let inset = 5 * scale / 96;
        let top = 46 * scale / 96;
        let width = r.right - inset * 2;
        let height = r.bottom - top - inset;
        if width < 300 * scale / 96 || height < 200 * scale / 96 {
            return None;
        }
        Some((h as usize, p.x + inset, p.y + top, width, height))
    }
}

#[derive(Default)]
pub(super) struct DesktopTracker {
    last: Option<(usize, u32)>,
    checked: Vec<(usize, u32, Instant, bool)>,
    enumerated: Option<Instant>,
}
impl DesktopTracker {
    fn resolve(&mut self, h: HWND) -> Option<Frame> {
        let pid = candidate_id(h)?;
        let wh = h as usize;
        let verified = if let Some((_, _, _, verified)) = self
            .checked
            .iter()
            .find(|(handle, p, _, _)| *handle == wh && *p == pid)
        {
            *verified
        } else {
            let verified = platform::verified_desktop(pid);
            if self.checked.len() >= 48 {
                self.checked.remove(0);
            }
            self.checked.push((wh, pid, Instant::now(), verified));
            verified
        };
        if !verified {
            return None;
        }
        let frame = geometry(h)?;
        if candidate_id(h) != Some(pid) {
            return None;
        }
        self.last = Some((wh, pid));
        Some(frame)
    }
    pub(super) fn bounds(&mut self, allow_background: bool) -> Option<Frame> {
        let front = unsafe { GetForegroundWindow() };
        if front.is_null() {
            return None;
        }
        self.checked
            .retain(|(_, _, at, _)| at.elapsed() < Duration::from_secs(2));
        if let Some(frame) = self.resolve(front) {
            return Some(frame);
        }
        if !allow_background {
            return None;
        }
        if let Some((wh, pid)) = self.last {
            let hwnd = wh as HWND;
            if candidate_id(hwnd) == Some(pid)
                && let Some(frame) = self.resolve(hwnd)
            {
                return Some(frame);
            }
            self.last = None;
            self.enumerated = None;
        }
        // Chrome may itself be focused when it starts the companion. In that
        // case choose the highest eligible Codex window, without activating it.
        if self
            .enumerated
            .is_some_and(|t| t.elapsed() < Duration::from_millis(750))
        {
            return None;
        }
        self.enumerated = Some(Instant::now());
        unsafe extern "system" fn visit(h: HWND, data: LPARAM) -> i32 {
            if candidate_id(h).is_some() {
                // EnumWindows is synchronous. This vector outlives the call.
                let handles = unsafe { &mut *(data as *mut Vec<HWND>) };
                handles.push(h);
            }
            1
        }
        let mut list: Vec<HWND> = Vec::new();
        if unsafe { EnumWindows(Some(visit), (&mut list as *mut Vec<HWND>) as LPARAM) } == 0 {
            return None;
        }
        list.into_iter().find_map(|h| self.resolve(h))
    }
}

// Windows may interpose a hidden input-method window between visible
// surfaces. It cannot obscure the picture. Bound the walk and fail closed.
pub(super) fn visible_above(target: HWND) -> HWND {
    unsafe {
        let mut h = target;
        for _ in 0..64 {
            h = GetWindow(h, GW_HWNDPREV);
            if h.is_null() || IsWindowVisible(h) != 0 {
                return h;
            }
        }
        null_mut()
    }
}
pub(super) fn adjacent(own: HWND, target: HWND) -> bool {
    unsafe {
        !target.is_null()
            && !own.is_null()
            && (GetWindow(target, GW_HWNDPREV) == own || visible_above(target) == own)
            && GetWindowLongPtrW(own, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST == 0
    }
}

// Only move our own surface. Never elevate it in the background. The window
// immediately above the target stays above our image, so normal Windows
// composition clips the image where other apps overlap Codex.
pub(super) fn passive(own: HWND, frame: Frame) -> bool {
    let (id, x, y, w, h) = frame;
    let target = id as HWND;
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() || fg == target || !eligible(target) {
            return false;
        }
        let base = SWP_NOACTIVATE | SWP_NOOWNERZORDER;
        if GetWindowLongPtrW(own, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
            && SetWindowPos(
                own,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                base | SWP_NOSIZE | SWP_NOMOVE | SWP_HIDEWINDOW,
            ) == 0
        {
            return false;
        }
        let previous = GetWindow(target, GW_HWNDPREV);
        let mut flags = base;
        let after = if previous == own {
            flags |= SWP_NOZORDER;
            HWND_TOP
        } else if previous.is_null()
            || GetWindowLongPtrW(previous, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
        {
            HWND_TOP
        } else {
            previous
        };
        // Keep it hidden until placement is checked. If the app moved while
        // we were computing the order, the next tick will try again.
        if SetWindowPos(own, after, x, y, w, h, flags) == 0
            || !adjacent(own, target)
            || !eligible(target)
            || GetForegroundWindow() != fg
        {
            return false;
        }
        if IsWindowVisible(own) == 0
            && SetWindowPos(
                own,
                HWND_TOP,
                0,
                0,
                0,
                0,
                base | SWP_NOZORDER | SWP_SHOWWINDOW | SWP_NOSIZE | SWP_NOMOVE,
            ) == 0
        {
            return false;
        }
        adjacent(own, target)
            && eligible(target)
            && GetForegroundWindow() == fg
            && IsWindowVisible(own) != 0
    }
}
