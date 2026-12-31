//! Whether the radio of the player's vehicle really plays. The game's own function tells of its switch, and that can be
//! on in a parked car while nothing is to be heard yet.
//!
//! That the radio has a state of its own beside its switch, and where it is, was found by
//! c4k3ss/GTA-VI-Spotify-Radio (asi/src/game.rs, MIT) for build 1.0.2.1. Nothing is written, and one function called,
//! that only looks something up. In another build the switch counts.
use std::ffi::c_void;

/// When the game was built, by its own header.
const TIMESTAMP: u32 = 0x6AF7_83D4;
/// The game's radio, and what it begins with.
const RADIO: usize = 0x0AB5_CDF8;
const VTABLE: usize = 0x061D_A110;
/// The vehicle the player sits in, as the radio's object has it, and what its radio does.
const VEHICLE: usize = 0xF90;
const STATE: usize = 0x38C;
/// The game's own way from a vehicle to its radio: the vehicle, a 1, a 0. With how it begins, to be sure it is that.
const RADIO_OF: (usize, [u8; 78]) = (0x64_3E10, [
    0x48, 0x83, 0xec, 0x28, 0x48, 0x85, 0xc9, 0x75, 0x07, 0x31, 0xc0, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0xf6, 0xc2, 0x01, 0x74, 0xf4, 0x45, 0x84, 0xc0, 0x75, 0x34,
    0x8b, 0x89, 0x9c, 0x00, 0x00, 0x00, 0xe8, 0xeb, 0xf2, 0x78, 0x04, 0x48, 0x85, 0xc0, 0x74, 0xdf, 0x48, 0x8b, 0x10, 0x48, 0x89, 0xc1, 0xff, 0x92, 0x60, 0x01,
    0x00, 0x00, 0x48, 0x89, 0xc1, 0xba, 0xb7, 0xe5, 0x24, 0x6e, 0xe8, 0x1d, 0x5e, 0x79, 0x04, 0x48, 0x85, 0xc0, 0x74, 0xc1, 0x48, 0x83, 0xc0, 0x70, 0xeb, 0xbd,
]);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn ReadProcessMemory(p: *mut c_void, from: *const c_void, to: *mut c_void, n: usize, got: *mut usize) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

/// Reads without a crash where nothing is.
fn bytes<const N: usize>(at: usize) -> Option<[u8; N]> {
    let (mut out, mut got) = ([0; N], 0);
    let ok = at > 0xFFFF && unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const c_void, out.as_mut_ptr().cast(), N, &mut got) } != 0;
    (ok && got == N).then_some(out)
}
fn number(at: usize) -> Option<u32> {
    bytes(at).map(u32::from_le_bytes)
}
fn address(at: usize) -> Option<usize> {
    bytes(at).map(u64::from_le_bytes).map(|a| a as usize).filter(|a| *a != 0)
}

/// What the radio of the player's vehicle does, whatever its switch says: 2 it plays, 0 it does not, 5 it has no
/// station; the game stops its sound with 0 and 5 only. -1 while there is none, as right after getting in. None where
/// that cannot be read at all. Only on the tick thread.
pub fn state() -> Option<i64> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    number(base + number(base + 0x3C)? as usize + 8).filter(|stamp| *stamp == TIMESTAMP)?;
    bytes::<78>(base + RADIO_OF.0).filter(|code| *code == RADIO_OF.1)?;
    let radio_of: unsafe extern "system" fn(usize, u32, u32) -> usize = unsafe { std::mem::transmute(base + RADIO_OF.0) };
    let radio = address(base + RADIO).filter(|at| address(*at) == Some(base + VTABLE));
    let at = radio.and_then(|r| address(r + VEHICLE)).map_or(0, |vehicle| unsafe { radio_of(vehicle, 1, 0) });
    if at == 0 {
        return Some(-1);
    }
    number(at + STATE).filter(|state| *state < 16).map(i64::from)
}
