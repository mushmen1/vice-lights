//! What the game says. A value it does not give is -1, so one failing read never stops the rest.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Game {
    pub paused: bool,
    pub wanted: i64,
    /// What the police know: 0 while the stars are solid white (they see the player), 1 while they are grey or
    /// flashing, -1 unknown.
    pub info: i64,
    /// The search that goes on once the stars are gone, 0 to 6, -1 unknown.
    pub heat: i64,
    /// What the police know of the player: 1 the face, 2 the clothes, 4 the vehicle, added up. -1 unknown.
    pub known: i64,
    /// What begins before there is a level: 1 an officer sees something, 2 to 7 a chase was opened and
    /// has one star less than that, 0 nothing, also with stars that are left, -1 unknown.
    pub alert: i64,
    /// The stars as the game itself draws them: 0 none, 1 grey, 2 white, 3 red, 4 grey
    /// and flashing, 5 red with white in turn, right now white, 6 white and
    /// hollow, 7 one that flashes while nobody is after him yet. -1: it does not say so clearly.
    pub screen: i64,
    /// How many it draws, 0 or less if it does not say.
    pub count: i64,
    /// The stars it draws flash. `screen` has that for the grey ones already.
    pub blink: bool,
    /// 1 while the police are arresting the player, 2 once they have him, else 0.
    pub arrest: i64,
    /// The game's own state of the chase, 0 to 6. What each means is not known yet: only for the log.
    pub evasion: i64,
    pub health: i64,
    pub max_health: i64,
    pub hour: i64,
    pub minute: i64,
    /// Percent.
    pub rain: i64,
    pub vehicle: bool,
    /// km/h
    pub speed: i64,
    pub siren: bool,
    /// The station's hash, 0 or less without one.
    pub radio: i64,
    /// On foot, and the radio plays in the player's headphones.
    pub headphones: bool,
    /// The song or episode that plays: the number of its sound, 0 nothing, -1 unknown. Only while the radio is on.
    pub track: i64,
    /// How many seconds of that are left, and how long it is, -1 unknown.
    pub left: i64,
    pub length: i64,
    pub swim: bool,
    pub under: bool,
    pub fire: bool,
    pub focus: bool,
    pub interior: i64,
    /// The name of that interior as a number, the same in every session. 0: not known.
    pub interior_name: i64,
    /// The room of it the player is in, 0 where there is none.
    pub room: i64,
    /// Where the player is, in tenths of a metre: to the east, to the north, up. None until it was asked for.
    pub at: Option<[i64; 3]>,
    /// The player has said that this place is a club.
    pub own_club: bool,
    pub cash: i64,
    /// As the game says it: about 2 on a usual day, 15 in a thunderstorm.
    pub wind: i64,
    /// Percent.
    pub snow: i64,
    /// Counts up while the player shoots.
    pub shots: i64,
    /// Something explodes nearby.
    pub blast: bool,
    /// The picture is black, or on its way there.
    pub black: bool,
    /// The game changes from one character to the other.
    pub switching: bool,
    /// Percent, of the vehicle the player is in.
    pub engine: i64,
    /// The vehicle has left the ground.
    pub air: bool,
    /// Metres between the vehicle and the ground, -1 on foot.
    pub height: i64,
    /// With a parachute, or on the way down before it opens.
    pub chute: bool,
    /// Who is played, by the hash of the name: `JASON`, `LUCIA` or somebody else.
    pub character: i64,
}

pub const JASON: i64 = 0x072B_3FF4;
pub const LUCIA: i64 = 0xD058_819F;

/// The clubs, by the name of their interior. There any music counts, and nowhere else indoors: a neighbour's radio has a
/// beat as well.
pub const CLUBS: [i64; 6] = [
    0xb72c_8e35_42d5_07ee_u64 as i64, // NINE1NINE
    0x9121_a41e_2241_a178_u64 as i64, // The Vault
    0xce36_abd4_777c_722a_u64 as i64, // Jack of Hearts
    0xcb58_fa30_4711_df48_u64 as i64, // Delights Cabaret
    0xd201_e42a_94e5_651a_u64 as i64, // The Rusty Anchor
    0xec43_b536_190d_e654_u64 as i64, // VYB, by its name in the game (sb01_clb_1_override): only a mission goes there
];

/// What is to be heard in a club. The game has a station for each, off the wheel, by a name that begins with "hidden_radio_":
/// so it is known from the place, and nothing has to be guessed from the sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Music {
    /// By its number.
    Station(i64),
    /// What has a number and is no station: the mixes of a booth (dj_mixes_the_vault).
    Mixes,
}

/// VYB: the bar in it, for its number is only known by its name.
const VYB: ([i64; 2], i64) = ([19_850, 11_580], 450);
/// Between the two dance floors of The Vault: the bar of the lower one is 4.4 m up, that of the upper one 12.6 m.
const VAULT_UPSTAIRS: i64 = 85;
/// The terrace of NINE1NINE, from and to, in tenths of a metre: somebody walked round it, always 7.6 m up, and here are
/// two or three metres more. It is outdoors for the game, but has the music of the club. The street is 3 m up.
const TERRACE: [(i64, i64); 3] = [(-6_885, -6_690), (4_610, 4_865), (65, 105)];

/// The recording studio over the Jack of Hearts, by its rooms: room_studio_a_control, room_studio_a_tracking,
/// room_studio_b_control, room_studio_b_tracking, room_studio_storage. For the game it is the same interior.
const STUDIO: [i64; 5] = [0xe491_e00e, 0xf846_1f73, 0xda48_3ac2, 0x8fef_0cdc, 0x549f_8a76];
/// Its music: one song, over and over ("F*** These Hoes", in the game's files hidden_wax_fth_studio). Of the stations that
/// play around there this is the only one whose name does not say that it is another.
pub const STUDIO_MUSIC: i64 = 0x5499_1618;

/// The jukebox of a bar: the game's hidden_radio_jukebox.
pub const JUKEBOX: i64 = 0xc774_fde1;

/// What a place plays instead of its station: in The Rusty Anchor that one ends as soon as somebody chooses a song at the
/// jukebox.
pub fn instead(station: i64) -> Option<i64> {
    (station == crate::station::hash("hidden_radio_rusty_anchor")).then_some(JUKEBOX)
}

impl Game {
    /// In the recording studio over the Jack of Hearts.
    pub fn in_studio(&self) -> bool {
        self.club() == Some(2) && STUDIO.contains(&self.room)
    }

    pub fn in_club(&self) -> bool {
        self.interior > 0 && self.own_club || self.club().is_some()
    }

    /// Whether the player is within so many tenths of a metre of there, whatever the height.
    pub fn near(&self, [x, y]: [i64; 2], far: i64) -> bool {
        self.at.is_some_and(|at| (at[0] - x).pow(2) + (at[1] - y).pow(2) <= far * far)
    }

    /// Which of `CLUBS` the player is in.
    fn club(&self) -> Option<usize> {
        if self.interior <= 0 {
            let there = self.at.is_some_and(|at| at.iter().zip(TERRACE).all(|(v, (from, to))| (from..=to).contains(v)));
            return (there && !self.vehicle).then_some(0);
        }
        let by_name = CLUBS.iter().position(|c| *c == self.interior_name);
        by_name.or_else(|| self.near(VYB.0, VYB.1).then_some(5))
    }

    /// Which place with effects of its own the player is in, by its number in `signature::VENUES`: a club, and apart from it
    /// the terrace of NINE1NINE, the upper floor of The Vault and the studio over the Jack of Hearts.
    pub fn venue(&self) -> Option<usize> {
        Some(match self.club()? {
            0 => usize::from(self.interior <= 0),
            1 => 2 + usize::from(self.at.is_some_and(|at| at[2] >= VAULT_UPSTAIRS)),
            2 => 4 + usize::from(self.in_studio()),
            club => club + 3,
        })
    }

    /// A night in that place, for trying out what it shows.
    pub fn in_venue(venue: usize) -> Self {
        let night = Self { hour: 23, interior: 1, ..Self::NOON };
        match venue {
            1 => Self { interior: 0, at: Some([-6_800, 4_800, 76]), ..night },
            2 | 3 => Self { interior_name: CLUBS[1], at: Some([0, 0, if venue == 2 { 44 } else { 126 }]), ..night },
            5 => Self { interior_name: CLUBS[2], room: STUDIO[0], ..night },
            _ => Self { interior_name: CLUBS[[0, 0, 0, 0, 2, 2, 3, 4, 5][venue.min(8)]], ..night },
        }
    }

    /// What is to be heard in the club the player is in. None where it is not known: in one the player has named.
    pub fn club_music(&self) -> Option<Music> {
        let name = match self.club()? {
            0 => "hidden_radio_nine1nine_club",
            1 if self.at.is_some_and(|at| at[2] >= VAULT_UPSTAIRS) => return Some(Music::Mixes),
            1 => "hidden_radio_vault_club_lower",
            2 if self.in_studio() => return Some(Music::Station(STUDIO_MUSIC)),
            2 => "hidden_radio_jack_of_hearts_night_club",
            3 => "hidden_radio_delights",
            4 => "hidden_radio_rusty_anchor",
            _ => "hidden_radio_vyb_club",
        };
        Some(Music::Station(crate::station::hash(name)))
    }

    /// No game yet.
    pub const NONE: Self = Self {
        paused: false, wanted: 0, info: -1, heat: -1, known: -1, alert: -1, screen: -1, count: -1, blink: false, arrest: 0, evasion: -1, health: -1, max_health: -1, hour: 12, minute: 0, rain: 0, vehicle: false, speed: -1,
        siren: false, radio: 0, headphones: false, track: -1, left: -1, length: -1, swim: false, under: false, fire: false, focus: false, interior: 0, interior_name: 0, room: 0, at: None, own_club: false, cash: -1,
        wind: -1, snow: 0, shots: 0, blast: false, black: false, switching: false, engine: -1, air: false, height: -1, chute: false, character: -1,
    };
    /// A quiet noon, in good health.
    pub const NOON: Self = Self { health: 100, max_health: 100, cash: 100, ..Self::NONE };

    pub fn radio_on(&self) -> bool {
        (self.vehicle || self.headphones) && self.radio > 0 && self.radio != crate::station::OFF
    }
}
