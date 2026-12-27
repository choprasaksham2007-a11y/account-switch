//! Narrowly scoped Windows Codex Desktop process lifecycle. A matching filename alone is
//! never sufficient. Standalone CLI processes may use the exact same CLI executable as
//! a Desktop child, so process ancestry and creation times matter as well.
use super::{check, wide};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::HashSet,
    ffi::{OsStr, OsString},
    io,
    mem::size_of,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    ptr::null_mut,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_PARAMETER,
        ERROR_NO_MORE_FILES, ERROR_SUCCESS, FILETIME, HWND, INVALID_HANDLE_VALUE, LPARAM,
        WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    Storage::Packaging::Appx::{
        GetApplicationUserModelId, GetPackagePathByFullName, GetPackagesByPackageFamily,
    },
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        LibraryLoader::{GetModuleHandleW, GetProcAddress},
        RemoteDesktop::ProcessIdToSessionId,
        SystemInformation::GetWindowsDirectoryW,
        Threading::{
            CREATE_NO_WINDOW, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess,
            WaitForSingleObject,
        },
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GWL_EXSTYLE, GetClassNameW, GetWindow, GetWindowLongPtrW,
        GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE, WS_EX_TOOLWINDOW,
    },
};

const FAMILY: &str = "OpenAI.Codex_2p2nqsd0c76g0";
const APP_ID: &str = "OpenAI.Codex_2p2nqsd0c76g0!App";
const DESKTOP_NAMES: [&str; 2] = ["ChatGPT.exe", "Codex.exe"];

struct Installation {
    image: PathBuf,
    store: bool,
}

fn version(root: &Path) -> [u32; 4] {
    let mut parts = [0; 4];
    if let Some(s) = root
        .file_name()
        .and_then(OsStr::to_str)
        .and_then(|v| v.split('_').nth(1))
    {
        for (n, v) in parts.iter_mut().zip(s.split('.')) {
            *n = v.parse().unwrap_or_default();
        }
    }
    parts
}

/// Query package manager directly. Do not start PowerShell, parse its output or
/// repeatedly scan a protected WindowsApps directory.
fn package_roots() -> Result<Vec<PathBuf>> {
    let family = wide(OsStr::new(FAMILY));
    let (mut count, mut size) = (0, 0);
    // SAFETY: documented sizing request with zero capacities and null buffers.
    let status = unsafe {
        GetPackagesByPackageFamily(
            family.as_ptr(),
            &mut count,
            null_mut(),
            &mut size,
            null_mut(),
        )
    };
    if status == ERROR_SUCCESS && count == 0 {
        return Ok(Vec::new());
    }
    if status != ERROR_INSUFFICIENT_BUFFER {
        return Err(io::Error::from_raw_os_error(status as i32))
            .context("Could not inspect the Codex package.");
    }
    ensure!(
        (1..=1024).contains(&count) && (1..=1_048_576).contains(&size),
        "Unexpected package list size."
    );
    let mut names = vec![null_mut(); count as usize];
    let mut buf = vec![0u16; size as usize];
    // SAFETY: both buffers match the lengths supplied to Windows. Returned pointers
    // into buf stay valid until buf is dropped, after all path lookups finish.
    let status = unsafe {
        GetPackagesByPackageFamily(
            family.as_ptr(),
            &mut count,
            names.as_mut_ptr(),
            &mut size,
            buf.as_mut_ptr(),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32))
            .context("Codex installation changed. Retry.");
    }
    let mut roots = Vec::new();
    for ptr in names
        .into_iter()
        .take(count as usize)
        .filter(|p| !p.is_null())
    {
        let mut len = 0;
        let status = unsafe { GetPackagePathByFullName(ptr, &mut len, null_mut()) };
        if status != ERROR_INSUFFICIENT_BUFFER || !(2..=32768).contains(&len) {
            continue;
        }
        let mut path = vec![0u16; len as usize];
        let status = unsafe { GetPackagePathByFullName(ptr, &mut len, path.as_mut_ptr()) };
        if status == ERROR_SUCCESS {
            let end = path.iter().position(|&v| v == 0).unwrap_or(path.len());
            roots.push(PathBuf::from(OsString::from_wide(&path[..end])));
        }
    }
    ensure!(
        count == 0 || !roots.is_empty(),
        "Cannot resolve the Codex Store package."
    );
    roots.sort_by_key(|root| std::cmp::Reverse(version(root)));
    Ok(roots)
}

fn desktop_candidates() -> Result<Vec<Installation>> {
    let mut items = Vec::new();
    for root in package_roots()? {
        for file in DESKTOP_NAMES {
            let image = root.join("app").join(file);
            if image.is_file() {
                items.push(Installation { image, store: true });
            }
        }
    }
    if let Some(local) = dirs::data_local_dir() {
        for file in ["Programs/Codex/Codex.exe", "OpenAI/Codex/Codex.exe"] {
            let image = local.join(file);
            if image.is_file() {
                super::super::reject_links(&image)?;
                items.push(Installation {
                    image,
                    store: false,
                });
            }
        }
    }
    Ok(items)
}

pub fn benchmark_discovery() -> Result<bool> {
    Ok(!desktop_candidates()?.is_empty())
}

pub(in crate::platform) fn bundled_cli() -> Result<Option<PathBuf>> {
    for item in desktop_candidates()? {
        let bin = item.image.with_file_name("resources").join("codex.exe");
        if bin.is_file() {
            return Ok(Some(bin));
        }
    }
    Ok(None)
}

fn same_path(left: &Path, right: &Path) -> bool {
    fn clean(s: &str) -> &str {
        s.strip_prefix(r"\\?\").unwrap_or(s)
    }
    match (left.to_str(), right.to_str()) {
        (Some(a), Some(b)) => clean(a)
            .replace('/', "\\")
            .eq_ignore_ascii_case(&clean(b).replace('/', "\\")),
        _ => left == right,
    }
}

pub(in crate::platform) fn is_desktop_binary(path: &Path) -> bool {
    desktop_candidates()
        .map(|items| items.iter().any(|item| same_path(&item.image, path)))
        .unwrap_or(true)
}

fn desktop_filename(filename: &OsStr) -> bool {
    DESKTOP_NAMES
        .iter()
        .any(|name| filename.eq_ignore_ascii_case(name))
}

fn matches_desktop(path: &Path, aumid: Option<&str>, installs: &[Installation]) -> bool {
    if !path.file_name().is_some_and(desktop_filename) {
        return false;
    }
    // Other apps in the same package (e.g. the taskbar extension) can use the
    // same binary. A positively identified, different AUMID wins over the path.
    if let Some(identifier) = aumid {
        if identifier.eq_ignore_ascii_case(APP_ID) {
            // A standalone CLI can inherit an app context. Verify its image too.
            return path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|dir| dir.eq_ignore_ascii_case("app"))
                && path
                    .parent()
                    .and_then(Path::parent)
                    .and_then(Path::file_name)
                    .and_then(OsStr::to_str)
                    .is_some_and(|s| {
                        let low = s.to_ascii_lowercase();
                        low.starts_with("openai.codex_") && low.ends_with("_2p2nqsd0c76g0")
                    });
        }
        if identifier
            .to_ascii_lowercase()
            .starts_with(&format!("{}!", FAMILY.to_ascii_lowercase()))
        {
            return false;
        }
    }
    installs.iter().any(|item| same_path(&item.image, path))
}

struct Row {
    id: u32,
    parent: u32,
    name: OsString,
}

fn snapshot() -> Result<Vec<Row>> {
    // SAFETY: a successful snapshot owns one handle, closed by OwnedHandle.
    let snapshot = unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error().into());
        }
        OwnedHandle::from_raw_handle(raw)
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut rows = Vec::new();
    // SAFETY: entry is initialized with the required structure size for both calls.
    unsafe {
        check(Process32FirstW(snapshot.as_raw_handle(), &mut entry))?;
    }
    loop {
        let n = entry
            .szExeFile
            .iter()
            .position(|&v| v == 0)
            .unwrap_or(entry.szExeFile.len());
        rows.push(Row {
            id: entry.th32ProcessID,
            parent: entry.th32ParentProcessID,
            name: OsString::from_wide(&entry.szExeFile[..n]),
        });
        if unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) } == 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                break;
            }
            return Err(e.into());
        }
    }
    Ok(rows)
}

fn current_session() -> Result<u32> {
    let mut session = 0;
    unsafe {
        check(ProcessIdToSessionId(process::id(), &mut session))?;
    }
    Ok(session)
}

struct Live {
    id: u32,
    handle: OwnedHandle,
    started: u64,
    image: PathBuf,
}

impl Live {
    fn open(id: u32, expected_session: u32, terminate: bool) -> Result<Option<Self>> {
        let mut session = 0;
        let mut access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
        if terminate {
            access |= PROCESS_TERMINATE;
        }
        // SAFETY: only inspect processes in this desktop session. Vanished
        // processes are common while a desktop application is closing.
        let handle = unsafe {
            if ProcessIdToSessionId(id, &mut session) == 0 {
                let e = io::Error::last_os_error();
                if e.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
                    return Ok(None);
                }
                return Err(e).context("Cannot identify a Desktop session.");
            }
            if session != expected_session {
                return Ok(None);
            }
            let raw = OpenProcess(access, 0, id);
            if raw.is_null() {
                let e = io::Error::last_os_error();
                if e.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
                    return Ok(None);
                }
                return Err(e).context("Could not verify a Desktop process. Close Codex manually.");
            }
            OwnedHandle::from_raw_handle(raw)
        };
        let mut path = vec![0u16; 32768];
        let mut length = path.len() as u32;
        let mut times = [FILETIME::default(); 4];
        let [created, exited, kernel, user] = &mut times;
        unsafe {
            let raw = handle.as_raw_handle();
            if WaitForSingleObject(raw, 0) == WAIT_OBJECT_0 {
                return Ok(None);
            }
            check(GetProcessTimes(raw, created, exited, kernel, user))
                .context("Cannot read the Desktop creation time.")?;
            if QueryFullProcessImageNameW(raw, 0, path.as_mut_ptr(), &mut length) == 0 {
                let e = io::Error::last_os_error();
                if WaitForSingleObject(raw, 0) == WAIT_OBJECT_0 {
                    return Ok(None);
                }
                return Err(e).context("Could not verify the Desktop image.");
            }
        }
        Ok(Some(Self {
            id,
            handle,
            started: ((created.dwHighDateTime as u64) << 32) | u64::from(created.dwLowDateTime),
            image: OsString::from_wide(&path[..length as usize]).into(),
        }))
    }

    fn application_id(&self) -> Option<String> {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let status = unsafe {
            GetApplicationUserModelId(self.handle.as_raw_handle(), &mut len, buf.as_mut_ptr())
        };
        if status != ERROR_SUCCESS || len < 2 || len as usize > buf.len() {
            return None;
        }
        String::from_utf16(&buf[..len as usize - 1]).ok()
    }

    fn exited(&self) -> Result<bool> {
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(io::Error::last_os_error().into()),
        }
    }
}

fn access_denied(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .and_then(io::Error::raw_os_error)
        == Some(ERROR_ACCESS_DENIED as i32)
}

// A process may exit after Toolhelp enumerates it but before the system can
// query its session. On access denied, confirm disappearance or retry exactly
// once against a new snapshot. A persistent denial still aborts the switch.
fn inspect_row<T>(
    entry: &Row,
    mut open: impl FnMut() -> Result<Option<T>>,
    rescan: impl FnOnce() -> Result<Vec<Row>>,
) -> Result<Option<T>> {
    match open() {
        Err(e) if access_denied(&e) => {
            let again = rescan()?;
            if !again.iter().any(|row| {
                row.id == entry.id && row.parent == entry.parent && row.name == entry.name
            }) {
                return Ok(None);
            }
            open()
        }
        result => result,
    }
}
fn inspect_process(row: &Row, session: u32) -> Result<Option<Live>> {
    inspect_row(
        row,
        || Live::open(row.id, session, false),
        || {
            thread::sleep(Duration::from_millis(15));
            snapshot()
        },
    )
}

fn roots(installs: &[Installation], rows: &[Row], session: u32) -> Result<Vec<Live>> {
    let mut found = Vec::new();
    for row in rows.iter().filter(|r| desktop_filename(&r.name)) {
        if let Some(p) =
            inspect_process(row, session).context("Cannot verify a potential Desktop window.")?
            && matches_desktop(&p.image, p.application_id().as_deref(), installs)
        {
            found.push(p);
        }
    }
    Ok(found)
}

fn is_descendant_match(child: &Row, parent_id: u32, parent_start: u64, child_start: u64) -> bool {
    child.parent == parent_id && child.id != parent_id && child_start >= parent_start
}

// A system process can retain the numeric ID of a long-gone parent. The
// current owner of that ID may be Desktop. A protected process cannot be
// opened for GetProcessTimes. On recent 64-bit Windows, corroborate a stale
// link using the OS process sequence numbers, otherwise keep the original
// failure. This fallback never selects a process for termination.
fn sequence_snapshot() -> Option<Vec<u64>> {
    if size_of::<usize>() != 8 {
        return None;
    }
    type Query = unsafe extern "system" fn(i32, *mut std::ffi::c_void, u32, *mut u32) -> i32;
    const BASIC_PROCESS_INFO: i32 = 252;
    const LENGTH_MISMATCH: i32 = 0xc000_0004u32 as i32;
    // SAFETY: ntdll is part of the running process. Resolve the documented
    // NtQuerySystemInformation signature at runtime for OS compatibility.
    let query: Query = unsafe {
        let dll = GetModuleHandleW(wide(OsStr::new("ntdll.dll")).as_ptr());
        if dll.is_null() {
            return None;
        }
        std::mem::transmute(GetProcAddress(
            dll,
            c"NtQuerySystemInformation".as_ptr().cast(),
        )?)
    };
    let mut bytes = 64 * 1024u32;
    for _ in 0..4 {
        let mut words = vec![0u64; (bytes as usize).div_ceil(8)];
        let mut used = 0;
        // SAFETY: the writable, aligned allocation covers the requested size. No
        // embedded pointers or variable-length strings are dereferenced.
        let status = unsafe {
            query(
                BASIC_PROCESS_INFO,
                words.as_mut_ptr().cast(),
                bytes,
                &mut used,
            )
        };
        if status == 0 && used <= bytes && used.is_multiple_of(8) {
            words.truncate(used as usize / 8);
            return Some(words);
        }
        if status != LENGTH_MISMATCH || used > 8 * 1024 * 1024 {
            return None;
        }
        bytes = used.max(bytes * 2);
        if bytes > 8 * 1024 * 1024 {
            return None;
        }
    }
    None
}

fn older_than_parent(mut words: &[u64], parent: u32, child: u32) -> Option<bool> {
    // SYSTEM_BASICPROCESS_INFORMATION, x64. NextEntryOffset is a ULONG
    // followed by padding, two HANDLEs, a sequence and a UNICODE_STRING.
    let (mut parent_seq, mut child_seq) = (None, None);
    loop {
        let header = words.get(..6)?;
        let next = header[0] as u32 as usize;
        let id = u32::try_from(header[1]).ok()?;
        if id == parent && parent_seq.replace(header[3]).is_some() {
            return None;
        }
        if id == child && (header[2] != u64::from(parent) || child_seq.replace(header[3]).is_some())
        {
            return None;
        }
        if next == 0 {
            break;
        }
        if next < 48 || !next.is_multiple_of(8) {
            return None;
        }
        words = words.get(next / 8..)?;
    }
    let child_seq = child_seq?;
    Some(child_seq > 0 && child_seq < parent_seq?)
}

fn include_descendants(group: &mut Vec<Live>, rows: &[Row], session: u32) -> Result<()> {
    let mut known = group.iter().map(|p| p.id).collect::<HashSet<_>>();
    let mut index = 0;
    while index < group.len() {
        let (parent_id, started) = (group[index].id, group[index].started);
        if !group[index].exited()? {
            for entry in rows.iter().filter(|r| r.parent == parent_id) {
                if !known.insert(entry.id) {
                    continue;
                }
                match inspect_process(entry, session) {
                    Ok(Some(child))
                        if is_descendant_match(entry, parent_id, started, child.started) =>
                    {
                        group.push(child)
                    }
                    Ok(_) => (),
                    Err(error) => {
                        if !access_denied(&error)
                            || group[index].exited()?
                            || sequence_snapshot()
                                .and_then(|buf| older_than_parent(&buf, parent_id, entry.id))
                                != Some(true)
                        {
                            return Err(error).context("Cannot verify a process related to Codex. Save work and quit Codex manually.");
                        }
                    }
                }
            }
        }
        index += 1;
    }
    Ok(())
}

struct ClosePlan<'a> {
    group: &'a [Live],
    desktop: &'a HashSet<u32>,
}

fn can_request_close(visible: bool, owned: bool, tool: bool, class: &[u16]) -> bool {
    // Codex can minimize to the tray. Its hidden main Chromium window can
    // still receive a normal close request. Never close an owned prompt or
    // another hidden helper, even when it shares the main executable.
    !owned
        && !tool
        && (visible
            || class
                .iter()
                .copied()
                .eq("Chrome_WidgetWin_1".encode_utf16()))
}

unsafe extern "system" fn send_close(hwnd: HWND, lparam: LPARAM) -> i32 {
    // EnumWindows is synchronous. Process handles stay pinned until the
    // entire shutdown completes, including the hidden-window fallback.
    let plan = unsafe { &*(lparam as *const ClosePlan<'_>) };
    let mut pid = 0;
    unsafe {
        if GetWindowThreadProcessId(hwnd, &mut pid) == 0 || !plan.desktop.contains(&pid) {
            return 1;
        }
        let mut name = [0u16; 96];
        let len = GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
        if !can_request_close(
            IsWindowVisible(hwnd) != 0,
            !GetWindow(hwnd, GW_OWNER).is_null(),
            GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0,
            &name[..len],
        ) {
            return 1;
        }
        let mut current = 0;
        if plan
            .group
            .iter()
            .any(|p| p.id == pid && matches!(p.exited(), Ok(false)))
            && GetWindowThreadProcessId(hwnd, &mut current) != 0
            && current == pid
        {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
    1
}

fn wait_group(group: &[Live], duration: Duration) -> Result<bool> {
    let deadline = Instant::now() + duration;
    let mut delay = Duration::from_millis(10);
    loop {
        let mut all = true;
        for p in group {
            if !p.exited()? {
                all = false;
                break;
            }
        }
        if all {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            return Ok(false);
        }
        thread::sleep(delay);
        delay = (delay * 2).min(Duration::from_millis(100));
    }
}

pub(in crate::platform) fn desktop_running() -> Result<bool> {
    Ok(!roots(&desktop_candidates()?, &snapshot()?, current_session()?)?.is_empty())
}
pub(crate) fn verified_desktop(pid: u32) -> bool {
    let check = || -> Result<bool> {
        let Some(p) = Live::open(pid, current_session()?, false)? else {
            return Ok(false);
        };
        if !p.image.file_name().is_some_and(desktop_filename) {
            return Ok(false);
        }
        Ok(matches_desktop(
            &p.image,
            p.application_id().as_deref(),
            &desktop_candidates()?,
        ))
    };
    check().unwrap_or(false)
}
pub(in crate::platform) fn project_link(uri: &str) -> Result<()> {
    use windows::{
        Win32::{
            System::Com::{
                CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            UI::Shell::{AO_NONE, ApplicationActivationManager, IApplicationActivationManager},
        },
        core::HSTRING,
    };
    ensure!(
        uri.starts_with("codex://threads/new?path=") && uri.len() < 16384,
        "Invalid project link."
    );
    let installs = desktop_candidates()?;
    let app = installs.first().context("Codex Desktop is unavailable.")?;
    // Use the verified Codex package or executable, never another app that
    // might have registered as the handler for this URI scheme.
    if app.store {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            struct Apartment;
            impl Drop for Apartment {
                fn drop(&mut self) {
                    unsafe { CoUninitialize() }
                }
            }
            let _apt = Apartment;
            let manager: IApplicationActivationManager =
                CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)?;
            manager.ActivateApplication(
                &HSTRING::from(APP_ID),
                &HSTRING::from(format!("--single-argument {uri}")),
                AO_NONE,
            )?;
        }
    } else {
        Command::new(&app.image)
            .arg("--single-argument")
            .arg(uri)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
    }
    Ok(())
}

pub fn close_desktop(force: bool) -> Result<bool> {
    let installs = desktop_candidates()?;
    let session = current_session()?;
    let rows = snapshot()?;
    let mut group = roots(&installs, &rows, session)?;
    if group.is_empty() {
        return Ok(false);
    }
    ensure!(
        !installs.is_empty(),
        "Cannot locate the installed Desktop version. Close it manually."
    );
    let ids = group.iter().map(|p| p.id).collect::<HashSet<_>>();
    let application_folders: Vec<_> = group
        .iter()
        .filter_map(|p| p.image.parent().map(Path::to_owned))
        .collect();
    include_descendants(&mut group, &rows, session)?;
    ensure!(
        !group.iter().any(|p| p.id == process::id()),
        "The connector is running under Desktop. Close Desktop manually."
    );
    if let Err(err) = stop_group(&group, &ids, &application_folders, session, force) {
        // Stopping Desktop can succeed while a separate child remains. No
        // credentials have changed yet. Restore the original Desktop session
        // only if the original images have exited and no replacement exists.
        if group
            .iter()
            .filter(|p| ids.contains(&p.id))
            .all(|p| p.exited().unwrap_or(false))
            && roots(&installs, &snapshot()?, session)?.is_empty()
            && reopen_desktop().is_err()
        {
            return Err(err.context("Account unchanged. Open Codex Desktop manually."));
        }
        return Err(err);
    }
    ensure!(
        roots(&installs, &snapshot()?, session)?.is_empty(),
        "Codex reopened during the switch. Account unchanged."
    );
    Ok(true)
}

fn stop_group(
    group: &[Live],
    ids: &HashSet<u32>,
    application_folders: &[PathBuf],
    session: u32,
    force: bool,
) -> Result<()> {
    let plan = ClosePlan {
        group,
        desktop: ids,
    };
    unsafe {
        check(EnumWindows(Some(send_close), &plan as *const _ as LPARAM))?;
    }
    let timeout = if force {
        Duration::from_millis(1100)
    } else {
        Duration::from_secs(8)
    };
    if !wait_group(group, timeout)? {
        ensure!(
            force,
            "Codex is still running. Quit from the tray or finish active tasks, then try again. Account unchanged."
        );
        // Only terminate pinned, same-session Desktop images and their verified
        // bundled children. Do not terminate unrelated shells or user programs.
        // If an external child survives, refuse to install new credentials.
        for process in group {
            if process.exited()?
                || !(ids.contains(&process.id)
                    || application_folders
                        .iter()
                        .any(|dir| process.image.starts_with(dir)))
            {
                continue;
            }
            if let Some(target) = Live::open(process.id, session, true)? {
                ensure!(
                    process.started == target.started && same_path(&process.image, &target.image),
                    "Process identity changed. Account unchanged."
                );
                if unsafe { TerminateProcess(target.handle.as_raw_handle(), 1) } == 0
                    && !target.exited()?
                {
                    bail!("Could not close Codex. Quit it manually. Account unchanged.");
                }
            }
        }
        ensure!(
            wait_group(group, Duration::from_secs(8))?,
            "A Desktop child is still running. Finish or close it manually. Account unchanged."
        );
    }
    Ok(())
}

fn explorer() -> Result<PathBuf> {
    let mut directory = vec![0u16; 32768];
    let size =
        unsafe { GetWindowsDirectoryW(directory.as_mut_ptr(), directory.len() as u32) } as usize;
    ensure!(
        size > 0 && size < directory.len(),
        "Cannot locate the Windows folder."
    );
    Ok(PathBuf::from(OsString::from_wide(&directory[..size])).join("explorer.exe"))
}

pub fn reopen_desktop() -> Result<()> {
    let installs = desktop_candidates()?;
    let app = installs
        .first()
        .context("Codex Desktop was not found after switching.")?;
    let session = current_session()?;
    let mut command = if app.store {
        let mut command = Command::new(explorer()?);
        command.arg(format!(r"shell:AppsFolder\{APP_ID}"));
        command
    } else {
        Command::new(&app.image)
    };
    let _child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    let started = Instant::now();
    let mut delay = Duration::from_millis(25);
    let mut candidate: Option<(Live, Instant)> = None;
    while started.elapsed() < Duration::from_secs(15) {
        // A bootstrap process may exit immediately. Check that the same
        // verified process survives startup before reporting a relaunch.
        if let Some((app, appeared)) = candidate.as_ref() {
            if app.exited()? {
                candidate = None;
            } else if appeared.elapsed() >= Duration::from_millis(170) {
                return Ok(());
            }
        }
        if candidate.is_none() {
            candidate = roots(&installs, &snapshot()?, session)?
                .into_iter()
                .next()
                .map(|app| (app, Instant::now()));
        }
        if candidate.is_some() {
            thread::sleep(Duration::from_millis(35));
        } else {
            thread::sleep(delay);
            delay = (delay * 2).min(Duration::from_millis(200));
        }
    }
    bail!("Open Codex Desktop manually. No new Desktop process appeared.")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recheck_distinguishes_exited_children_from_persistent_denials() -> Result<()> {
        let row = |pid| Row {
            id: pid,
            parent: 7,
            name: "example.exe".into(),
        };
        let deny = || -> Result<Option<u32>> {
            Err(io::Error::from_raw_os_error(ERROR_ACCESS_DENIED as i32).into())
        };
        assert_eq!(inspect_row(&row(12), deny, || Ok(vec![row(14)]))?, None);
        assert!(inspect_row(&row(12), deny, || Ok(vec![row(12)])).is_err());
        let mut first = true;
        let read = || {
            if std::mem::take(&mut first) {
                deny()
            } else {
                Ok(Some(12))
            }
        };
        assert_eq!(inspect_row(&row(12), read, || Ok(vec![row(12)]))?, Some(12));
        assert_eq!(
            inspect_row(&row(12), || Ok(Some(12)), || panic!())?,
            Some(12)
        );
        Ok(())
    }
    #[test]
    fn graceful_close_accepts_hidden_main_but_ignores_helpers_and_prompts() {
        let main = "Chrome_WidgetWin_1".encode_utf16().collect::<Vec<_>>();
        assert!(can_request_close(false, false, false, &main));
        assert!(can_request_close(true, false, false, &main));
        assert!(!can_request_close(false, false, false, &[]));
        assert!(!can_request_close(true, true, false, &main));
        assert!(!can_request_close(true, false, true, &main));
        assert!(!can_request_close(false, false, false, &main[1..]));
    }

    #[test]
    fn sequence_fallback_requires_positive_evidence_of_reuse() {
        let mut data = [48u64, 12, 1, 200, 0, 0, 0, 18, 12, 100, 0, 0];
        assert_eq!(older_than_parent(&data, 12, 18), Some(true));
        assert_eq!(older_than_parent(&data, 12, 19), None);
        assert_eq!(older_than_parent(&data, 20, 18), None);
        assert_eq!(older_than_parent(&data[..10], 12, 18), None);
        for seq in [0, 200, 201] {
            data[9] = seq;
            assert_eq!(older_than_parent(&data, 12, 18), Some(false));
        }
        data[9] = 100;
        data[8] = 21;
        assert_eq!(older_than_parent(&data, 12, 18), None);
        data[8] = 12;
        for next in [4, 40, 49, 1000] {
            data[0] = next;
            assert_eq!(older_than_parent(&data, 12, 18), None);
        }
    }
    #[test]
    #[ignore = "read-only check with Codex Desktop running"]
    fn live_desktop_tree_read_only() -> Result<()> {
        let rows = snapshot()?;
        let session = current_session()?;
        let mut group = roots(&desktop_candidates()?, &rows, session)?;
        let main = group.len();
        ensure!(main > 0, "No Codex Desktop instance.");
        include_descendants(&mut group, &rows, session)?;
        println!(
            "Recognized {main} Desktop images and {} related processes.",
            group.len() - main
        );
        Ok(())
    }
    #[test]
    fn package_update_and_same_name_isolation() {
        let root = Path::new(
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1218.6710.0_x64__2p2nqsd0c76g0",
        );
        let old = root.join("app/ChatGPT.exe");
        let current = [Installation {
            image: PathBuf::from(r"C:\current\app\ChatGPT.exe"),
            store: true,
        }];
        assert!(matches_desktop(&old, Some(APP_ID), &current));
        assert!(!matches_desktop(
            &old,
            Some("OpenAI.Codex_2p2nqsd0c76g0!Skydive"),
            &current
        ));
        assert!(matches_desktop(&current[0].image, None, &current));
        assert!(!matches_desktop(
            Path::new(r"C:\Other\ChatGPT.exe"),
            None,
            &current
        ));
        assert!(!matches_desktop(
            &root.join("app/resources/codex.exe"),
            Some(APP_ID),
            &current
        ));
        assert!(!matches_desktop(
            Path::new(r"C:\Other\codex.exe"),
            Some(APP_ID),
            &current
        ));
        assert_eq!(version(root), [26, 1218, 6710, 0]);
    }
    #[test]
    fn stale_or_independent_children_are_not_included() {
        let row = Row {
            id: 3,
            parent: 2,
            name: "codex.exe".into(),
        };
        assert!(is_descendant_match(&row, 2, 100, 120));
        assert!(!is_descendant_match(&row, 1, 100, 120));
        assert!(!is_descendant_match(&row, 2, 200, 120));
    }
}
