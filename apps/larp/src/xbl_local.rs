//! `LARP_XBL_LOCAL=1` (off by default): Xbox Live answered locally, nothing
//! sent over the network.
//!
//! The title reaches Xbox Live through `libHttpClient.GDK.dll`, which it
//! imports. Before its `HCInitialize` runs, the DLL's own
//! `HCSetHttpCallPerformFunction` gets a perform function of ours, the
//! documented way to replace its HTTP transport: every call the title makes
//! (method, URL, headers, body) is written to `xbl-local.log` beside the
//! data folder's title folders and answered here with `200` and `{}`; no
//! socket is opened. With it `XUserGetTokenAndSignatureAsync` hands out a
//! local token instead of "offline" ([`larp_hle::modules::xuser`]), so the
//! title's Xbox Live code runs at all. Requests to the achievements service
//! go on to `larp_hle::achievements` (`LARP_ACHIEVEMENTS=1`).

use std::ffi::{CStr, c_char, c_void};
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use anyhow::Result;

const DLL: &str = "libHttpClient.GDK.dll";

/// Whether `LARP_XBL_LOCAL=1`.
pub fn on() -> bool {
    std::env::var("LARP_XBL_LOCAL").is_ok_and(|v| v.trim() == "1")
}

type HcInitialize = unsafe extern "system" fn(*mut c_void) -> i32;
type HcSetPerform = unsafe extern "system" fn(Perform, *mut c_void) -> i32;
type Perform = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, u32);
type GetUrl = unsafe extern "system" fn(*mut c_void, *mut *const c_char, *mut *const c_char) -> i32;
type GetBody = unsafe extern "system" fn(*mut c_void, *mut *const u8, *mut u32) -> i32;
type GetNumHeaders = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type GetHeaderAt = unsafe extern "system" fn(*mut c_void, u32, *mut *const c_char, *mut *const c_char) -> i32;
type SetStatus = unsafe extern "system" fn(*mut c_void, u32) -> i32;
type SetBody = unsafe extern "system" fn(*mut c_void, *const u8, usize) -> i32;

/// The DLL's functions this needs, looked up once it is loaded.
struct Hc {
    set_perform: HcSetPerform,
    get_url: GetUrl,
    get_body: GetBody,
    num_headers: GetNumHeaders,
    header_at: GetHeaderAt,
    set_status: SetStatus,
    set_body: SetBody,
}

static ORIGINAL_INIT: OnceLock<usize> = OnceLock::new();
static HC: OnceLock<Option<Hc>> = OnceLock::new();
static LOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();

/// The DLL's exports, found through larp's loader (the title's DLLs are not
/// in the Windows loader's list, so `GetModuleHandle` does not see them).
static EXPORTS: OnceLock<Vec<(&'static str, usize)>> = OnceLock::new();

/// With `LARP_XBL_LOCAL=1`: detours the title's `HCInitialize` import.
/// Without libHttpClient's transport hook nothing is changed (not even the
/// token), so nothing can go out with a local token.
pub fn install(image: &larp_loader::LoadedImage, dlls: &[(String, larp_loader::LoadedImage)]) -> Result<()> {
    if !on() {
        return Ok(());
    }
    const NAMES: [&str; 7] = [
        "HCSetHttpCallPerformFunction",
        "HCHttpCallRequestGetUrl",
        "HCHttpCallRequestGetRequestBodyBytes",
        "HCHttpCallRequestGetNumHeaders",
        "HCHttpCallRequestGetHeaderAtIndex",
        "HCHttpCallResponseSetStatusCode",
        "HCHttpCallResponseSetResponseBodyBytes",
    ];
    let Some((_, dll)) = dlls.iter().find(|(name, _)| name.eq_ignore_ascii_case(DLL)) else {
        tracing::warn!("xbl local: libHttpClient.GDK.dll is not loaded; left as it is");
        return Ok(());
    };
    let found: Vec<(&'static str, usize)> = NAMES.iter().filter_map(|n| dll.export(n).map(|a| (*n, a))).collect();
    if found.len() != NAMES.len() {
        tracing::warn!(found = found.len(), "xbl local: libHttpClient.GDK.dll lacks exports this needs; left as it is");
        return Ok(());
    }
    let _ = EXPORTS.set(found);
    match image.hook_import(DLL, "HCInitialize", hc_initialize as *const () as usize)? {
        Some(original) if original != 0 => {
            let _ = ORIGINAL_INIT.set(original);
            println!("xbl local     Xbox Live answered locally, calls logged to xbl-local.log (LARP_XBL_LOCAL)");
        }
        _ => tracing::warn!("xbl local: the title has no bound HCInitialize import; left as it is"),
    }
    Ok(())
}

fn hc() -> Option<&'static Hc> {
    HC.get_or_init(|| {
        let exports = EXPORTS.get()?;
        let at = |name: &str| exports.iter().find(|(n, _)| *n == name).map(|(_, a)| *a);
        // SAFETY: the DLL's exports, typed as its documented signatures
        // (libHttpClient's httpClient.h / httpProvider.h).
        unsafe {
            Some(Hc {
                set_perform: std::mem::transmute::<usize, HcSetPerform>(at("HCSetHttpCallPerformFunction")?),
                get_url: std::mem::transmute::<usize, GetUrl>(at("HCHttpCallRequestGetUrl")?),
                get_body: std::mem::transmute::<usize, GetBody>(at("HCHttpCallRequestGetRequestBodyBytes")?),
                num_headers: std::mem::transmute::<usize, GetNumHeaders>(at("HCHttpCallRequestGetNumHeaders")?),
                header_at: std::mem::transmute::<usize, GetHeaderAt>(at("HCHttpCallRequestGetHeaderAtIndex")?),
                set_status: std::mem::transmute::<usize, SetStatus>(at("HCHttpCallResponseSetStatusCode")?),
                set_body: std::mem::transmute::<usize, SetBody>(at("HCHttpCallResponseSetResponseBodyBytes")?),
            })
        }
    })
    .as_ref()
}

unsafe extern "system" fn hc_initialize(args: *mut c_void) -> i32 {
    match hc() {
        // SAFETY: the DLL's function; ours stays valid for the process.
        Some(hc) => {
            let hr = unsafe { (hc.set_perform)(perform, std::ptr::null_mut()) };
            if hr >= 0 {
                larp_hle::modules::xuser::use_local_token();
            }
            tracing::info!(hr = format_args!("{hr:#x}"), "xbl local: libHttpClient's transport replaced (nothing leaves the PC)");
        }
        None => tracing::warn!("xbl local: libHttpClient's functions not found; left offline as before"),
    }
    let Some(&original) = ORIGINAL_INIT.get() else {
        tracing::error!("xbl local: no original HCInitialize to call; failing it");
        return 0x8000_4005_u32 as i32;
    };
    // SAFETY: the import this replaced, called as the title would.
    unsafe { std::mem::transmute::<usize, HcInitialize>(original)(args) }
}

fn text(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        // SAFETY: a NUL-terminated string the DLL owns for the call's life.
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}

/// The log stops growing here.
const LOG_MAX: u64 = 4 << 20;
/// Bodies are cut to this in the log.
const BODY_MAX: usize = 4096;

/// Headers whose values carry a token, a cookie or a signature: names only.
fn secret_header(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["cookie", "set-cookie", "authorization", "signature"].contains(&n.as_str()) || n.starts_with("x-xbl")
}

/// `body` cut to [`BODY_MAX`] bytes on a character boundary.
fn cut(body: &str) -> &str {
    let mut end = body.len().min(BODY_MAX);
    while !body.is_char_boundary(end) {
        end -= 1;
    }
    &body[..end]
}

fn log_line(line: &str) {
    let file = LOG.get_or_init(|| {
        let dir = std::env::var_os("LARP_DATA_DIR").map(std::path::PathBuf::from)?;
        let path = dir.parent().unwrap_or(&dir).join("logs").join("xbl-local.log");
        let _ = std::fs::create_dir_all(path.parent()?);
        std::fs::OpenOptions::new().create(true).append(true).open(path).ok().map(Mutex::new)
    });
    if let Some(file) = file {
        let mut f = file.lock().unwrap_or_else(|e| e.into_inner());
        if f.metadata().is_ok_and(|m| m.len() < LOG_MAX) {
            let _ = writeln!(f, "{line}");
        }
    }
}

/// libHttpClient's perform function: log the call and answer it here.
unsafe extern "system" fn perform(call: *mut c_void, block: *mut c_void, _context: *mut c_void, _env: u32) {
    let hr = match hc() {
        Some(hc) => {
            let (mut method, mut url) = (std::ptr::null(), std::ptr::null());
            let (mut body, mut size) = (std::ptr::null(), 0u32);
            let mut headers = 0u32;
            // SAFETY: the call handle libHttpClient passed; out pointers are ours.
            unsafe {
                (hc.get_url)(call, &mut method, &mut url);
                (hc.get_body)(call, &mut body, &mut size);
                (hc.num_headers)(call, &mut headers);
            }
            let mut names = Vec::new();
            for i in 0..headers.min(64) {
                let (mut name, mut value) = (std::ptr::null(), std::ptr::null());
                // SAFETY: as above.
                unsafe { (hc.header_at)(call, i, &mut name, &mut value) };
                let name = text(name);
                // Token and signature headers are local fakes; names only for them.
                let shown = if secret_header(&name) {
                    "<local>".to_owned()
                } else {
                    text(value)
                };
                names.push(format!("{name}: {shown}"));
            }
            let body = if body.is_null() || size == 0 {
                String::new()
            } else {
                // SAFETY: the DLL's body bytes for this call.
                String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(body, size.min(1 << 20) as usize) }).into_owned()
            };
            let (method, url) = (text(method), text(url));
            tracing::info!(method, url, body_bytes = size, "xbl local: call answered locally");
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            if url.contains("achievements.xboxlive.com") {
                larp_hle::achievements::record(&body);
            }
            log_line(&format!("{stamp} {method} {url}\n  headers: {}\n  body: {}", names.join(" | "), cut(&body)));
            // SAFETY: as above; the body is copied by the DLL.
            unsafe {
                (hc.set_status)(call, 200);
                (hc.set_body)(call, b"{}".as_ptr(), 2);
            }
            0
        }
        None => 0x8000_4005_u32 as i32,
    };
    larp_hle::modules::xasync::XAsyncComplete(block.cast(), hr, 0);
}
