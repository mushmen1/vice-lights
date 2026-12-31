//! How the stations of the radio look and move: once for all with music, once for all where people talk, and for each
//! station by itself where something else was chosen for it.
use crate::game::Game;
use crate::station::{Moves, PLAYER, STATIONS, playing};

/// What can be set, in the order of `Tune`: its name in the settings, its lowest and highest value, and what is usual.
pub const PARTS: [(&str, f64, f64, f64); 7] = [
    // how much of the low, the middle and the high part of the sound counts
    ("bass", 0.0, 200.0, 100.0),
    ("voice", 0.0, 200.0, 100.0),
    ("treble", 0.0, 200.0, 100.0),
    // what is quieter than this counts as silence
    ("hush", 0.0, 60.0, 0.0),
    // how quickly it goes down again
    ("react", 50.0, 200.0, 100.0),
    // how quickly the pictures move by themselves
    ("pace", 50.0, 200.0, 100.0),
    ("bright", 5.0, 100.0, 100.0),
];

/// All in percent.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tune {
    pub bass: f64,
    pub voice: f64,
    pub treble: f64,
    pub hush: f64,
    pub react: f64,
    pub pace: f64,
    pub bright: f64,
}

impl Default for Tune {
    fn default() -> Self {
        Self::of(PARTS.map(|p| p.3))
    }
}

impl Tune {
    fn of([bass, voice, treble, hush, react, pace, bright]: [f64; 7]) -> Self {
        Self { bass, voice, treble, hush, react, pace, bright }
    }
}

/// What was chosen; None is what is usual.
type Chosen = [Option<f64>; 7];

/// The two groups by their names in the settings.
pub const GROUPS: [&str; 2] = ["music", "talk"];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Tunes {
    groups: [Chosen; 2],
    stations: Vec<(&'static str, Chosen)>,
}

/// Whether people talk on this station.
pub fn talks(station: &str) -> bool {
    STATIONS.iter().any(|s| s.name == station && s.moves == Moves::Voice)
}

/// Whether a part means anything there. Where people talk only the middle of the sound is followed, and only there a
/// pause is one.
pub fn counts(part: &str, talk: bool) -> bool {
    if talk { !["bass", "treble"].contains(&part) } else { part != "hush" }
}

impl Tunes {
    /// `of`: a group, or the name of a station. False for what is not known.
    pub fn set(&mut self, of: &str, part: &str, value: f64) -> bool {
        let Some(i) = PARTS.iter().position(|p| p.0 == part).filter(|_| value.is_finite()) else { return false };
        let chosen = if let Some(group) = GROUPS.iter().position(|g| *g == of) {
            &mut self.groups[group]
        } else {
            let Some(name) = STATIONS.iter().map(|s| s.name).find(|name| *name == of) else { return false };
            let at = self.stations.iter().position(|s| s.0 == name).unwrap_or_else(|| {
                self.stations.push((name, Chosen::default()));
                self.stations.len() - 1
            });
            &mut self.stations[at].1
        };
        chosen[i] = Some(value.clamp(PARTS[i].1, PARTS[i].2));
        true
    }

    /// What counts for what plays now.
    pub fn playing(&self, g: &Game) -> Tune {
        if !g.radio_on() {
            return Tune::default();
        }
        let station = playing(g);
        let talk = station.map_or(g.radio == PLAYER, |s| s.moves == Moves::Voice);
        let own = station.and_then(|s| self.stations.iter().find(|x| x.0 == s.name));
        let group = &self.groups[usize::from(talk)];
        Tune::of(std::array::from_fn(|i| {
            let (part, .., usual) = PARTS[i];
            own.and_then(|o| o.1[i]).or(group[i]).filter(|_| counts(part, talk)).unwrap_or(usual)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_station_has_its_own_or_what_its_group_has() {
        let on = |name: &str| Game { vehicle: true, radio: STATIONS.iter().find(|s| s.name == name).unwrap().hash(), ..Game::NOON };
        let mut tunes = Tunes::default();
        assert_eq!(tunes.playing(&on("V-Rock")), Tune::default());
        assert!(tunes.set("music", "bass", 150.0) && tunes.set("talk", "voice", 180.0) && tunes.set("V-Rock", "bass", 40.0) && tunes.set("WKTT", "hush", 90.0));
        assert!(!tunes.set("music", "nothing", 1.0) && !tunes.set("Radio X", "bass", 1.0) && !tunes.set("music", "bass", f64::NAN));
        assert_eq!((tunes.playing(&on("V-Rock")).bass, tunes.playing(&on("Flash FM")).bass, tunes.playing(&on("WKTT")).bass), (40.0, 150.0, 100.0));
        assert_eq!((tunes.playing(&on("WKTT")).voice, tunes.playing(&on("WKTT")).hush, tunes.playing(&on("V-Rock")).voice), (180.0, 60.0, 100.0));
        // what means nothing there stays as usual, also if it was set
        assert!(tunes.set("WKTT", "bass", 0.0) && tunes.set("V-Rock", "hush", 50.0));
        assert_eq!((tunes.playing(&on("WKTT")).bass, tunes.playing(&on("V-Rock")).hush), (100.0, 0.0));
        // the phone: as people who talk until it is known, then as the podcast
        let phone = |track: i64| Game { vehicle: true, radio: PLAYER, track, ..Game::NOON };
        assert!(tunes.set("Drunk Kings", "voice", 60.0));
        assert_eq!((tunes.playing(&phone(0)).voice, tunes.playing(&phone(0x0352_91C5)).voice, tunes.playing(&phone(5)).voice), (180.0, 60.0, 100.0));
        assert_eq!(tunes.playing(&Game { vehicle: false, ..on("V-Rock") }), Tune::default());
        assert_eq!(STATIONS.iter().filter(|s| talks(s.name)).count(), 7);
    }
}
