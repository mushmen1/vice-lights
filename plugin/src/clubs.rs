//! ClubMusic.log beside this file: where the player is in a club, what the lights go by there, and which music the game
//! decodes. Only to check what `Game::club_music` says, and to find what it does not know yet: the roof of NINE1NINE.
//!
//! That a club, a bar or a shop plays a station its place chose was found by GTA-6-Custom-Radio-Station (src/world_mix.cpp,
//! GPL-3). Nothing of it is used here, only what it says of the game. Nothing is written into the game.
use std::io::Write;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use crate::heat::{clock, log_path};
use crate::stations::name;
use vice_lights_core::game::{CLUBS, Game, Music, STUDIO_MUSIC, instead};
use vice_lights_core::sound::{BANDS, EDGES, WINDOW, bands};
use vice_lights_core::station::hash;
use vice_lights_engine::radio::{PARTS_MIXES, PARTS_ON, PARTS_WANTED, RATE, TRACKS, WATCHED, decoded, forget, install, part, stations};

/// NINE1NINE, with its terrace: that is no interior for the game.
const NINE1NINE: ([i64; 2], i64) = ([-6_750, 4_820], 450);
/// The names of the stations of clubs, for the log.
const NAMES: [&str; 9] = [
    "hidden_radio_nine1nine_club", "hidden_radio_nine1nine_rooftop", "hidden_radio_vault_club_lower", "hidden_radio_vault_club",
    "hidden_radio_jack_of_hearts_night_club", "hidden_radio_delights", "hidden_radio_rusty_anchor", "hidden_radio_vyb_club",
    "hidden_radio_jukebox",
];

fn called(station: i64) -> &'static str {
    if station == STUDIO_MUSIC {
        return "maybe hidden_wax_fth_studio";
    }
    NAMES.into_iter().find(|n| hash(n) == station).unwrap_or_else(|| name(station))
}

/// What one part of a mix was like since the last line about it.
#[derive(Clone, Copy, Default)]
struct Sum {
    written: usize,
    idle: u32,
    looks: u32,
    followed: u32,
    sound: u16,
    channels: u16,
    power: f64,
    /// What the two sides do not have in common: none if it is mono.
    side: f64,
    bands: [f64; BANDS],
}

impl Sum {
    fn add(&mut self, left: &[f64], right: &[f64]) {
        let mono: Vec<f64> = left.iter().zip(right).map(|(l, r)| (l + r) / 2.0).collect();
        let n = mono.len() as f64;
        self.looks += 1;
        self.power += mono.iter().map(|v| v * v).sum::<f64>() / n;
        self.side += left.iter().zip(right).map(|(l, r)| ((l - r) / 2.0).powi(2)).sum::<f64>() / n;
        for (i, (sum, b)) in self.bands.iter_mut().zip(bands(&mono, RATE)).enumerate() {
            *sum += b * b * (EDGES[i + 1] - EDGES[i]); // a band is as loud as it is wide
        }
    }

    /// Its line, without the number in front.
    fn line(&self) -> String {
        let looks = f64::from(self.looks.max(1));
        let all = self.bands.iter().sum::<f64>().max(1e-12);
        let share = |from: usize, to: usize| 100.0 * self.bands[from..to].iter().sum::<f64>() / all;
        let each: Vec<String> = (0..BANDS).map(|i| format!("{:.0}", share(i, i + 1))).collect();
        format!("sound: {:#06x}  channels: {}  level: {:.4}  sides: {:.4}  below 180 Hz: {:.0} %  to 2800 Hz: {:.0} %  above: {:.0} %  [{}]{}",
            self.sound, self.channels, (self.power / looks).sqrt(), (self.side / looks).sqrt(), share(0, 2), share(2, 6), share(6, BANDS), each.join(" "),
            if self.followed * 2 > self.looks { "  < the lights" } else { "" })
    }
}

#[derive(Default)]
pub struct Clubs {
    parts: [Sum; TRACKS],
    parts_at: Option<Instant>,
    /// What the parts are looked for, and the number its station had, once it has one.
    looks: (Option<Music>, u32),
    file: Option<std::fs::File>,
    lines: u32,
    /// The interior, its room, and what plays there; and how high the player was when a line was written.
    told: Option<((i64, i64, i64), Option<Music>)>,
    up: i64,
    at: Option<Instant>,
    /// It was written why no sound can be looked at.
    failed: bool,
}

impl Clubs {
    /// Every sample, while logs are written.
    pub fn watch(&mut self, now: &Game, logs: bool) {
        let here = logs && !now.vehicle && !now.paused && (now.in_club() || now.near(NINE1NINE.0, NINE1NINE.1)) && self.can();
        WATCHED.store(here, Ordering::Relaxed);
        let Some([x, y, up]) = now.at.filter(|_| here) else {
            if !here {
                self.look_for(None);
            }
            if !here && self.told.take().is_some() {
                self.line(&format!("{}  left", clock()));
            }
            return;
        };
        let new = ((now.interior, now.interior_name, now.room), now.club_music());
        self.look_for(new.1);
        if new.1.is_some() {
            self.parts(now.interior_name == CLUBS[1]);
        }
        // another floor or room at once, else every ten seconds
        if self.told == Some(new) && (up - self.up).abs() < 20 && self.at.is_some_and(|at| at.elapsed() < Duration::from_secs(10)) {
            return;
        }
        let list = stations();
        // in the studio also what belongs to no station, in case its song is none
        let (all, mut others): (Vec<_>, Vec<_>) = decoded().into_iter().partition(|d| d.sound != 0xffff);
        others.retain(|d| now.in_studio() && d.channels >= 2 && d.level > 0.01);
        others.sort_by(|a, b| b.level.total_cmp(&a.level));
        let mut sounds: Vec<(u16, u32, f64)> = vec![];
        for d in all {
            match sounds.iter_mut().find(|s| s.0 == d.sound) {
                Some(s) => (s.1, s.2) = (s.1 + d.blocks, s.2.max(d.level)),
                None => sounds.push((d.sound, d.blocks, d.level)),
            }
        }
        let station = |sound: u16| list.iter().find(|s| s.0 == sound).map(|s| s.1);
        let (what, comes) = match new.1 {
            None => ("not known".into(), true),
            Some(Music::Station(n)) => (called(n).to_owned(), sounds.iter().any(|s| station(s.0).is_some_and(|s| s == n || instead(n) == Some(s)))),
            Some(Music::Mixes) => ("the mixes".into(), sounds.iter().any(|s| station(s.0).is_none())),
        };
        // right after coming in nothing was looked at yet
        let comes = if self.told.is_none() { "" } else if comes { "  it is decoded: yes" } else { "  it is decoded: NO" };
        self.line(&format!("{}  height: {:.1}  at: {:.1} {:.1}  interior: {:#018x}  room: {:#010x}  a club: {}  its music: {what}{comes}",
            clock(), up as f64 / 10.0, x as f64 / 10.0, y as f64 / 10.0, now.interior_name, now.room, if now.in_club() { "yes" } else { "no" }));
        for (sound, blocks, level) in sounds {
            self.line(&format!("    {}  sound: {sound:#06x}  level: {level:.3}  blocks: {blocks}", station(sound).map_or("a mix".into(), |n| format!("{n:#010x} {}", called(n)))));
        }
        for d in others.into_iter().take(6) {
            self.line(&format!("    no station  player: {:#x}  channels: {}  level: {:.3}  blocks: {}", d.player, d.channels, d.level, d.blocks));
        }
        (self.told, self.up, self.at) = (Some(new), up, Some(Instant::now()));
    }

    /// Which parts are looked at.
    fn look_for(&mut self, music: Option<Music>) {
        if self.looks.0 != music {
            (self.looks, self.parts_at) = ((music, 0), None);
        }
    }

    /// The parts of the music one by one: looked at every sample, and a line about each every two seconds. In The Vault
    /// on both floors, and what is meant for the other as well: who plays where is to be checked.
    fn parts(&mut self, vault: bool) {
        if self.looks.1 & 0xffff == 0 || self.looks.1 & 0xffff == 0xffff && self.parts_at.is_none_or(|at| at.elapsed() > Duration::from_secs(2)) {
            let of = match self.looks.0 {
                Some(Music::Station(n)) => n,
                _ => hash(NAMES[2]),
            };
            let sound = stations().into_iter().find(|s| s.1 == of).map_or(0xffff, |s| u32::from(s.0));
            self.looks.1 = PARTS_ON | if vault { PARTS_MIXES } else { 0 } | sound;
        }
        PARTS_WANTED.store(self.looks.1, Ordering::Relaxed);
        for (i, sum) in self.parts.iter_mut().enumerate() {
            let Some(p) = part(i, WINDOW) else { continue };
            if p.written == sum.written {
                sum.idle += 1;
                if sum.idle > 20 {
                    forget(i);
                    *sum = Sum::default();
                }
                continue;
            }
            (sum.written, sum.idle, sum.sound, sum.channels) = (p.written, 0, p.sound, p.channels);
            sum.followed += u32::from(p.followed);
            sum.add(&p.left, &p.right);
        }
        if self.parts_at.is_some_and(|at| at.elapsed() < Duration::from_secs(2)) {
            return;
        }
        self.parts_at = Some(Instant::now());
        for i in 0..TRACKS {
            let sum = self.parts[i];
            if sum.looks > 0 {
                let what = if u32::from(sum.sound) != self.looks.1 & 0xffff { "a mix" } else if let Some(Music::Station(n)) = self.looks.0 { called(n) } else { NAMES[2] };
                self.line(&format!("{}  part {}  {what}  {}", clock(), i + 1, sum.line()));
                self.parts[i] = Sum { written: sum.written, ..Sum::default() };
            }
        }
    }

    /// Whether the game's sounds can be looked at. A line, once, when they cannot.
    fn can(&mut self) -> bool {
        let Err(why) = install() else { return true };
        if !std::mem::replace(&mut self.failed, true) {
            self.line(&format!("{}  NOT INSTALLED: {why}. The lights do not follow the music of the clubs", clock()));
        }
        false
    }

    fn line(&mut self, text: &str) {
        if self.lines == 0 {
            self.file = std::fs::File::create(log_path().with_file_name("ClubMusic.log")).ok();
            if let Some(file) = &mut self.file {
                let _ = writeln!(file, "Vice Lights {}", vice_lights_engine::VERSION);
            }
        }
        self.lines += 1;
        if let Some(file) = self.file.as_mut().filter(|_| self.lines < 20_000) {
            let _ = writeln!(file, "{text}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_shows_what_it_is_made_of() {
        let tone = |hz: f64, loud: f64| (0..WINDOW).map(move |i| loud * (std::f64::consts::TAU * hz * i as f64 / RATE).sin()).collect::<Vec<_>>();
        let of = |left: Vec<f64>, right: Vec<f64>| {
            let mut sum = Sum { sound: 0x9a, channels: 2, followed: 1, ..Sum::default() };
            sum.add(&left, &right);
            sum.line()
        };
        let (bass, voice, hats) = (of(tone(94.0, 0.5), tone(94.0, 0.5)), of(tone(1000.0, 0.1), tone(1000.0, 0.1)), of(tone(8000.0, 0.1), vec![0.0; WINDOW]));
        let of = |line: &str, name: &str| line.split(name).nth(1).unwrap().split_whitespace().next().unwrap().parse::<f64>().unwrap();
        assert!(of(&bass, "180 Hz:") > 90.0 && of(&voice, "2800 Hz:") > 90.0 && of(&hats, "above:") > 90.0, "{bass}\n{voice}\n{hats}");
        assert!((of(&bass, "level:") - 0.354).abs() < 0.02 && of(&bass, "sides:") == 0.0 && of(&hats, "sides:") > 0.03);
        assert!(bass.ends_with("< the lights"));
    }

    #[test]
    fn the_stations_of_clubs_have_their_names() {
        assert_eq!([0x131e_8287, 0x347d_22cd, 0xae41_bfee, 0x231e_e310].map(called), [NAMES[0], NAMES[1], NAMES[2], NAMES[4]]);
        assert_eq!((called(hash("radio_wktt")), called(5), called(0xc774_fde1)), ("WKTT", "not known", NAMES[8]));
    }
}
