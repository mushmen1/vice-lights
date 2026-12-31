//! RadioStations.log beside this file: every station and podcast the game has, and what the player listens to. The game
//! calls them by numbers only, and not all of them are known yet.
//!
//! Where they lie was found by ViceHook (src/radio.cpp, MIT, Ethan Aldrich) and is what the game's own functions for
//! the radio read in build 1.0.2.1. Nothing is written, and one function called, that only looks something up.
//!
//! That a vehicle's radio has a state of its own beside its switch, and where it is, was found by
//! c4k3ss/GTA-VI-Spotify-Radio (asi/src/game.rs, MIT): getting into a parked car the switch is on already, and the
//! radio still off.
use std::io::Write;
use std::time::{Duration, Instant};

use crate::heat::{address, bytes, clock, game, log_path, number};
use crate::read::{Said, Track};
use vice_lights_core::game::Game;
use vice_lights_core::station::{OFF, PLAYER, find, playing};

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
/// What is known of a station that is no station of the wheel.
const NOT_KNOWN: &str = "not known";

pub fn name(radio: i64) -> &'static str {
    if radio == PLAYER { "the phone's player" } else { find(radio).map_or(NOT_KNOWN, |s| s.name) }
}

/// The radio's object, if there is one yet.
fn radio(base: usize) -> Option<usize> {
    address(base + RADIO).filter(|at| address(*at) == Some(base + VTABLE))
}

/// What the radio of the player's vehicle does, whatever its switch says: 2 it plays, 0 it does not, 5 it has no
/// station; the game stops its sound with 0 and 5 only. -1 while there is none, as right after getting in. None where
/// that cannot be read at all. Only on the tick thread.
pub fn state() -> Option<i64> {
    let base = game().ok()?;
    bytes::<78>(base + RADIO_OF.0).filter(|code| *code == RADIO_OF.1)?;
    let radio_of: unsafe extern "system" fn(usize, u32, u32) -> usize = unsafe { std::mem::transmute(base + RADIO_OF.0) };
    let at = radio(base).and_then(|r| address(r + VEHICLE)).map_or(0, |vehicle| unsafe { radio_of(vehicle, 1, 0) });
    if at == 0 {
        return Some(-1);
    }
    number(at + STATE).filter(|state| *state < 16).map(i64::from)
}

/// The number of the station that is this object.
fn station(at: usize) -> Option<i64> {
    number(address(at + 0x360)? + 8).map(i64::from).filter(|n| *n != 0)
}

/// All that are there: the number of each, and the number of its label if it is on the wheel.
fn all(radio: usize) -> Vec<(i64, Option<i64>)> {
    let on_wheel: Vec<(i64, i64)> = match (address(radio + 8), bytes::<2>(radio + 0x10)) {
        (Some(list), Some(n)) => (0..usize::from(u16::from_le_bytes(n)).min(128)).filter_map(|i| Some((number(list + i * 0x18)?.into(), number(list + i * 0x18 + 4)?.into()))).collect(),
        _ => vec![],
    };
    let count = number(radio + 0x840).map_or(0, |n| n.min(256) as usize);
    let stations = (0..count).filter_map(|i| station(address(radio + 0x40 + i * 8)?));
    stations.map(|n| (n, on_wheel.iter().find(|w| w.0 == n).map(|w| w.1))).collect()
}

#[derive(Default)]
pub struct Stations {
    file: Option<std::fs::File>,
    lines: u32,
    at: Option<Instant>,
    /// How many the game had when they were last looked through, how many of them were there, and the looks since.
    count: u32,
    listed: usize,
    looks: u32,
    told: (i64, bool, i64, bool),
    moment: Option<(Said, bool, bool, String)>,
    track: Option<(i64, i64)>,
    /// The station the last song was on, to say when a wave goes for the next one.
    sang: i64,
    /// When the game had the player in a vehicle, and what has followed since: the mod knows, it plays the radio, the
    /// lights show it.
    entered: Option<(Instant, [bool; 3])>,
}

impl Stations {
    /// Once a tick. It looks twice a second and writes only what is new.
    pub fn watch(&mut self, now: &Game) {
        if self.at.is_some_and(|at| at.elapsed() < Duration::from_millis(500)) {
            return;
        }
        self.at = Some(Instant::now());
        let base = game().ok();
        let radio = base.and_then(radio);
        // All of them only when there are more, or a few seconds later when some were not there yet
        let count = radio.and_then(|r| number(r + 0x840)).unwrap_or(0).min(256);
        self.looks += 1;
        let stations = if count != self.count || self.listed < count as usize && self.looks % 20 == 0 { radio.map(all).unwrap_or_default() } else { vec![] };
        self.count = count;
        if stations.len() > self.listed {
            self.listed = stations.len();
            self.line(&format!("the game has {} stations:", stations.len()));
            for (n, label) in stations {
                self.line(&format!("    {n:#010x}  {}{}", name(n), label.map_or(String::new(), |l| format!("  on the wheel, label {l:#010x}"))));
            }
        }
        // what is to be heard: this one is there also while the player only chose it, and the radio is off
        let heard = radio.filter(|r| bytes::<1>(r + 0x1000) == Some([1])).and_then(|r| station(address(r + 0xF60)?)).unwrap_or(0);
        let chosen = if now.radio_on() { now.radio } else { 0 };
        let new = (chosen, now.headphones, heard, now.vehicle && now.radio == OFF);
        if new != std::mem::replace(&mut self.told, new) {
            let what = |n: i64| if n == 0 { "none".into() } else { format!("{n:#010x} {}", name(n)) };
            let place = if now.headphones { "headphones" } else if now.vehicle && now.radio == OFF { "vehicle, its radio is off" } else if now.vehicle { "vehicle" } else { "on foot" };
            self.line(&format!("{}  {place}  station: {}  to be heard: {}", clock(), what(chosen), what(heard)));
        }
    }

    /// Every sample: a line for each new song or episode, with its number and the game's own times.
    pub fn track(&mut self, track: Track, now: &Game) {
        if track.radio == 0 {
            self.sang = 0; // switched off: the next one is not a change of songs
            return;
        }
        if self.track == Some((track.radio, track.sound)) {
            return;
        }
        self.track = Some((track.radio, track.sound));
        let wave = if track.sound != 0 && self.sang == track.radio && (track.length < 0 || track.length >= 60) { "yes" } else { "no" };
        if track.sound != 0 {
            self.sang = track.radio;
        }
        let what = playing(now).map_or(NOT_KNOWN, |s| s.name);
        self.line(&format!("{}  track  station: {:#010x} {}  sound: {:#010x}  left: {} s of {} s  shown as: {what}  wave: {wave}", clock(), track.radio, name(track.radio), track.sound, track.left, track.length));
    }

    /// Every sample: how long each step takes after the player got into a vehicle.
    pub fn delay(&mut self, said: Said, now: &Game, shows: &str) {
        if !said.inside {
            self.entered = None;
            return;
        }
        let (since, mut done) = self.entered.unwrap_or((Instant::now(), [false; 3]));
        let steps = [now.vehicle, now.vehicle && now.radio_on(), now.vehicle && now.radio_on() && playing(now).is_some_and(|s| shows.contains(s.name))];
        for (i, what) in ["the mod knows of the vehicle", "the mod has its radio on", "the lights show the station"].into_iter().enumerate() {
            if steps[i] && !done[i] {
                done[i] = true;
                self.line(&format!("{}  delay  {:.1} s after getting in: {what}", clock(), since.elapsed().as_secs_f64()));
            }
        }
        self.entered = Some((since, done));
    }

    /// Every sample: a line as soon as the game or the mod says something else of the vehicle and its radio, with the
    /// time, to see which of them the lights waited for.
    pub fn moment(&mut self, said: Said, now: &Game, shows: &str) {
        let new = (said, now.vehicle, now.radio_on(), shows.to_owned());
        if self.moment.as_ref() == Some(&new) {
            return;
        }
        let yes = |on: bool| if on { "yes" } else { "no" };
        let answer = |on: Option<bool>| on.map_or("not asked", yes);
        let station = match said.station {
            None => "not asked".into(),
            Some(n) => format!("{n:#010x} {}", if n == OFF { "off" } else { name(n) }),
        };
        self.line(&format!("{}  moment  in a vehicle: game {}, mod {}  station: {station}  its radio on: {}  state: {}  headphones: {}  mod plays it: {}  lights: {shows}",
            clock(), yes(said.inside), yes(now.vehicle), answer(said.car), said.state.map_or("not known".into(), |s| s.to_string()), answer(said.own), yes(now.radio_on())));
        self.moment = Some(new);
    }

    fn line(&mut self, text: &str) {
        if self.lines == 0 {
            self.file = std::fs::File::create(log_path().with_file_name("RadioStations.log")).ok();
        }
        self.lines += 1;
        if let Some(file) = self.file.as_mut().filter(|_| self.lines < 5000) {
            let _ = writeln!(file, "{text}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vice_lights_core::station::hash;

    #[test]
    fn the_game_s_list_of_stations_is_read() {
        let put = |to: &mut [u8], at: usize, n: usize| to[at..at + 8].copy_from_slice(&n.to_le_bytes());
        let ids = [hash("radio_wktt"), hash("audio_podcast_fmm"), 0x1234_5678];
        let records: Vec<Vec<u8>> = ids.iter().map(|id| [&[0u8; 8][..], &(*id as u32).to_le_bytes(), &[0; 8]].concat()).collect();
        let objects: Vec<Vec<u8>> = records.iter().map(|r| { let mut o = vec![0u8; 0x370]; put(&mut o, 0x360, r.as_ptr() as usize); o }).collect();
        let mut wheel = vec![0u8; 0x18];
        wheel[..4].copy_from_slice(&(ids[0] as u32).to_le_bytes());
        wheel[4..8].copy_from_slice(&77u32.to_le_bytes());
        let mut radio = vec![0u8; 0x1010];
        put(&mut radio, 8, wheel.as_ptr() as usize);
        radio[0x10] = 1;
        objects.iter().enumerate().for_each(|(i, o)| put(&mut radio, 0x40 + i * 8, o.as_ptr() as usize));
        radio[0x840] = 4; // one more than there are: its place is empty
        assert_eq!(all(radio.as_ptr() as usize), [(ids[0], Some(77)), (ids[1], None), (ids[2], None)]);
        assert_eq!(ids.map(name), ["WKTT", "F*ck, Marry, Murder", NOT_KNOWN]);
        assert!(all(0).is_empty());
    }
}
