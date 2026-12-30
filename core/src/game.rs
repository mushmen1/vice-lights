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
    /// hollow. -1: it does not say so clearly.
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
pub const CLUBS: [i64; 5] = [
    0xb72c_8e35_42d5_07ee_u64 as i64, // NINE1NINE
    0x9121_a41e_2241_a178_u64 as i64, // The Vault
    0xce36_abd4_777c_722a_u64 as i64, // Jack of Hearts
    0xcb58_fa30_4711_df48_u64 as i64, // Delights Cabaret
    0xd201_e42a_94e5_651a_u64 as i64, // The Rusty Anchor
];

impl Game {
    pub fn in_club(&self) -> bool {
        self.interior > 0 && (self.own_club || CLUBS.contains(&self.interior_name))
    }

    /// No game yet.
    pub const NONE: Self = Self {
        paused: false, wanted: 0, info: -1, heat: -1, known: -1, alert: -1, screen: -1, count: -1, blink: false, arrest: 0, evasion: -1, health: -1, max_health: -1, hour: 12, minute: 0, rain: 0, vehicle: false, speed: -1,
        siren: false, radio: 0, headphones: false, track: -1, left: -1, length: -1, swim: false, under: false, fire: false, focus: false, interior: 0, interior_name: 0, own_club: false, cash: -1,
        wind: -1, snow: 0, shots: 0, blast: false, black: false, switching: false, engine: -1, air: false, height: -1, chute: false, character: -1,
    };
    /// A quiet noon, in good health.
    pub const NOON: Self = Self { health: 100, max_health: 100, cash: 100, ..Self::NONE };

    pub fn radio_on(&self) -> bool {
        (self.vehicle || self.headphones) && self.radio > 0 && self.radio != crate::station::OFF
    }
}
