//! A short, input-transparent ring. No cursor movement, mouse hooks, global
//! settings, simulated key presses, ShowCursor calls or capture of screen pixels.
use super::*;
static ACTIVE: AtomicBool = AtomicBool::new(false);
const KEY: u32 = 0x00010001;
pub(crate) fn locate() {
    if ACTIVE.swap(true, Ordering::AcqRel) {
        return;
    }
    if thread::Builder::new()
        .name("pointer-locator".into())
        .spawn(|| {
            let _ = run();
            ACTIVE.store(false, Ordering::Release);
        })
        .is_err()
    {
        ACTIVE.store(false, Ordering::Release);
    }
}
fn run() -> Result<()> {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let w = Window::new(LOCATOR, &register_class()?)?;
    unsafe {
        if SetLayeredWindowAttributes(w.0, KEY, 255, LWA_COLORKEY) == 0 {
            return Ok(());
        }
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(1350) {
            let mut p = POINT::default();
            if GetCursorPos(&mut p) == 0 {
                break;
            }
            let size = 100 - (start.elapsed().as_millis() % 675) as i32 * 52 / 675;
            SetWindowPos(
                w.0,
                HWND_TOPMOST,
                p.x - size / 2,
                p.y - size / 2,
                size,
                size,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
            );
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return Ok(());
                }
                DispatchMessageW(&msg);
            }
            w.redraw();
            thread::sleep(Duration::from_millis(24));
        }
    }
    Ok(())
}
pub(super) fn paint(h: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        let mut rect = RECT::default();
        if !dc.is_null() && GetClientRect(h, &mut rect) != 0 {
            fill(dc, rect, KEY);
            let brush = SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
            for (width, color) in [(8, 0x00231915), (5, 0x00ffffff), (3, 0x00f56d22)] {
                let pen = CreatePen(PS_SOLID, width, color);
                if !pen.is_null() {
                    let last = SelectObject(dc, pen);
                    Ellipse(dc, 5, 5, rect.right - 5, rect.bottom - 5);
                    SelectObject(dc, last);
                    DeleteObject(pen);
                }
            }
            SelectObject(dc, brush);
        }
        EndPaint(h, &ps);
    }
}
