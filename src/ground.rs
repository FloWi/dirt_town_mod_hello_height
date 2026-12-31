//! The pointer part: calling the game's own terrain function, `float ground(Site*, float x, float z)`.
//!
//! The game does not export it, so we need its address: where the executable was loaded, plus a fixed
//! offset. The offset is only right for one exact build, which is checked twice before the first call:
//! by the build id, and by comparing the function's first bytes.

use crate::api::MlApi;

type GroundFn = unsafe extern "C" fn(site: usize, x: f32, z: f32) -> f32;

struct Address {
    game_id: &'static str,
    offset: usize,
    starts_with: &'static [u8],
}

// 8bc760ee0dcf is Steam build 27535554 (Dirt Town 0.2.0). After a game update, add a row for the new build
// at the top: scripts/game-builds.sh reads these tables, and the first build ends up in the download's name.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const KNOWN: &[Address] = &[Address {
    game_id: "8bc760ee0dcf", // the Mac loader reports this only for UUID CF5E3BC2-...
    offset: 0x8BC700,
    starts_with: &[
        0x08, 0x14, 0x40, 0x91, 0x09, 0x10, 0x6a, 0xb9, 0x23, 0x01, 0x22, 0x1e, 0x02, 0xa4, 0x77, 0xbd,
    ],
}];

#[cfg(all(windows, target_arch = "x86_64"))]
const KNOWN: &[Address] = &[Address {
    game_id: "8bc760ee0dcf",
    offset: 0xD19D00,
    starts_with: &[0xc5, 0xe0, 0x57, 0xdb, 0x44, 0x8b, 0x81, 0x20, 0x2c, 0x00, 0x00],
}];

#[derive(Clone, Copy)]
pub struct Ground(GroundFn);

impl Ground {
    /// Finds the function, or says why it cannot be used.
    pub fn find(ml: &MlApi) -> Result<Self, String> {
        let id = ml.game_id();
        let known = KNOWN
            .iter()
            .find(|a| a.game_id == id)
            .ok_or_else(|| format!("no address for game build '{id}'"))?;
        if ml.game.is_null() {
            return Err("the loader gave no image base".into());
        }
        // SAFETY: the build id matched, so this offset lies inside the loaded game's code.
        let code = unsafe { ml.game.add(known.offset) };
        let bytes = unsafe { std::slice::from_raw_parts(code, known.starts_with.len()) };
        if bytes != known.starts_with {
            return Err(format!("unexpected code at {:#x}", known.offset));
        }
        // SAFETY: build and bytes both match the function with this signature.
        Ok(Self(unsafe { std::mem::transmute::<*const u8, GroundFn>(code) }))
    }

    /// Terrain height in metres at a world position.
    ///
    /// # Safety
    /// `site` must be the value the loader passed to the callback that is running now.
    pub unsafe fn height(self, site: usize, x: f64, z: f64) -> Option<f64> {
        let y = unsafe { (self.0)(site, x as f32, z as f32) };
        y.is_finite().then_some(f64::from(y))
    }
}
