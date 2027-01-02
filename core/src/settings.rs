//! The switches and numbers of the effects.
use crate::signature::{Lamps, Signature};
use crate::tune::Tunes;

pub trait Value: Sized {
    fn read(text: &str) -> Option<Self>;
}
impl Value for bool {
    fn read(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Some(true),
            "false" | "0" | "no" | "off" => Some(false),
            _ => None,
        }
    }
}
impl Value for Tunes {
    fn read(_: &str) -> Option<Self> {
        None
    }
}
impl Value for f64 {
    fn read(text: &str) -> Option<Self> {
        text.parse().ok().filter(|v: &f64| v.is_finite())
    }
}

/// Where an effect plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Places(u8);

impl Places {
    pub const NONE: Self = Self(0);
    pub const PC: Self = Self(1);
    /// The ceiling.
    pub const SKY: Self = Self(2);
    /// The two beside the screen.
    pub const LAMPS: Self = Self(4);
    pub const FLOOR: Self = Self(8);
    pub const ROOM: Self = Self(14);
    /// The mouse, apart from the other lights of the PC (`PC`).
    pub const MOUSE: Self = Self(16);
    /// The keyboard, apart from the other lights of the PC as well.
    pub const KEYBOARD: Self = Self(32);
    pub const ALL: Self = Self(63);
    const NAMES: [(&'static str, Self); 7] = [("pc", Self::PC), ("sky", Self::SKY), ("lamps", Self::LAMPS), ("floor", Self::FLOOR), ("mouse", Self::MOUSE), ("keyboard", Self::KEYBOARD), ("ceiling", Self::SKY)];

    pub const fn and(self, more: Self) -> Self {
        Self(self.0 | more.0)
    }

    /// Those of them that are, or are not, among the others.
    pub fn among(self, others: Self, there: bool) -> Self {
        Self(self.0 & if there { others.0 } else { !others.0 })
    }

    fn as_pc(self, own: Self) -> Self {
        Self(self.0 & !Self::PC.0 | if self.has(own) { Self::PC.0 } else { 0 })
    }

    pub fn has(self, place: Self) -> bool {
        self.0 & place.0 != 0
    }

    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::NAMES[..6].iter().filter(move |n| self.has(n.1)).map(|n| n.0)
    }
}

/// Names with anything between them: "pc, ceiling" as well as ["pc","sky"].
impl Value for Places {
    fn read(text: &str) -> Option<Self> {
        let names = text.split(|c: char| !c.is_ascii_alphabetic()).filter(|n| !n.is_empty() && !n.eq_ignore_ascii_case("none"));
        names.map(|n| Self::NAMES.iter().find(|x| x.0.eq_ignore_ascii_case(n)).map(|x| x.1)).try_fold(Self::NONE, |all, one| Some(all.and(one?)))
    }
}

macro_rules! settings {
    ($($(#[$doc:meta])* $name:ident: $kind:ty = $default:expr,)*) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct Settings { $($(#[$doc])* pub $name: $kind,)* }

        impl Default for Settings {
            fn default() -> Self { Self { $($name: $default,)* } }
        }

        impl Settings {
            /// Sets one by its name, within safe limits. False for a name or value that is not known.
            pub fn set(&mut self, name: &str, text: &str) -> bool {
                let known = match name {
                    $(stringify!($name) => Value::read(text.trim()).map(|v| self.$name = v).is_some(),)*
                    _ => false,
                };
                self.limit();
                known
            }
        }
    };
}

settings! {
    enabled: bool = true,
    /// No flashes: for people who are sensitive to flashing light.
    calm: bool = false,
    police: bool = true,
    /// The stars on the keys F1 to F6 of a keyboard.
    star_keys: bool = true,
    /// ... in red as well, while the police still watch the area.
    star_heat: bool = true,
    /// Seconds between red and blue in the room; never under 0.4.
    police_seconds: f64 = 0.5,
    low_health: bool = true,
    low_health_percent: f64 = 30.0,
    hit: bool = true,
    /// The player shoots.
    shots: bool = true,
    /// Something explodes nearby.
    blasts: bool = true,
    escaped: bool = true,
    dead: bool = true,
    /// The police caught the player.
    busted: bool = true,
    cash: bool = true,
    /// From Jason to Lucia and back.
    character: bool = true,
    /// Time of day on the ceiling.
    sky: bool = true,
    /// Pink and cyan at night.
    neon: bool = true,
    /// Every station has its own colours.
    radio: bool = true,
    /// ... and moves with what it plays. Off: at a pace of its own.
    radio_live: bool = true,
    /// The floor is the speedometer.
    speed: bool = true,
    /// km/h at which the speedometer is red.
    top_speed: f64 = 200.0,
    /// Of an engine's condition: below it the damage shows.
    damage_percent: f64 = 40.0,
    /// The vehicle's engine gives up.
    damage: bool = true,
    /// Parachute, helicopter, plane.
    flying: bool = true,
    /// A vehicle that is off the ground for a while.
    jump: bool = true,
    water: bool = true,
    focus: bool = true,
    fire: bool = true,
    rain: bool = true,
    lightning: bool = true,
    interior: bool = true,
    /// Music turns lights into an equalizer. Off: nowhere, whatever the next two say.
    sound: bool = true,
    /// While the radio plays, in a vehicle or in headphones. Where a station's colours were chosen as well, this shows.
    sound_radio: bool = true,
    /// In the clubs, see `game::CLUBS`.
    sound_indoors: bool = true,
    /// What each of them shows: an effect of its own, see `signature`, or the equalizer.
    club_nine1nine: Signature = Signature::new(0),
    club_terrace: Signature = Signature::new(7),
    club_vault: Signature = Signature::new(11),
    club_vault_up: Signature = Signature::new(15),
    club_jack: Signature = Signature::new(21),
    club_studio: Signature = Signature::new(28),
    club_delights: Signature = Signature::new(31),
    club_anchor: Signature = Signature::new(36),
    club_vyb: Signature = Signature::new(44),
    /// How the lamps of the room share the music of a club.
    club_lamps: Lamps = Lamps::Strongest,
    /// Percent, of each light in a club and nowhere else: of its effect, or of the ambience where it shows none. Not of
    /// what happens to the player.
    club_bright_keyboard: f64 = 100.0,
    club_bright_mouse: f64 = 100.0,
    club_bright_pc: f64 = 100.0,
    club_bright_sky: f64 = 100.0,
    club_bright_lamps: f64 = 100.0,
    club_bright_floor: f64 = 100.0,
    /// Lights that go with music listen to the radio itself, and elsewhere wait for a regular beat. Off: to all the PC plays.
    sound_music_only: bool = false,
    /// How high the bars go, in percent: 100 as they are measured.
    sound_strength: f64 = 100.0,
    /// With the radio each band of the equalizer is measured by its own loudest. Off: all by the loudest of them, which is
    /// the bass.
    sound_balanced: bool = true,
    /// The same in clubs.
    sound_balanced_clubs: bool = true,
    /// Percent: how strong the wave of light is that a new song sends. 0: none.
    radio_wave: f64 = 80.0,
    /// F7 to F12 show how far the song is.
    radio_bar: bool = true,
    /// Not by its name: see `Tunes::set`.
    tunes: Tunes = Tunes::default(),
    /// The lights show what is on the screen ...
    ambilight: bool = false,
    police_at: Places = Places::ALL,
    low_health_at: Places = Places::ALL,
    hit_at: Places = Places::PC.and(Places::LAMPS).and(Places::MOUSE).and(Places::KEYBOARD),
    shots_at: Places = Places::PC.and(Places::LAMPS).and(Places::MOUSE).and(Places::KEYBOARD),
    blasts_at: Places = Places::ALL,
    escaped_at: Places = Places::ALL,
    dead_at: Places = Places::ALL,
    busted_at: Places = Places::ALL,
    cash_at: Places = Places::LAMPS.and(Places::FLOOR),
    character_at: Places = Places::ALL,
    sky_at: Places = Places::ROOM,
    neon_at: Places = Places::LAMPS,
    radio_at: Places = Places::LAMPS,
    /// Which of those show the colours of the station without any movement.
    radio_still_at: Places = Places::NONE,
    speed_at: Places = Places::FLOOR,
    damage_at: Places = Places::PC.and(Places::FLOOR).and(Places::MOUSE).and(Places::KEYBOARD),
    flying_at: Places = Places::ALL,
    jump_at: Places = Places::ALL,
    water_at: Places = Places::ROOM,
    focus_at: Places = Places::ROOM,
    fire_at: Places = Places::ROOM,
    rain_at: Places = Places::ROOM,
    lightning_at: Places = Places::SKY,
    interior_at: Places = Places::ROOM,
    sound_radio_at: Places = Places::ALL,
    sound_indoors_at: Places = Places::ALL,
    ambilight_at: Places = Places::ALL,
    /// Every light of the PC by itself: patterns that move, and colours as the eye sees them. Off: plain colours.
    gradient: bool = true,
    /// The lights of the room take part.
    room: bool = true,
    /// Percent, of everything on the PC's lights.
    pc_brightness: f64 = 100.0,
    /// Percent, while nothing happens: time of day, radio, speedometer, water ...
    normal_brightness: f64 = 100.0,
    /// Percent.
    ambilight_brightness: f64 = 100.0,
    /// Percent: how strong the flash of a shot is ...
    shots_strength: f64 = 70.0,
    /// ... and the ball of fire of an explosion.
    blasts_strength: f64 = 100.0,
}

impl Settings {
    /// What the place of this number shows, see `Game::venue`.
    pub fn signature(&self, venue: usize) -> Signature {
        [self.club_nine1nine, self.club_terrace, self.club_vault, self.club_vault_up, self.club_jack, self.club_studio, self.club_delights, self.club_anchor, self.club_vyb].get(venue).copied().unwrap_or_default()
    }

    /// The same settings as the mouse or the keyboard sees them: `PC` stands where an effect was chosen for it.
    pub fn for_device(&self, own: Places) -> Self {
        let mut fx = self.clone();
        for at in [&mut fx.police_at, &mut fx.low_health_at, &mut fx.hit_at, &mut fx.shots_at, &mut fx.blasts_at, &mut fx.escaped_at, &mut fx.dead_at, &mut fx.busted_at, &mut fx.cash_at, &mut fx.character_at, &mut fx.sky_at, &mut fx.neon_at, &mut fx.radio_at, &mut fx.radio_still_at, &mut fx.speed_at, &mut fx.damage_at, &mut fx.flying_at, &mut fx.jump_at, &mut fx.water_at, &mut fx.focus_at, &mut fx.fire_at, &mut fx.rain_at, &mut fx.lightning_at, &mut fx.interior_at, &mut fx.sound_radio_at, &mut fx.sound_indoors_at, &mut fx.ambilight_at] {
            *at = at.as_pc(own);
        }
        fx.club_bright_pc = if own == Places::MOUSE { fx.club_bright_mouse } else { fx.club_bright_keyboard };
        fx
    }

    fn limit(&mut self) {
        self.police_seconds = self.police_seconds.clamp(0.4, 2.0); // seizure risk below 0.4
        self.low_health_percent = self.low_health_percent.clamp(5.0, 90.0);
        self.top_speed = self.top_speed.clamp(60.0, 400.0);
        self.damage_percent = self.damage_percent.clamp(5.0, 100.0);
        self.sound_strength = self.sound_strength.clamp(50.0, 200.0);
        self.radio_wave = self.radio_wave.clamp(0.0, 100.0);
        for percent in [&mut self.club_bright_keyboard, &mut self.club_bright_mouse, &mut self.club_bright_pc, &mut self.club_bright_sky, &mut self.club_bright_lamps, &mut self.club_bright_floor, &mut self.pc_brightness, &mut self.normal_brightness, &mut self.ambilight_brightness, &mut self.shots_strength, &mut self.blasts_strength] {
            *percent = percent.clamp(5.0, 100.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_stay_within_safe_limits() {
        let mut fx = Settings::default();
        assert!(fx.set("police_seconds", "0.05") && fx.set("calm", "yes") && fx.set("top_speed", "9999"));
        assert_eq!((fx.police_seconds, fx.calm, fx.top_speed), (0.4, true, 400.0));
        for (name, text) in [("unknown", "1"), ("calm", "maybe"), ("police_seconds", "NaN"), ("top_speed", "")] {
            let before = fx.clone();
            assert!(!fx.set(name, text), "{name}");
            assert_eq!(fx, before);
        }
    }

    #[test]
    fn places_go_by_their_names() {
        let mut fx = Settings::default();
        for (text, want) in [("pc, Ceiling", Places::PC.and(Places::SKY)), (r#"["lamps","floor"]"#, Places::LAMPS.and(Places::FLOOR)), ("", Places::NONE), ("none", Places::NONE)] {
            assert!(fx.set("neon_at", text));
            assert_eq!(fx.neon_at, want);
        }
        assert!(!fx.set("neon_at", "pc, moon"));
        assert_eq!(Places::ALL.names().collect::<Vec<_>>(), ["pc", "sky", "lamps", "floor", "mouse", "keyboard"]);
    }
}
