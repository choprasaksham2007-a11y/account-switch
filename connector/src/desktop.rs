//! Native Windows entry point. The application only renders compiled resources
//! and structured replies. It never listens on a local network port.
mod assets;
mod worker;
use crate::store::Store;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    path::Path,
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::Foundation::{E_POINTER, HWND as ComWindow, RECT as ComRect},
    core::{HSTRING, Interface, PCWSTR, PWSTR, w},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem,
            SetProcessDpiAwarenessContext,
        },
        WindowsAndMessaging::*,
    },
};
use worker::{Engine, Job, Message};

const REPLY: u32 = WM_APP + 200;
const TRAY: u32 = WM_APP + 201;
const CHECK_DONE: u32 = WM_APP + 202;
const TEST_TIMER: usize = 73;
static OWNER: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static FRAME:RefCell<Option<ICoreWebView2Controller>>=const{RefCell::new(None)};
}
pub(super) fn event(name: &str) -> bool {
    let owner = OWNER.load(Ordering::Acquire);
    if owner == 0 {
        return false;
    }
    let id = match name {
        "dashboard" => 1,
        "lock" => 2,
        "refresh" => 3,
        "stop" => 4,
        "quit" => 5,
        _ => return false,
    };
    unsafe { PostMessageW(owner as HWND, TRAY, id, 0) != 0 }
}
fn resize(h: HWND, controller: &ICoreWebView2Controller) {
    let mut r = RECT::default();
    unsafe {
        if GetClientRect(h, &mut r) != 0 && r.right > 0 && r.bottom > 0 {
            let _ = controller.SetBounds(ComRect {
                left: 0,
                top: 0,
                right: r.right,
                bottom: r.bottom,
            });
        }
    }
}
unsafe extern "system" fn procedure(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_SIZE | WM_MOVE | WM_SETFOCUS => {
                let ctrl = FRAME.with_borrow(|c| c.clone());
                if let Some(c) = ctrl {
                    if m == WM_SIZE {
                        resize(h, &c);
                    }
                    if m == WM_MOVE {
                        let _ = c.NotifyParentWindowPositionChanged();
                    }
                    if m == WM_SETFOCUS {
                        let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                    }
                }
                0
            }
            WM_GETMINMAXINFO => {
                if b != 0 {
                    let p = &mut *(b as *mut MINMAXINFO);
                    p.ptMinTrackSize.x = 398;
                    p.ptMinTrackSize.y = 470;
                }
                0
            }
            WM_DPICHANGED => {
                if b != 0 {
                    let r = &*(b as *const RECT);
                    SetWindowPos(
                        h,
                        null_mut(),
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
                0
            }
            WM_CLOSE => {
                if crate::companion::can_hide() {
                    ShowWindow(h, SW_HIDE);
                    return 0;
                }
                ShowWindow(h, SW_HIDE);
                PostQuitMessage(0);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, m, a, b),
        }
    }
}
struct Window(HWND);
impl Drop for Window {
    fn drop(&mut self) {
        OWNER.store(0, Ordering::Release);
        let old = FRAME.with_borrow_mut(Option::take);
        unsafe {
            if let Some(ctrl) = old {
                let _ = ctrl.Close();
            }
            DestroyWindow(self.0);
        }
    }
}
fn window(demo: bool, isolated: bool) -> Result<Window> {
    unsafe {
        let module = GetModuleHandleW(null());
        let class = if isolated {
            w!("AccountSwitchPreviewWindow").as_ptr()
        } else {
            w!("AccountSwitchDesktopWindow").as_ptr()
        };
        let definition = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: module,
            lpszClassName: class,
            hIcon: LoadIconW(module, std::ptr::without_provenance(1)),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (6usize as _),
            ..Default::default()
        };
        ensure!(
            RegisterClassW(&definition) != 0,
            "Could not register the desktop window."
        );
        let mut usable = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut usable as *mut RECT).cast(), 0);
        let scale = GetDpiForSystem().max(96) as i32;
        let width = (1160 * scale / 96).min((usable.right - usable.left - 32).max(398));
        let height = (820 * scale / 96).min((usable.bottom - usable.top - 24).max(470));
        let title = if demo {
            w!("Codex and Antigravity Account Switcher · Demo")
        } else {
            w!("Codex and Antigravity Account Switcher")
        };
        let hwnd = CreateWindowExW(
            0,
            class,
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            (usable.left + usable.right - width) / 2,
            (usable.top + usable.bottom - height) / 2,
            width,
            height,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        ensure!(!hwnd.is_null(), "Could not open the desktop window.");
        Ok(Window(hwnd))
    }
}
fn string(
    f: impl FnOnce(*mut PWSTR) -> windows::core::Result<()>,
) -> windows::core::Result<String> {
    let mut p = PWSTR::null();
    f(&mut p)?;
    Ok(CoTaskMemPWSTR::from(p).to_string())
}
fn create_webview(
    hwnd: HWND,
    dir: &Path,
) -> Result<(ICoreWebView2Environment, ICoreWebView2Controller)> {
    let folder = HSTRING::from(dir.as_os_str());
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &folder, None, &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |code, env| {
            code?;
            let _ = tx.send(env);
            Ok(())
        }),
    )
    .context(
        "Microsoft Edge WebView2 Runtime is required. Install it from Microsoft and try again.",
    )?;
    let env = rx
        .recv()?
        .context("Could not initialize the WebView2 environment.")?;
    let (tx, rx) = mpsc::channel();
    let api = env.clone();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            api.CreateCoreWebView2Controller(ComWindow(hwnd), &handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |code, c| {
            code?;
            let _ = tx.send(c);
            Ok(())
        }),
    )?;
    Ok((
        env,
        rx.recv()?
            .context("Could not start the Windows renderer.")?,
    ))
}

fn protect(web: &ICoreWebView2, home: &'static str) -> Result<()> {
    let mut token = 0;
    unsafe {
        let prefs = web.Settings()?;
        prefs.SetAreDevToolsEnabled(false)?;
        prefs.SetAreHostObjectsAllowed(false)?;
        prefs.SetAreDefaultContextMenusEnabled(false)?;
        prefs.SetAreDefaultScriptDialogsEnabled(false)?;
        prefs.SetIsStatusBarEnabled(false)?;
        prefs.SetIsWebMessageEnabled(true)?;
        prefs
            .cast::<ICoreWebView2Settings3>()?
            .SetAreBrowserAcceleratorKeysEnabled(false)?;
        let sensitive = prefs.cast::<ICoreWebView2Settings4>()?;
        sensitive.SetIsPasswordAutosaveEnabled(false)?;
        sensitive.SetIsGeneralAutofillEnabled(false)?;
        web.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args
                    && !string(|p| a.Uri(p)).is_ok_and(|uri| uri == home)
                {
                    a.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_FrameNavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetHandled(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
        if let Ok(newer) = web.cast::<ICoreWebView2_18>() {
            newer.add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                    if let Some(a) = args {
                        a.SetCancel(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }
    }
    Ok(())
}

fn messages(
    web: &ICoreWebView2,
    h: usize,
    home: &'static str,
    sender: mpsc::SyncSender<Job>,
    check: bool,
) -> Result<()> {
    let mut token = 0;
    unsafe {
        web.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move|from,args|{
            let (Some(view),Some(a))=(from,args) else{return Ok(())};
            if string(|p| a.Source(p))?!=home||string(|p|view.Source(p))?!=home{return Ok(())}
            let bytes=zeroize::Zeroizing::new(string(|p|a.WebMessageAsJson(p))?);
            if bytes.len()>700_000{return Ok(())}
            if (home==assets::PREVIEW || check) && bytes.len()<512 {
                let data=serde_json::from_str::<Value>(&bytes).unwrap_or_default();
                if check && data["test"].is_boolean(){
                    PostMessageW(h as HWND,CHECK_DONE,usize::from(data["test"]==true),0);
                    return Ok(());
                }
                if home==assets::PREVIEW && data["closeDemo"]==true{
                    PostMessageW(h as HWND,WM_CLOSE,0,0);
                    return Ok(());
                }
            }
            if home==assets::PREVIEW {return Ok(())}
            if let Ok(msg)=serde_json::from_str::<Message>(&bytes) {
                let id=msg.seq;
                if sender.try_send(Job::Message(Box::new(msg))).is_ok(){return Ok(())}
                let out=json!({"seq":id,"result":{"ok":false,"error":"The local app is busy. Try again."}});
                view.PostWebMessageAsJson(&HSTRING::from(out.to_string()))?;
            }else if let Ok(value)=serde_json::from_str::<Value>(&bytes)
                && let Some(id)=value["seq"].as_u64(){
                let out=json!({"seq":id,"result":{"ok":false,"error":"Unsupported request."}});
                view.PostWebMessageAsJson(&HSTRING::from(out.to_string()))?;
            }
            Ok(())
        })),&mut token)?;
    }
    Ok(())
}
fn ui(args: &[String]) -> Result<()> {
    let (demo, check) = match args.first().map(String::as_str) {
        None => (false, false),
        Some("--demo") => (true, false),
        Some("--check-desktop") => (false, true),
        Some("--check-demo") => (true, true),
        _ => anyhow::bail!("Unknown desktop option."),
    };
    let home = if demo { assets::PREVIEW } else { assets::MAIN };
    let temp = if demo || check {
        Some(
            tempfile::Builder::new()
                .prefix("account-switch-preview-")
                .tempdir()?,
        )
    } else {
        None
    };
    let userdir = if let Some(t) = &temp {
        t.path().join("browser")
    } else {
        dirs::data_local_dir()
            .context("No local user folder.")?
            .join("Account Switch")
            .join("desktop-view")
    };
    crate::platform::private_dir(&userdir)?;
    let store = if demo {
        None
    } else if let Some(t) = &temp {
        Some(Store {
            root: t.path().join("test"),
            active: t.path().join("fixture"),
        })
    } else {
        Some(Store::local()?)
    };
    let _lease = if let Some(db) = store.as_ref().filter(|_| !check && !demo) {
        crate::platform::private_dir(&db.root)?;
        let path = db.root.join("desktop.lock");
        crate::platform::reject_links(&path)?;
        let handle = std::fs::File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)?;
        if handle.try_lock().is_err() {
            for _ in 0..32 {
                unsafe {
                    let existing = FindWindowW(w!("AccountSwitchDesktopWindow").as_ptr(), null());
                    if !existing.is_null() {
                        ShowWindowAsync(existing, SW_RESTORE);
                        SetForegroundWindow(existing);
                        return Ok(());
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            anyhow::bail!("Account Switcher is already starting. Check the system tray.");
        }
        Some(handle)
    } else {
        None
    };
    let win = window(demo, demo || check)?;
    let h = win.0;
    let (env, control) = create_webview(h, &userdir)?;
    let web = unsafe { control.CoreWebView2()? };
    protect(&web, home)?;
    assets::install(&env, &web, home, check)?;
    let engine = Engine::start(h as usize, store, check)?;
    messages(&web, h as usize, home, engine.sender.clone(), check)?;
    OWNER.store(h as usize, Ordering::Release);
    FRAME.with_borrow_mut(|c| *c = Some(control.clone()));
    resize(h, &control);
    unsafe {
        control.SetIsVisible(true)?;
        if let Ok(c) = control.cast::<ICoreWebView2Controller4>() {
            c.SetAllowExternalDrop(false)?;
        }
        web.Navigate(&HSTRING::from(home))?;
        if check {
            ensure!(
                SetTimer(h, TEST_TIMER, 25000, None) != 0,
                "Could not start test timer."
            );
        } else {
            ShowWindow(h, SW_SHOWNORMAL);
        }
        let mut msg = MSG::default();
        let mut passed = false;
        loop {
            let result = GetMessageW(&mut msg, null_mut(), 0, 0);
            ensure!(result != -1, "Windows event loop failed.");
            if result == 0 {
                break;
            }
            if msg.hwnd == h {
                match msg.message {
                    REPLY => {
                        while let Ok(reply) = engine.output.try_recv() {
                            if string(|p| web.Source(p))? == home {
                                web.PostWebMessageAsJson(&HSTRING::from(reply))?;
                            }
                        }
                        continue;
                    }
                    TRAY => {
                        let item = match msg.wParam {
                            1 => {
                                ShowWindow(h, SW_RESTORE);
                                SetForegroundWindow(h);
                                continue;
                            }
                            2 => "lock",
                            3 => "refresh",
                            4 => {
                                ShowWindow(h, SW_RESTORE);
                                "stop"
                            }
                            5 => {
                                PostQuitMessage(0);
                                continue;
                            }
                            _ => continue,
                        };
                        let _ = engine.sender.try_send(Job::Tray(item));
                        continue;
                    }
                    WM_TIMER if check && msg.wParam == TEST_TIMER => {
                        break;
                    }
                    CHECK_DONE if check => {
                        passed = msg.wParam == 1;
                        break;
                    }
                    _ => {}
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if check {
            KillTimer(h, TEST_TIMER);
            println!(
                "{}",
                json!({"desktop":true,"version":crate::store::VERSION,"demo":demo,"passed":passed})
            );
            ensure!(passed, "Embedded desktop checks failed.");
        }
    }
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<()> {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    let result = ui(args);
    unsafe {
        CoUninitialize();
    }
    result
}
