//! The car radio's own sound, taken inside the game before it is mixed with engines, shots and voices.
//! Where it is was found by c4k3ss/GTA-VI-Spotify-Radio (MIT) for game build 1.0.2.1: the function that decodes a
//! station's wave is slot 0 of the wave player's vtable. Ours calls the game's, then copies what it decoded.
//! The game's sound is never changed. On any other build, or with that slot taken by another mod, nothing is done.
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use std::time::{Duration, Instant};

use vice_lights_core::game::{Music, instead};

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
/// Instead of a number: whatever has one and is no station.
const ANY_MIX: u16 = 0xfffe;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn ReadProcessMemory(p: *mut c_void, from: *const c_void, to: *mut c_void, n: usize, got: *mut usize) -> i32;
    fn VirtualProtect(at: *const c_void, n: usize, protect: u32, old: *mut u32) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
}

static IMAGE: AtomicUsize = AtomicUsize::new(0);
static WANTED: AtomicU16 = AtomicU16::new(NONE);
/// What may play instead, in a bar with a jukebox: whichever of the two does is followed.
static INSTEAD: AtomicU16 = AtomicU16::new(NONE);
static SAMPLES: [[AtomicU32; 2]; RING] = [const { [const { AtomicU32::new(0) }; 2] }; RING];
static WRITTEN: AtomicUsize = AtomicUsize::new(0);
static TICK: AtomicU32 = AtomicU32::new(u32::MAX);
static CHOSEN: AtomicUsize = AtomicUsize::new(0);
static INSTALL: OnceLock<Result<(), &'static str>> = OnceLock::new();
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
        () if INSTALL.get().is_some_and(Result::is_err) => Sound::Never,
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
    on: bool,
    /// Since when nothing at all is known of the sound.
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
        let first = !self.on;
        self.on = true;
        if first || paused || sound != Sound::Unknown {
            self.unknown = now; // a paused game plays nothing
        }
        let open = match sound {
            Sound::Comes | Sound::Never => true,
            Sound::Silent => false,
            Sound::Unknown => now - self.unknown > 20.0, // believed after a while, or a fault here would keep the lights dark
        };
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

/// Whether this is the game this was made for.
fn game() -> Option<usize> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    let pe = read::<u32>(base + 0x3c)? as usize;
    (read::<u32>(base + pe + 8)? == TIMESTAMP).then_some(base)
}

/// Puts the copy in, once. Why not, when it cannot be done here: then nothing else is listened to in its place, or
/// nobody could tell whether it works.
pub fn install() -> Result<(), &'static str> {
    *INSTALL.get_or_init(put_in)
}

fn put_in() -> Result<(), &'static str> {
    let base = game().ok_or("this is another version of the game, the mod has to be adapted to it")?;
    let slot = base + VT_WAVE_PLAYER;
    if read::<usize>(slot) != Some(base + FN_GENERATE) {
        return Err("the audio player is not as expected, or another mod has it");
    }
    let mut module = std::ptr::null_mut();
    // the game will call into this module from now on: it must never be unloaded (0x4 by address, 0x1 pin)
    if unsafe { GetModuleHandleExW(0x4 | 0x1, generate as *const () as *const u16, &mut module) } == 0 {
        return Err("could not keep the module loaded");
    }
    IMAGE.store(base, Ordering::SeqCst);
    let mut old = 0;
    if unsafe { VirtualProtect(slot as *const c_void, 8, 0x04, &mut old) } == 0 {
        return Err("the memory cannot be written");
    }
    unsafe { (slot as *mut usize).write_volatile(generate as *const () as usize) };
    let mut was = 0;
    unsafe { VirtualProtect(slot as *const c_void, 8, old, &mut was) };
    Ok(())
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
    let sound = short(player + 0x34);
    let own = follows(sound, wanted, INSTEAD.load(Ordering::Relaxed));
    if !own && !(STANDS_IN.load(Ordering::Relaxed) && is_mix(sound)) {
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
    // Several players can play one station: stay with one, so the sound is not pieced together from two. With the radio
    // another is taken only when it has been silent for a tick, in a club the loudest
    let tick = unsafe { ((audio + 0x1548) as *const u32).read_unaligned() };
    let last = TICK.load(Ordering::Acquire);
    let place = PLACE.load(Ordering::Relaxed);
    if place != 0 {
        if !heard_in_place(own, tick) || !CLUB.leads(&CHOSEN, player, unsafe { power(buffers, player) }, tick, place == MIXES || !own) {
            return;
        }
    } else if !own {
        return; // the player has just left
    } else if CHOSEN.load(Ordering::Relaxed) != player && tick.wrapping_sub(last) <= 1 {
        return;
    }
    if tick == last {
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

fn follows(sound: u16, wanted: u16, other: u16) -> bool {
    sound != NONE && (sound == wanted || sound == other || wanted == ANY_MIX && is_mix(sound))
}

/// How loud a player is in this block, as power.
unsafe fn power(buffers: usize, player: usize) -> f32 {
    let short = |address: usize| unsafe { (address as *const u16).read_unaligned() };
    let channels = short(player + 0x78).min(8) as usize;
    let Some(slot) = (0..channels).map(|i| short(player + 0x08 + 2 * i)).find(|&s| s != NONE) else { return 0.0 };
    let source = (buffers + slot as usize * 0x400) as *const f32;
    (0..FRAMES).step_by(4).map(|k| unsafe { source.add(k).read() }).map(|v| if v.is_finite() { v * v } else { 0.0 }).sum::<f32>() / (FRAMES / 4) as f32
}

/// The players that give the music of the club, with how loud each has been. Upstairs in The Vault the cheers of the crowd
/// and the smoke machines come under the number of the music (each was heard alone in the game), and where a song goes over
/// into the next both play for some seconds.
struct Players([Player; 8]);
struct Player {
    player: AtomicUsize,
    /// When it last gave something, and since when it has been louder than the one that is followed, 0: it is not.
    tick: AtomicU32,
    since: AtomicU32,
    strong: AtomicU32,
}
static CLUB: Players = Players([const { Player { player: AtomicUsize::new(0), tick: AtomicU32::new(0), since: AtomicU32::new(0), strong: AtomicU32::new(0) } }; 8]);
/// A second of the game's sound.
const SECOND: u32 = 188;

impl Players {
    /// Whether this one is to be followed now. `mixes`: the music is remembered for longer, so that a cheer in a quiet part
    /// of it does not take its place.
    fn leads(&self, chosen: &AtomicUsize, player: usize, power: f32, tick: u32, mixes: bool) -> bool {
        let old = |p: &Player| tick.wrapping_sub(p.tick.load(Ordering::Relaxed));
        // the game counts each block once, and may do so on several threads: one just ahead is not old
        let there = |p: &Player| old(p) <= 2 || old(p) > u32::MAX / 2;
        let find = |player: usize| self.0.iter().find(|p| p.player.load(Ordering::Relaxed) == player);
        let me = find(player).or_else(|| {
            let free = self.0.iter().find(|p| p.player.load(Ordering::Relaxed) == 0 || !there(p) && old(p) > SECOND)?;
            let was = free.player.load(Ordering::Relaxed);
            free.player.compare_exchange(was, player, Ordering::AcqRel, Ordering::Relaxed).ok()?;
            free.strong.store(0, Ordering::Relaxed);
            free.since.store(0, Ordering::Relaxed);
            Some(free)
        });
        let Some(me) = me else { return chosen.load(Ordering::Relaxed) == player };
        let strong = |p: &Player| f32::from_bits(p.strong.load(Ordering::Relaxed));
        let was = strong(me);
        let seconds = if power > was { 0.5 } else if mixes { 15.0 } else { 1.0 };
        let now = was + (power - was) / (seconds * SECOND as f32);
        me.strong.store(now.to_bits(), Ordering::Relaxed);
        me.tick.store(tick, Ordering::Relaxed);
        let first = chosen.load(Ordering::Relaxed);
        if first == player {
            return true;
        }
        let takes = match find(first).filter(|p| there(p)) {
            // that one has ended: the loudest of the others
            None => self.0.iter().filter(|p| p.player.load(Ordering::Relaxed) != 0 && there(p)).all(|p| strong(p) <= now),
            // twice as loud, for half a second
            Some(leader) => {
                let louder = now > 4.0 * strong(leader) && now > 1e-6;
                let since = if louder { me.since.load(Ordering::Relaxed) } else { 0 };
                me.since.store(if !louder { 0 } else if since == 0 { tick.max(1) } else { since }, Ordering::Relaxed);
                louder && since != 0 && tick.wrapping_sub(since) > SECOND / 2
            }
        };
        if takes {
            me.since.store(0, Ordering::Relaxed);
            chosen.store(player, Ordering::Relaxed);
        }
        takes
    }
}

/// A club may play a mix in place of its station: in the Jack of Hearts that was so for five minutes, with not one block of
/// its station. Whether one may be followed: the stations are known, so a mix is known as well.
static STANDS_IN: AtomicBool = AtomicBool::new(false);
/// When the station of the club was last heard, in the game's ticks, and whether that counts anew.
static STATION_AT: AtomicU32 = AtomicU32::new(0);
static NEW_PLACE: AtomicBool = AtomicBool::new(false);

/// Whether a sound of a club is followed: its station always, a mix only once that has been silent for three seconds.
fn heard_in_place(own: bool, tick: u32) -> bool {
    if NEW_PLACE.swap(false, Ordering::Relaxed) || own {
        STATION_AT.store(tick, Ordering::Relaxed);
    }
    let silent = tick.wrapping_sub(STATION_AT.load(Ordering::Relaxed));
    own || silent > 3 * SECOND && silent < u32::MAX / 2
}

/// The station of the club the player is in, 1 for its mixes, 0 for the radio.
static PLACE: AtomicI64 = AtomicI64::new(0);
const MIXES: i64 = 1;
/// The numbers that the sounds of stations have, one bit each: what has another is a mix.
static STATIONS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

pub fn place(music: Option<Music>) {
    let new = match music {
        None => 0,
        Some(Music::Mixes) => MIXES,
        Some(Music::Station(station)) => station,
    };
    if PLACE.swap(new, Ordering::Relaxed) != new {
        NEW_PLACE.store(true, Ordering::Relaxed);
    }
}

fn is_mix(sound: u16) -> bool {
    sound != NONE && STATIONS.get(usize::from(sound) / 64).is_none_or(|bits| bits.load(Ordering::Relaxed) >> (sound % 64) & 1 == 0)
}

/// Each station the game has, with the number of its sound: one gets it when it first plays.
fn stations() -> Vec<(u16, i64)> {
    let base = IMAGE.load(Ordering::Relaxed);
    let radio = read::<usize>(base + RADIO).filter(|&r| base != 0 && read::<usize>(r) == Some(base + RADIO_VTABLE));
    radio.map_or(vec![], listed)
}

fn listed(radio: usize) -> Vec<(u16, i64)> {
    let count = read::<u32>(radio + 0x840).map_or(0, |n| n.min(256) as usize);
    let all = (0..count).filter_map(|i| read::<usize>(radio + 0x40 + i * 8)).filter(|at| *at != 0);
    all.filter_map(|at| Some((read::<u16>(at + 8)?, read::<u32>(read::<usize>(at + 0x360)? + 8)?.into()))).filter(|s| s.0 != NONE).collect()
}

/// The numbers of the sound to follow in a club, and of what may play instead of it. The list is long and hardly changes: it is read when the club does, and then
/// every few seconds.
fn place_sound(place: i64) -> [u16; 2] {
    static LAST: Mutex<Option<(i64, [u16; 2], Instant)>> = Mutex::new(None);
    let mut last = crate::lock(&LAST);
    let other = if place == MIXES { None } else { instead(place) };
    if let Some((of, sounds, at)) = *last {
        let known = sounds[0] != NONE && (other.is_none() || sounds[1] != NONE);
        if of == place && at.elapsed() < Duration::from_secs(if known { 10 } else { 1 }) {
            return sounds;
        }
    }
    let all = stations();
    for (i, bits) in STATIONS.iter().enumerate() {
        bits.store(all.iter().filter(|s| usize::from(s.0) / 64 == i).fold(0, |b, s| b | 1 << (s.0 % 64)), Ordering::Relaxed);
    }
    let number = |station: i64| all.iter().find(|s| s.1 == station).map_or(NONE, |s| s.0);
    let sounds = [if place != MIXES { number(place) } else if all.is_empty() { NONE } else { ANY_MIX }, other.map_or(NONE, number)];
    *last = Some((place, sounds, Instant::now()));
    sounds
}

/// Looks which station plays and follows it. False while there is nothing to hear: no radio, or its volume is 0.
pub fn follow() -> bool {
    let base = IMAGE.load(Ordering::Relaxed);
    let place = PLACE.load(Ordering::Relaxed);
    if place != 0 {
        let [sound, other] = place_sound(place);
        WANTED.store(sound, Ordering::Relaxed);
        INSTEAD.store(other, Ordering::Relaxed);
        let known = place != MIXES && STATIONS.iter().any(|bits| bits.load(Ordering::Relaxed) != 0);
        STANDS_IN.store(known, Ordering::Relaxed);
        return sound != NONE || other != NONE || known;
    }
    INSTEAD.store(NONE, Ordering::Relaxed);
    STANDS_IN.store(false, Ordering::Relaxed);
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
    INSTEAD.store(NONE, Ordering::Relaxed);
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
    fn a_station_is_found_by_its_number_and_a_mix_is_none() {
        let put = |to: &mut [u8], at: usize, n: usize| to[at..at + 8].copy_from_slice(&n.to_le_bytes());
        let records: Vec<Vec<u8>> = [0x10u32, 0x231e_e310, 0x77].iter().map(|id| [&[0u8; 8][..], &id.to_le_bytes(), &[0; 8]].concat()).collect();
        let objects: Vec<Vec<u8>> = records.iter().zip([31u16, 66, NONE]).map(|(r, sound)| {
            let mut o = vec![0u8; 0x370];
            put(&mut o, 0x360, r.as_ptr() as usize);
            o[8..10].copy_from_slice(&sound.to_le_bytes());
            o
        }).collect();
        let mut radio = vec![0u8; 0x1010];
        objects.iter().enumerate().for_each(|(i, o)| put(&mut radio, 0x40 + i * 8, o.as_ptr() as usize));
        radio[0x840] = 4; // one more than there are: its place is empty
        assert_eq!(listed(radio.as_ptr() as usize), [(31, 0x10), (66, 0x231e_e310)]); // the third has not played yet
        STATIONS[0].store(1 << 31, Ordering::Relaxed);
        STATIONS[1].store(1 << 2, Ordering::Relaxed);
        assert_eq!([31, 66, 0x9a, 300, NONE].map(is_mix), [false, false, true, true, false]);
        // without the list nothing is a mix for sure: nothing is followed
        assert_eq!((place_sound(MIXES), place_sound(0x231e_e310), place_sound(0x12db_f847)), ([NONE; 2], [NONE; 2], [NONE; 2]));
        // a bar with a jukebox: either of the two, and nothing while neither has a number
        assert_eq!((instead(0x12db_f847), instead(0x231e_e310)), (Some(0xc774_fde1), None));
        assert!(follows(0x77, 0x77, 0x70) && follows(0x70, 0x77, 0x70) && !follows(0x42, 0x77, 0x70) && !follows(0x70, 0x77, NONE) && follows(0x70, NONE, 0x70));
        STATIONS[0].store(1 << 31, Ordering::Relaxed);
        assert!(!follows(NONE, NONE, NONE) && !follows(5, NONE, NONE) && follows(0x9a, ANY_MIX, NONE) && !follows(31, ANY_MIX, NONE));
    }

    #[test]
    fn in_a_club_the_loudest_is_followed() {
        const { assert!(SECOND as f64 > RATE / FRAMES as f64) };
        // who is followed after so many seconds of these, each with how loud it is
        struct Club(Players, AtomicUsize, u32, bool);
        impl Club {
            fn new(mixes: bool) -> Self {
                Self(Players([const { Player { player: AtomicUsize::new(0), tick: AtomicU32::new(0), since: AtomicU32::new(0), strong: AtomicU32::new(0) } }; 8]), AtomicUsize::new(0x999), 0u32.wrapping_sub(300), mixes)
            }
            fn play(&mut self, seconds: f64, all: &[(usize, f32)]) -> usize {
                for _ in 0..(seconds * SECOND as f64) as u32 {
                    self.2 = self.2.wrapping_add(1); // passes 0 on the way
                    let led = all.iter().filter(|p| self.0.leads(&self.1, p.0, p.1 * p.1, self.2, self.3)).count();
                    assert!(led <= 2, "one, or two where it goes over"); // the block is still taken only once
                }
                self.1.load(Ordering::Relaxed)
            }
        }
        let (music, crowd, smoke, next) = (0x10, 0x20, 0x30, 0x40);
        // upstairs in The Vault, as measured: whoever comes first, the music is found within a second
        let mut vault = Club::new(true);
        assert_eq!(vault.play(0.1, &[(crowd, 0.012), (smoke, 0.008)]), crowd);
        assert_eq!(vault.play(1.0, &[(crowd, 0.012), (smoke, 0.008), (music, 0.18)]), music);
        assert_eq!(vault.play(30.0, &[(crowd, 0.012), (smoke, 0.008), (music, 0.18)]), music);
        // cheers and smoke in a quiet part of it, or in a moment of silence
        assert_eq!(vault.play(20.0, &[(crowd, 0.1), (music, 0.055), (smoke, 0.04)]), music);
        assert_eq!(vault.play(8.0, &[(music, 0.2), (crowd, 0.012)]), music);
        assert_eq!(vault.play(5.0, &[(music, 0.001), (crowd, 0.1), (smoke, 0.04)]), music);
        // the next one by another player: both for a moment, then the old one is gone and the crowd is there as before
        assert_eq!(vault.play(2.0, &[(crowd, 0.012), (music, 0.2), (next, 0.2)]), music);
        assert_eq!(vault.play(0.1, &[(crowd, 0.012), (next, 0.2)]), next);
        // a station: the old song fades, and the new one is followed before it is over
        let mut station = Club::new(false);
        assert_eq!(station.play(10.0, &[(music, 0.17)]), music);
        assert_eq!(station.play(3.0, &[(music, 0.17), (next, 0.15)]), music); // not to and fro
        assert_eq!(station.play(4.0, &[(music, 0.03), (next, 0.15)]), next);
        assert_eq!(station.play(3.0, &[(music, 0.002), (next, 0.15)]), next);
        // a break in which nothing is decoded, such as a paused game
        station.2 = station.2.wrapping_add(60 * SECOND);
        assert_eq!(station.play(0.1, &[(next, 0.15)]), next);
    }

    /// As in the Jack of Hearts: a mix, and nothing of the station the club should play.
    #[test]
    fn a_mix_stands_in_for_a_station_that_does_not_play() {
        NEW_PLACE.store(true, Ordering::Relaxed);
        let from = 5_000;
        assert!((0..=3 * SECOND).all(|i| !heard_in_place(false, from + i)), "the station may only be late");
        assert!((1..SECOND).all(|i| heard_in_place(false, from + 3 * SECOND + i)));
        // the station comes: it is followed at once, and the mix no more
        let on = from + 5 * SECOND;
        assert!((0..SECOND).all(|i| heard_in_place(true, on + i) && !heard_in_place(false, on + i)));
        // the game counts on several threads: a mix one block behind is not hours late
        assert!(!heard_in_place(false, on + SECOND - 2));
        // another club: its station gets its time again
        NEW_PLACE.store(true, Ordering::Relaxed);
        assert!(!heard_in_place(false, on + 60 * SECOND) && heard_in_place(false, on + 64 * SECOND));
    }

    #[test]
    fn a_station_shows_once_it_is_to_be_heard() {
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
