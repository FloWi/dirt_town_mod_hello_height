//! Dirt Town mod: press Ctrl+H to see your height and position.

mod api;
mod ground;
mod message;

use api::{API_VERSION, ApiGetter, MlApi};
use ground::Ground;
use std::ffi::CStr;
use std::sync::OnceLock;

/// Must match the mod's folder and library name.
const ID: &CStr = c"hello_height";

struct Mod {
    ml: &'static MlApi,
    ground: Option<Ground>,
}

static MOD: OnceLock<Mod> = OnceLock::new();

/// The loader calls this once per simulation step. `site` is the game's current site, 0 for none.
extern "C" fn on_tick(site: usize) {
    // A panic must not cross into the game.
    let _ = std::panic::catch_unwind(|| {
        if let Some(m) = MOD.get() {
            tick(m, site);
        }
    });
}

fn tick(m: &Mod, site: usize) {
    if !m.ml.key_pressed(ID, c"say hello") || site == 0 {
        return;
    }
    // SAFETY: `site` was just handed to us by the loader, for this callback.
    let Some(player) = (unsafe { m.ml.player_pos(site) }) else {
        m.ml.toast("hello world! I don't know where I am yet");
        return;
    };
    let [x, y, z] = player;
    // SAFETY: as above.
    let ground = m.ground.and_then(|g| unsafe { g.height(site, x, z) });

    let text = message::hello(player, ground);
    m.ml.toast(&text);
    m.ml.log(ID, &text);
    m.ml.log(ID, &format!("raw: x={x:.3} y={y:.3} z={z:.3}, ground()={ground:?}"));
}

/// # Safety
/// `get` must be the loader's `ModLoaderApi`.
unsafe fn start(get: ApiGetter) -> bool {
    let Some(ml) = (unsafe { get(API_VERSION).as_ref() }) else { return false };
    if ml.version < API_VERSION {
        return false;
    }
    let ground = Ground::find(ml);
    match &ground {
        Ok(_) => ml.log(ID, "found the game's ground()"),
        Err(why) => ml.log(ID, &format!("ground() is off: {why}")),
    }
    MOD.set(Mod { ml, ground: ground.ok() }).is_ok() && ml.on_tick(ID, on_tick)
}

#[cfg(windows)]
mod entry {
    use super::*;
    use std::ffi::{c_char, c_void};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleFileNameW(module: *mut c_void, out: *mut u16, len: u32) -> u32;
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    /// The loader is the version.dll next to the game. Windows' own version.dll may be loaded too,
    /// so look it up by its full path.
    fn loader() -> Option<ApiGetter> {
        let mut exe = [0u16; 1024];
        let len = unsafe { GetModuleFileNameW(std::ptr::null_mut(), exe.as_mut_ptr(), exe.len() as u32) } as usize;
        if len == 0 || len >= exe.len() {
            return None;
        }
        let dir = exe[..len].iter().rposition(|&c| c == u16::from(b'\\'))? + 1;
        let path: Vec<u16> = exe[..dir].iter().copied().chain("version.dll\0".encode_utf16()).collect();
        unsafe {
            let module = GetModuleHandleW(path.as_ptr());
            if module.is_null() {
                return None;
            }
            let get = GetProcAddress(module, c"ModLoaderApi".as_ptr());
            (!get.is_null()).then(|| std::mem::transmute::<*mut c_void, ApiGetter>(get))
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn DllMain(_: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
        const DLL_PROCESS_ATTACH: u32 = 1;
        if reason == DLL_PROCESS_ATTACH {
            let _ = std::panic::catch_unwind(|| loader().is_some_and(|get| unsafe { start(get) }));
        }
        1
    }
}

#[cfg(target_os = "macos")]
mod entry {
    use super::*;
    use std::ffi::{c_char, c_int, c_void};

    unsafe extern "C" {
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

    #[unsafe(no_mangle)]
    pub extern "C" fn MLModInit() -> c_int {
        let started = std::panic::catch_unwind(|| unsafe {
            let get = dlsym(RTLD_DEFAULT, c"ModLoaderApi".as_ptr());
            !get.is_null() && start(std::mem::transmute::<*mut c_void, ApiGetter>(get))
        });
        c_int::from(started.unwrap_or(false))
    }
}
