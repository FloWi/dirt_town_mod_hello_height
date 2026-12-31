//! The part of the loader's C interface (`MLApi` in sdk/modloader.h) that this mod uses.

use std::ffi::{CStr, CString, c_char, c_int, c_void};

/// We ask for version 3, the first one with `game_id`. Newer loaders still serve it.
pub const API_VERSION: c_int = 3;
pub const ML_TICK: c_int = 1;

/// Order and types must match the header exactly. Fields we never call are plain pointers.
#[repr(C)]
pub struct MlApi {
    pub version: c_int,
    pub loader_version: *const c_char,
    /// Where the game's executable starts in memory.
    pub game: *const u8,
    /// printf-style, so it has to be declared variadic: Apple's arm64 ABI passes those arguments differently.
    log: unsafe extern "C" fn(*const c_char, *const c_char, ...),
    subscribe: unsafe extern "C" fn(*const c_char, c_int, *mut c_void) -> c_int,
    key_held: *const c_void,
    key_pressed: unsafe extern "C" fn(*const c_char, *const c_char) -> c_int,
    key_name: *const c_void,
    setting: *const c_void,
    set_setting: *const c_void,
    card: *const c_void,
    toast: unsafe extern "C" fn(*const c_char),
    free_mouse: *const c_void,
    imgui: *const c_void,
    notice_bottom: *const c_void,
    controlled: *const c_void,
    player_pos: unsafe extern "C" fn(usize, *mut f64) -> c_int,
    machine_name: *const c_void,
    // version 2
    hook_call: *const c_void,
    // version 3
    game_id: *const c_char,
}

// The loader fills the table once and never changes it while mods run.
unsafe impl Sync for MlApi {}
unsafe impl Send for MlApi {}

pub type ApiGetter = unsafe extern "C" fn(c_int) -> *const MlApi;

/// Safe wrappers. They rely on one promise, made where the table is obtained:
/// it comes from the loader and has at least `API_VERSION`.
impl MlApi {
    pub fn log(&self, id: &CStr, text: &str) {
        let Ok(text) = CString::new(text) else { return };
        // "%s" keeps any % in the text from being read as a format.
        unsafe { (self.log)(id.as_ptr(), c"%s".as_ptr(), text.as_ptr()) }
    }

    pub fn toast(&self, text: &str) {
        let Ok(text) = CString::new(text) else { return };
        unsafe { (self.toast)(text.as_ptr()) }
    }

    pub fn on_tick(&self, id: &CStr, callback: extern "C" fn(usize)) -> bool {
        unsafe { (self.subscribe)(id.as_ptr(), ML_TICK, callback as *mut c_void) != 0 }
    }

    pub fn key_pressed(&self, id: &CStr, setting: &CStr) -> bool {
        unsafe { (self.key_pressed)(id.as_ptr(), setting.as_ptr()) != 0 }
    }

    /// World position `[x, y, z]` in metres, y up.
    ///
    /// # Safety
    /// `site` must be the value the loader passed to the callback that is running now.
    pub unsafe fn player_pos(&self, site: usize) -> Option<[f64; 3]> {
        let mut xyz = [0.0; 3];
        let ok = unsafe { (self.player_pos)(site, xyz.as_mut_ptr()) } != 0;
        (ok && xyz.iter().all(|v| v.is_finite())).then_some(xyz)
    }

    pub fn game_id(&self) -> &str {
        if self.game_id.is_null() {
            return "";
        }
        unsafe { CStr::from_ptr(self.game_id) }.to_str().unwrap_or("")
    }
}
