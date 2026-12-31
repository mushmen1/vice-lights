//! The radio stations of GTA VI: two colours and a way to move for each, and what of their music moves it.
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::effects::{Rgb, hue, mix};
use crate::game::Game;
use crate::scene::Scene;
use crate::sound::Levels;

/// How a station's light moves.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Moves {
    /// All of it, with the beat.
    Pulse,
    /// The same in all colours.
    Rainbow,
    /// Out of the middle, with the bass.
    Bass,
    /// Single lights, with guitars and drums.
    Shards,
    /// A light that goes from side to side.
    Sway,
    /// A slow wave.
    Wave,
    /// Two people that talk.
    Voice,
}

#[derive(PartialEq, Debug)]
pub struct Station {
    pub name: &'static str,
    /// What the game may call it: the first one is known, unless there are more to choose from.
    ids: &'static [&'static str],
    pub colors: [Rgb; 2],
    pub moves: Moves,
    /// Shows as the flag of the USA on a keyboard and a mouse.
    pub flag: bool,
    /// What a keyboard shows instead of the two colours.
    pub scene: Option<Scene>,
}

const fn station(name: &'static str, ids: &'static [&'static str], moves: Moves, a: u32, b: u32) -> Station {
    const fn rgb(c: u32) -> Rgb {
        [(c >> 16) as u8, (c >> 8) as u8, c as u8]
    }
    Station { name, ids, colors: [rgb(a), rgb(b)], moves, flag: false, scene: None }
}

const fn with(scene: Scene, station: Station) -> Station {
    Station { scene: Some(scene), ..station }
}

/// The stations of the wheel, and then what is on demand.
pub static STATIONS: [Station; 30] = [
    with(Scene::Beams, station("Flash FM", &["radio_flash_fm"], Moves::Pulse, 0xFF1493, 0x00E5FF)),
    with(Scene::Dusk, station("Vice City FM", &["radio_vice_city_fm"], Moves::Pulse, 0x00E5C8, 0xFF5FA2)),
    with(Scene::Glass, station("Kaleidoscope FM", &["radio_kaleidoscope_fm", "radio_kaleidoscope"], Moves::Rainbow, 0xFF0000, 0x0000FF)),
    with(Scene::Tent, station("Circoloco Records Radio", &["radio_circoloco"], Moves::Pulse, 0xFF1E1E, 0xFFFFFF)),
    with(Scene::Tunnel, station("Stockyard FM", &["radio_stockyard_fm"], Moves::Pulse, 0xE6FF00, 0xFF00C8)),
    with(Scene::Ribbons, station("Worldwide FM", &["radio_wwfm", "radio_worldwide_fm", "radio_worldwide"], Moves::Pulse, 0x0078FF, 0x00D278)),
    with(Scene::Sticks, station("The Vault", &["radio_thevault", "radio_the_vault", "radio_vault"], Moves::Pulse, 0x3C00FF, 0x00FFC8)),
    with(Scene::Skyline, station("VCRR", &["radio_vcrr"], Moves::Bass, 0x00B7FF, 0xFFFFFF)),
    with(Scene::Lowrider, station("Dirty South Classics", &["radio_dirty_south_classics"], Moves::Bass, 0x7B00FF, 0xC08CFF)),
    with(Scene::Honey, station("Honey FM", &["radio_honey_fm"], Moves::Bass, 0xFFC400, 0xFF7A00)),
    with(Scene::Fire, station("V-Rock", &["radio_v_rock"], Moves::Shards, 0xFF0000, 0xFF6A00)),
    with(Scene::Skull, station("The Chamber 106.6", &["radio_the_chamber"], Moves::Shards, 0xDDE6FF, 0xA00000)),
    with(Scene::Coconuts, station("Cocoteo FM", &["radio_cocoteo_fm"], Moves::Sway, 0x7CFF00, 0xFFD000)),
    with(Scene::Sea, station("Radio La Ola", &["radio_la_ola"], Moves::Sway, 0xFF4B2B, 0x00C8B4)),
    with(Scene::Kente, station("AfroBank FM", &["radio_african", "radio_afrobank_fm", "radio_afrobank"], Moves::Sway, 0xFF7A00, 0x4B00C8)),
    with(Scene::Dub, station("Radio On-U", &["radio_on_u", "radio_radio_on_u"], Moves::Sway, 0x00B030, 0xFFD000)),
    with(Scene::Swamp, station("Back Country Radio", &["radio_back_country"], Moves::Sway, 0xD2691E, 0xFFB000)),
    with(Scene::Heart, station("Emotion 98.3", &["radio_emotion"], Moves::Wave, 0xFF2D55, 0xA060FF)),
    with(Scene::Solo, station("Leonida Jazz Radio", &["radio_leonida_jazz", "radio_leonida_jazz_radio", "radio_jazz"], Moves::Wave, 0xA0003C, 0xFF9E00)),
    with(Scene::Strings, station("Gloriana Blues Radio", &["radio_gloriana_blues", "radio_gloriana_blues_radio", "radio_blues"], Moves::Wave, 0x1030C0, 0x3C78FF)),
    with(Scene::Orchestra, station("Symphony FM", &["radio_symphony_fm"], Moves::Wave, 0xFFE9C4, 0xC89632)),
    Station { flag: true, ..station("WKTT", &["radio_wktt"], Moves::Voice, 0xFF2020, 0x2040FF) },
    with(Scene::Call, station("The Wipe", &["radio_the_wipe"], Moves::Voice, 0x9FE8FF, 0xFFB0D8)),
    // only near the club
    with(Scene::Beer, station("Thrillbilly Mud Club Radio", &["radio_mudclub", "radio_mud_club"], Moves::Shards, 0xC84800, 0x39FF14)),
    with(Scene::Shelter, station("The Safe Trap", &["audio_podcast_the_safe_trap", "audio_podcast_safetrap", "radio_podcast_safetrap", "podcast_safetrap", "radio_podcast_the_safe_trap"], Moves::Voice, 0x00C853, 0xFFB800)),
    with(Scene::Crown, station("Drunk Kings", &["audio_podcast_drunk_kings", "radio_podcast_drunk_kings", "podcast_drunk_kings"], Moves::Voice, 0xFF9A00, 0x8A2BE2)),
    with(Scene::Three, station("F*ck, Marry, Murder", &["audio_podcast_fmm", "radio_podcast_fmm", "podcast_fmm"], Moves::Voice, 0xFF6FB5, 0x9C0014)),
    with(Scene::Film, station("Vice City True Stories", &["audio_podcast_vc_true_stories", "audio_podcast_vice_city_true_stories", "radio_podcast_vice_city_true_stories", "podcast_vice_city_true_stories", "radio_podcast_vc_true_stories"], Moves::Voice, 0x00D0C0, 0xFF6A1A)),
    with(Scene::Suspects, station("Final Act", &["audio_podcast_final_act", "radio_podcast_final_act", "podcast_final_act"], Moves::Voice, 0xD0001C, 0xFFF4E0)),
    with(Scene::TapTap, station("The Sniper of La Perle", &["radio_laperle", "radio_la_perle", "radio_haitian_mixtape", "audio_haitian_mixtape", "haitian_mixtape", "audio_podcast_haitian_mixtape", "radio_podcast_haitian_mixtape"], Moves::Sway, 0x0032FF, 0xE01030)),
];

/// How the game makes a number of a name.
pub const fn hash(name: &str) -> i64 {
    let (name, mut h, mut i) = (name.as_bytes(), 0u32, 0);
    while i < name.len() {
        h = h.wrapping_add(name[i] as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15) as i64
}

/// The radio is off.
pub const OFF: i64 = hash("off");

/// The player for podcasts and music of the phone. Which of them plays is told by the number of the sound.
pub const PLAYER: i64 = hash("radio_media_player");

/// The sounds of all episodes in build 1.0.2.1, as waink-native-discord-presence lists them (src/podcasts.hpp, MIT).
const EPISODES: [(&str, &[i64]); 5] = [
    ("Drunk Kings", &[0x0352_91C5, 0x2C42_8095, 0x62A1_7747, 0xE7EE_AFB7, 0xBC34_4565]),
    ("Vice City True Stories", &[0x13EE_0A98, 0x4284_67BC]),
    ("Final Act", &[0x07A2_E422, 0xFCC8_CE6E, 0xAC15_AD09, 0xD136_F74B]),
    ("The Safe Trap", &[0x3DE6_41DB, 0xDBFC_7E05, 0x6AA4_1B56]),
    ("F*ck, Marry, Murder", &[0x97AD_8B4C, 0xA898_2D21, 0xFAF6_D1E5, 0x61D7_9FA5, 0x7058_3CA6, 0xC587_E704]),
];
/// The one thing on demand that is no podcast, so a sound that is no episode is taken for it.
const NO_PODCAST: &str = "The Sniper of La Perle";

/// What the player hears: the station, or what the player of the phone plays. None for what is not known.
pub fn playing(g: &Game) -> Option<&'static Station> {
    if g.radio != PLAYER {
        return find(g.radio);
    }
    let name = (g.track > 0).then(|| EPISODES.iter().find(|e| e.1.contains(&g.track)).map_or(NO_PODCAST, |e| e.0))?;
    STATIONS.iter().find(|s| s.name == name)
}

/// The station with this number, None for one that is not known.
pub fn find(radio: i64) -> Option<&'static Station> {
    // asked for every light: the names are not turned into numbers each time
    static BY_NUMBER: OnceLock<HashMap<i64, &'static Station>> = OnceLock::new();
    BY_NUMBER.get_or_init(|| STATIONS.iter().flat_map(|s| s.ids.iter().map(move |id| (hash(id), s))).collect()).get(&radio).copied()
}

impl Station {
    /// The number of its first name.
    pub fn hash(&self) -> i64 {
        hash(self.ids[0])
    }

    /// Between its two colours, 0 to 1.
    pub fn color(&self, k: f64, t: f64) -> Rgb {
        if self.moves == Moves::Rainbow { hue(k * 0.5 + t / 24.0) } else { mix(self.colors[0], self.colors[1], k) }
    }
}

impl Station {
    /// What of the sound its light goes with, 0 to 1.
    pub fn follows(&self, beat: &Beat) -> f64 {
        match self.moves {
            Moves::Pulse | Moves::Rainbow | Moves::Bass => beat.bass,
            Moves::Shards => beat.treble,
            Moves::Voice => beat.voice,
            Moves::Sway | Moves::Wave => beat.loud,
        }
    }
}

/// What the lights follow in the station's own sound, each 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Beat {
    /// How far the music leads, 0 to 1. The rest goes by the clock.
    pub live: f64,
    pub bass: f64,
    pub treble: f64,
    pub voice: f64,
    /// The same, but quicker down again, so that every word shows, and more of it for a low voice.
    pub speech: f64,
    pub loud: f64,
    /// No flashes: slow for all.
    pub calm: bool,
    at: Option<f64>,
}

impl Beat {
    /// Once a frame. `levels`: what is heard, None if it is not to be followed. `react`: how many times as quickly as
    /// usual it goes down again.
    pub fn hear(&mut self, now: f64, levels: Option<&Levels>, calm: bool, react: f64) {
        let dt = self.at.map_or(0.0, |at| (now - at).clamp(0.0, 0.2));
        (self.at, self.calm) = (Some(now), calm);
        let levels = levels.filter(|_| !calm);
        // a word's pause is none; after a longer one it goes by the clock until there is something to hear
        let heard = levels.is_some_and(|l| l.music_for(now) > 0.0);
        self.live = (self.live + if heard { dt } else { -dt } / 0.8).clamp(0.0, 1.0);
        let b = levels.map_or([0.0; crate::sound::BANDS], |l| l.bands);
        let top = |range: std::ops::Range<usize>| b[range].iter().copied().fold(0.0, f64::max).min(1.0);
        // up at once, down softly: speech would flicker
        let follow = |v: &mut f64, to: f64, down: f64| *v += (to - *v) * (dt / if to > *v { 0.03 } else { down / react }).min(1.0);
        follow(&mut self.bass, top(0..2), 0.12);
        follow(&mut self.treble, top(4..8), 0.15);
        follow(&mut self.voice, top(2..6), 0.35);
        follow(&mut self.speech, (top(2..6) * 1.6).min(1.0), 0.15);
        follow(&mut self.loud, levels.map_or(0.0, |l| ((l.left + l.right) * 0.75).max(top(0..8) * 0.7).min(1.0)), 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stations_are_known_by_the_game_s_numbers() {
        // as the game's own lists have them
        for (number, name) in [(0x8AA1_5692, "WKTT"), (0x52D5_C2C4, "Symphony FM"), (0x5869_FB39, "The Chamber 106.6"), (0xA7E5_57A1, "VCRR"), (0xF208_2835, "Back Country Radio"), (0x8929_0E4E, "Flash FM"), (0x1E46_DD6F, "Radio La Ola"), (0xE3D4_F136, "Circoloco Records Radio"), (0xE7C6_1CA5, "The Safe Trap"), (0x4229_204A, "Drunk Kings"), (0x52F8_9B7A, "F*ck, Marry, Murder"), (0x167D_345F, "Vice City True Stories"), (0x8ED8_DC4E, "Final Act")] {
            assert_eq!(find(number).map(|s| s.name), Some(name));
        }
        // as the game's menu of stations names them
        for (id, name) in [("radio_kaleidoscope", "Kaleidoscope FM"), ("radio_worldwide_fm", "Worldwide FM"), ("radio_afrobank_fm", "AfroBank FM"), ("radio_on_u", "Radio On-U"), ("radio_leonida_jazz", "Leonida Jazz Radio"), ("radio_gloriana_blues", "Gloriana Blues Radio"), ("radio_thevault", "The Vault"), ("radio_laperle", "The Sniper of La Perle"), ("radio_mudclub", "Thrillbilly Mud Club Radio")] {
            assert_eq!(find(hash(id)).map(|s| s.name), Some(name));
        }
        assert_eq!(OFF, 0x077E_9145);
        assert!([0, -1, OFF, 305, 0x5CF9_AF69].iter().all(|n| find(*n).is_none()));
        let mut all: Vec<i64> = STATIONS.iter().flat_map(|s| s.ids).map(|id| hash(id)).collect();
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
        for (i, s) in STATIONS.iter().enumerate() {
            assert!(STATIONS[..i].iter().all(|o| o.colors != s.colors && o.name != s.name), "{}", s.name);
        }
    }

    #[test]
    fn the_player_of_the_phone_is_known_by_its_sound() {
        let on = |radio: i64, track: i64| playing(&Game { vehicle: true, radio, track, ..Game::NOON }).map(|s| s.name);
        for (name, sounds) in EPISODES {
            assert!(sounds.iter().all(|n| on(PLAYER, *n) == Some(name)), "{name}");
        }
        assert_eq!([on(PLAYER, 0x1234_5678), on(PLAYER, 0), on(PLAYER, -1), on(OFF, 0x0352_91C5)], [Some(NO_PODCAST), None, None, None]);
        assert_eq!(on(hash("radio_wktt"), 0x0352_91C5), Some("WKTT")); // a station is what it is
        let mut all: Vec<i64> = EPISODES.iter().flat_map(|e| e.1).copied().collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 20);
    }

    #[test]
    fn what_is_heard_is_followed() {
        let mut beat = Beat::default();
        let mut run = |from: i32, to: i32, levels: &dyn Fn(f64) -> Option<Levels>, calm: bool| {
            (from..to).for_each(|i| beat.hear(f64::from(i) / 50.0, levels(f64::from(i) / 50.0).as_ref(), calm, 1.0));
            beat
        };
        assert_eq!(run(0, 100, &|_| None, false).live, 0.0);
        let on = run(200, 300, &|t| Some(Levels::synthetic(t)), false);
        assert!(on.live == 1.0 && on.voice > 0.0 && on.loud > 0.0);
        assert_eq!(run(300, 400, &|_| Some(Levels::default()), false).live, 0.0); // silence
        assert_eq!(run(400, 500, &|t| Some(Levels::synthetic(t)), true).live, 0.0); // no flashes
    }
}
