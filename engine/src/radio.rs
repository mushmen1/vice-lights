//! The car radio's own sound, taken inside the game before it is mixed with engines, shots and voices.
//! Where it is was found by c4k3ss/GTA-VI-Spotify-Radio (MIT) for game build 1.0.2.1: the function that decodes a
//! station's wave is slot 0 of the wave player's vtable. Ours calls the game's, then copies what it decoded.
//! The game's sound is never changed. On any other build, or with that slot taken by another mod, nothing is done.
use std::ffi::c_void;
use std::io::Write;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicUsize, Ordering};

const TIMESTAMP: u32 = 0x6AF7_83D4;
const VT_WAVE_PLAYER: usize = 0x65f4e20;
const FN_GENERATE: usize = 0x34eb0;
const G_OUT: usize = 0xa923120;
const G_AUDIO: usize = 0xa924088;
const RADIO: usize = 0xab5cdf8;
const RADIO_VTABLE: usize = 0x61da110;
const MEDIA_VOLUME: usize = 0x9F15E98;
/// The game mixes at this rate, in blocks of `FRAMES`.
pub const RATE: f64 = 48000.0;
const FRAMES: usize = 256;
const RING: usize = 1 << 15;
const NONE: u16 = 0xffff;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetLocalTime(now: *mut [u16; 8]);
    fn ReadProcessMemory(p: *mut c_void, from: *const c_void, to: *mut c_void, n: usize, got: *mut usize) -> i32;
    fn VirtualProtect(at: *const c_void, n: usize, protect: u32, old: *mut u32) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(m: *mut c_void, name: *mut u16, n: u32) -> u32;
}

static IMAGE: AtomicUsize = AtomicUsize::new(0);
static WANTED: AtomicU16 = AtomicU16::new(NONE);
static SAMPLES: [[AtomicU32; 2]; RING] = [const { [const { AtomicU32::new(0) }; 2] }; RING];
static WRITTEN: AtomicUsize = AtomicUsize::new(0);
static TICK: AtomicU32 = AtomicU32::new(u32::MAX);
static CHOSEN: AtomicUsize = AtomicUsize::new(0);
static INSTALL: OnceLock<bool> = OnceLock::new();
/// The game has called our function, for whatever it plays: so the copy works.
static CALLED: AtomicBool = AtomicBool::new(false);
/// The game's radio is on and audible, as it says itself, and its sound comes.
static PLAYING: AtomicBool = AtomicBool::new(false);
static COMES: AtomicBool = AtomicBool::new(false);

/// What is known of the radio's sound right now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    Comes,
    /// The copy works and the game says that the radio plays, but it decodes nothing of it.
    Silent,
    Unknown,
    /// It cannot be heard here at all.
    Never,
}

pub fn sound() -> Sound {
    match () {
        () if INSTALL.get() == Some(&false) => Sound::Never,
        () if COMES.load(Ordering::Relaxed) => Sound::Comes,
        () if CALLED.load(Ordering::Relaxed) && PLAYING.load(Ordering::Relaxed) => Sound::Silent,
        () => Sound::Unknown,
    }
}

/// What `listen_radio` found out.
pub fn found(playing: bool, comes: bool) {
    PLAYING.store(playing, Ordering::Relaxed);
    COMES.store(comes, Ordering::Relaxed);
}

/// Keeps the lights from a station until it is to be heard. The first time the player gets into a vehicle the game can
/// say that its radio is on while it is off. A pause in what plays is none of this: it only counts until the first sound.
#[derive(Default)]
pub struct Gate {
    /// Since when the game says so, and since when nothing at all is known of the sound.
    since: Option<f64>,
    unknown: f64,
    open: bool,
}

impl Gate {
    /// Once a frame. `on`: the game says that the radio is on, and the lights go by its own sound.
    pub fn waits(&mut self, now: f64, on: bool, paused: bool, sound: Sound) -> bool {
        if !on {
            *self = Self::default();
            return false;
        }
        let first = self.since.is_none();
        let since = *self.since.get_or_insert(now);
        if first || paused || sound != Sound::Unknown {
            self.unknown = now; // a paused game plays nothing
        }
        let open = match sound {
            Sound::Comes | Sound::Never => true,
            Sound::Silent => false,
            Sound::Unknown => now - self.unknown > 20.0, // believed after a while, or a fault here would keep the lights dark
        };
        if first && !open {
            note(&format!("{now:.1} s: the game says that the radio is on, the lights wait for its sound"));
        } else if open && !self.open && now > since {
            note(&format!("{now:.1} s: the lights show the station after {:.1} s, sound: {sound:?}", now - since));
        }
        self.open |= open;
        !self.open
    }
}

fn read<T: Copy + Default>(at: usize) -> Option<T> {
    let mut value = T::default();
    let mut got = 0;
    let n = size_of::<T>();
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const c_void, (&raw mut value).cast(), n, &mut got) };
    (ok != 0 && got == n).then_some(value)
}

/// Whether the .log files are written.
pub static LOGS: AtomicBool = AtomicBool::new(true);

/// A line in RadioCapture.log beside this module.
pub fn note(text: &str) {
    if !LOGS.load(Ordering::Relaxed) {
        return;
    }
    static FILE: OnceLock<Option<std::sync::Mutex<std::fs::File>>> = OnceLock::new();
    static LINES: AtomicU32 = AtomicU32::new(0);
    let lines = LINES.fetch_add(1, Ordering::Relaxed);
    if lines > 5000 {
        return; // a small file, however long somebody plays
    }
    let file = FILE.get_or_init(|| {
        let mut module = std::ptr::null_mut();
        // 0x4: the module this address is in; 0x2: without counting it
        unsafe { GetModuleHandleExW(0x4 | 0x2, note as *const () as *const u16, &mut module) };
        let mut name = [0u16; 600];
        let n = unsafe { GetModuleFileNameW(module, name.as_mut_ptr(), 600) };
        let path = std::path::PathBuf::from(String::from_utf16_lossy(&name[..n as usize]));
        std::fs::File::create(path.parent()?.join("RadioCapture.log")).ok().map(std::sync::Mutex::new)
    });
    if let Some(file) = file {
        let mut now = [0u16; 8];
        unsafe { GetLocalTime(&mut now) };
        let mut file = crate::lock(file);
        if lines == 0 {
            let _ = writeln!(file, "Vice Lights {}", crate::VERSION);
        }
        // the time of day, to lay it beside RadioStations.log
        let _ = writeln!(file, "{:02}:{:02}:{:02}.{}  {text}", now[4], now[5], now[6], now[7] / 100);
    }
}

/// Whether this is the game this was made for.
fn game() -> Option<usize> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    let pe = read::<u32>(base + 0x3c)? as usize;
    (read::<u32>(base + pe + 8)? == TIMESTAMP).then_some(base)
}

/// Puts the copy in, once. False when it cannot be done here.
pub fn install() -> bool {
    if let Some(&done) = INSTALL.get() {
        return done;
    }
    // Not the game (the settings program): nothing to say
    let Some(base) = game() else { return *INSTALL.get_or_init(|| false) };
    *INSTALL.get_or_init(|| {
        let slot = base + VT_WAVE_PLAYER;
        if read::<usize>(slot) != Some(base + FN_GENERATE) {
            note("not installed: the audio player is not as expected, or another mod has it");
            return false;
        }
        let mut module = std::ptr::null_mut();
        // the game will call into this module from now on: it must never be unloaded (0x4 by address, 0x1 pin)
        if unsafe { GetModuleHandleExW(0x4 | 0x1, generate as *const () as *const u16, &mut module) } == 0 {
            note("not installed: could not keep the module loaded");
            return false;
        }
        IMAGE.store(base, Ordering::SeqCst);
        let mut old = 0;
        if unsafe { VirtualProtect(slot as *const c_void, 8, 0x04, &mut old) } == 0 {
            note("not installed: the memory cannot be written");
            return false;
        }
        unsafe { (slot as *mut usize).write_volatile(generate as *const () as usize) };
        let mut was = 0;
        unsafe { VirtualProtect(slot as *const c_void, 8, old, &mut was) };
        note("installed");
        true
    })
}

unsafe extern "system" fn generate(player: usize) -> usize {
    let base = IMAGE.load(Ordering::Relaxed);
    let original: unsafe extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(base + FN_GENERATE) };
    let result = unsafe { original(player) };
    CALLED.store(true, Ordering::Relaxed);
    if result & 0xff != 0 {
        unsafe { copy(base, player) };
    }
    result
}

/// On the game's sound thread: no locks, no memory asked for.
unsafe fn copy(base: usize, player: usize) {
    let wanted = WANTED.load(Ordering::Relaxed);
    let at = |address: usize| unsafe { (address as *const usize).read_unaligned() };
    let short = |address: usize| unsafe { (address as *const u16).read_unaligned() };
    if wanted == NONE || short(player + 0x34) != wanted {
        return;
    }
    let (out, audio) = (at(base + G_OUT), at(base + G_AUDIO));
    if out == 0 || audio == 0 {
        return;
    }
    let buffers = at(out + 0x28);
    if buffers == 0 {
        return;
    }
    // Several players can play one station: stay with one, so the sound is not pieced together from two,
    // and take another only when it has been silent for a tick
    let tick = unsafe { ((audio + 0x1548) as *const u32).read_unaligned() };
    let last = TICK.load(Ordering::Acquire);
    if tick == last || (CHOSEN.load(Ordering::Relaxed) != player && tick.wrapping_sub(last) <= 1) {
        return;
    }
    if TICK.compare_exchange(last, tick, Ordering::AcqRel, Ordering::Relaxed).is_err() {
        return;
    }
    CHOSEN.store(player, Ordering::Relaxed);
    let channels = short(player + 0x78).min(8) as usize;
    let mut slots = (0..channels).map(|i| short(player + 0x08 + 2 * i)).filter(|&s| s != NONE);
    let Some(left) = slots.next() else { return };
    let right = slots.next().unwrap_or(left);
    let from = WRITTEN.load(Ordering::Relaxed);
    for (side, slot) in [left, right].into_iter().enumerate() {
        let source = (buffers + slot as usize * 0x400) as *const f32;
        for k in 0..FRAMES {
            SAMPLES[(from + k) % RING][side].store(unsafe { source.add(k).read() }.to_bits(), Ordering::Relaxed);
        }
    }
    WRITTEN.store(from + FRAMES, Ordering::Release);
}

/// Looks which station plays and follows it. False while there is nothing to hear: no radio, or its volume is 0.
pub fn follow() -> bool {
    let base = IMAGE.load(Ordering::Relaxed);
    let station = || {
        let radio = read::<usize>(base + RADIO).filter(|&r| read::<usize>(r) == Some(base + RADIO_VTABLE))?;
        let current = read::<usize>(radio + 0xF60).filter(|&s| s != 0)?;
        (read::<u8>(radio + 0x1000)? == 1).then(|| read::<u16>(current + 8))?
    };
    let id = station().filter(|_| read::<i32>(base + MEDIA_VOLUME) != Some(0)).unwrap_or(NONE);
    WANTED.store(id, Ordering::Relaxed);
    id != NONE
}

/// Stops copying.
pub fn rest() {
    found(false, false);
    WANTED.store(NONE, Ordering::Relaxed);
}

pub fn written() -> usize {
    WRITTEN.load(Ordering::Acquire)
}

/// The samples from `from` on, one window for each side.
pub fn window(from: usize, left: &mut [f64], right: &mut [f64]) {
    for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
        let sample = &SAMPLES[(from + i) % RING];
        let value = |s: &AtomicU32| Some(f64::from(f32::from_bits(s.load(Ordering::Relaxed)))).filter(|v| v.is_finite()).unwrap_or(0.0);
        (*l, *r) = (value(&sample[0]), value(&sample[1]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_station_shows_once_it_is_to_be_heard() {
        LOGS.store(false, Ordering::Relaxed);
        let mut gate = Gate::default();
        let mut step = |now: f64, on: bool, sound: Sound| gate.waits(now, on, false, sound);
        // the game says on, and nothing comes, however long: it is off
        assert!(step(0.0, true, Sound::Unknown) && step(0.1, true, Sound::Silent) && step(8.0, true, Sound::Silent) && step(600.0, true, Sound::Silent));
        // it comes, and a pause changes nothing any more
        assert!(!step(601.0, true, Sound::Comes) && !step(602.0, true, Sound::Silent) && !step(700.0, true, Sound::Unknown));
        // off and on again: from the start
        assert!(!step(701.0, false, Sound::Unknown) && step(702.0, true, Sound::Silent) && !step(702.2, true, Sound::Comes));
        assert!(!step(703.0, false, Sound::Unknown));
        // where it cannot be heard the game is believed: at once, or after a while when nobody knows why
        assert!(!step(704.0, true, Sound::Never) && !step(705.0, false, Sound::Never));
        assert!(step(710.0, true, Sound::Unknown) && step(729.0, true, Sound::Unknown) && !step(731.0, true, Sound::Unknown));
        // a paused game tells nothing: that time does not count
        let mut gate = Gate::default();
        assert!(gate.waits(0.0, true, false, Sound::Silent) && gate.waits(300.0, true, true, Sound::Unknown) && gate.waits(301.0, true, false, Sound::Unknown));
        assert!(gate.waits(302.0, true, false, Sound::Silent) && !gate.waits(303.0, true, false, Sound::Comes));
    }
}
