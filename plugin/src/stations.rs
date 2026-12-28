//! RadioStations.log beside this file: every station and podcast the game has, and what the player listens to. The game
//! calls them by numbers only, and not all of them are known yet.
//!
//! Where they lie was found by ViceHook (src/radio.cpp, MIT, Ethan Aldrich) and is what the game's own functions for
//! the radio read in build 1.0.2.1. Nothing is written and nothing called.
use std::io::Write;
use std::time::{Duration, Instant};

use crate::heat::{address, bytes, clock, game, log_path, number};
use vice_lights_core::game::Game;
use vice_lights_core::station::{OFF, find};

/// The game's radio, and what it begins with.
const RADIO: usize = 0x0AB5_CDF8;
const VTABLE: usize = 0x061D_A110;
/// What is known of a station that is no station of the wheel.
const NOT_KNOWN: &str = "not known";

fn name(radio: i64) -> &'static str {
    find(radio).map_or(NOT_KNOWN, |s| s.name)
}

/// The radio's object, if there is one yet.
fn radio(base: usize) -> Option<usize> {
    address(base + RADIO).filter(|at| address(*at) == Some(base + VTABLE))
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
