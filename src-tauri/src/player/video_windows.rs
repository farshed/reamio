use std::ffi::{c_void, CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

use libmpv2_sys as sys;
use tauri::{Runtime, WebviewWindow};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::CreateSolidBrush;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, RegisterClassExW, SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE,
    WNDCLASSEXW, WS_CHILD, WS_VISIBLE,
};

const CLASS_NAME: *const u16 = windows_sys::w!("ReamioVideo");
const BACKGROUND: u32 = rgb(12, 11, 17);
const VIDEO_OUTPUTS: &CStr = c"gpu-next,gpu";

static HOST: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

pub fn attach<R: Runtime>(window: &WebviewWindow<R>, mpv: *mut sys::mpv_handle) -> Result<(), String> {
    let parent = window.hwnd().map_err(|e| e.to_string())?.0 as HWND;
    let host = create_host(parent)?;
    HOST.store(host, Ordering::Relaxed);
    fit_to_parent(parent, host);

    let wid = CString::new((host as isize).to_string()).map_err(|e| e.to_string())?;
    set_option(mpv, c"wid", &wid)?;
    set_option(mpv, c"vo", VIDEO_OUTPUTS)
}

pub fn set_has_video(_has_video: bool) {}

pub fn refresh<R: Runtime>(window: &WebviewWindow<R>) {
    let host = HOST.load(Ordering::Relaxed);
    if let (false, Ok(parent)) = (host.is_null(), window.hwnd()) {
        fit_to_parent(parent.0 as HWND, host);
    }
}

fn create_host(parent: HWND) -> Result<HWND, String> {
    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: instance,
            hbrBackground: CreateSolidBrush(BACKGROUND),
            lpszClassName: CLASS_NAME,
            ..std::mem::zeroed()
        };
        RegisterClassExW(&class);
        let host = CreateWindowExW(
            0,
            CLASS_NAME,
            ptr::null(),
            WS_CHILD | WS_VISIBLE,
            0,
            0,
            0,
            0,
            parent,
            ptr::null_mut(),
            instance,
            ptr::null(),
        );
        if host.is_null() {
            return Err(format!("could not create the video window: {}", std::io::Error::last_os_error()));
        }
        Ok(host)
    }
}

// mpv's own window lives inside the host and follows its size, so only the host needs resizing.
fn fit_to_parent(parent: HWND, host: HWND) {
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    unsafe {
        if GetClientRect(parent, &mut rect) != 0 {
            SetWindowPos(host, HWND_BOTTOM, 0, 0, rect.right, rect.bottom, SWP_NOACTIVATE);
        }
    }
}

fn set_option(mpv: *mut sys::mpv_handle, name: &CStr, value: &CStr) -> Result<(), String> {
    let code = unsafe { sys::mpv_set_option_string(mpv, name.as_ptr(), value.as_ptr()) };
    if code < 0 {
        return Err(format!("mpv rejected {name:?}: {}", super::mpv::error_string(code)));
    }
    Ok(())
}
