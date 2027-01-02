//! Reads the game's values. Only on the tick thread, and only reading.
use vice_lights_core::game::Game;
use vice_lights_core::station::OFF;

use crate::vicehook::Event;
use crate::vise::Host;

/// The money in the player's inventory. Its count is what is in the purse. The quantity in a pathset
/// (0x96F2DE61), which VISE's helpers ask for, is always 20000, whatever the purse holds.
const CASH: u64 = 0x7C40_7083;

macro_rules! natives {
    ($($field:ident: $name:literal,)*) => {
        /// The game functions used, by their hash. One this loader does not know is None and its value stays -1.
        pub struct Natives { $($field: Option<u64>,)* }
        impl Natives {
            /// With the names of those that are missing.
            pub fn find(host: &Host) -> (Self, Vec<&'static str>) {
                let found = Self { $($field: host.native($name).or_else(|| host.native(other_name($name)?)),)* };
                let missing = [$(($name, found.$field.is_none()),)*];
                (found, missing.into_iter().filter(|m| m.1).map(|m| m.0).collect())
            }

            /// The name of a function by its hash, for the log.
            fn name(&self, hash: u64) -> &'static str {
                $(if self.$field == Some(hash) { return $name; })*
                "none"
            }
        }
    };
}

natives! {
    player: "PLAYER::PLAYER_PED_ID",
    wanted: "PLAYER::GET_PLAYER_WANTED_LEVEL",
    health: "ENTITY::GET_ENTITY_HEALTH",
    max_health: "ENTITY::GET_ENTITY_MAX_HEALTH",
    hour: "CLOCK::GET_CLOCK_HOURS",
    minute: "CLOCK::GET_CLOCK_MINUTES",
    rain: "MISC::GET_RAIN_LEVEL",
    in_vehicle: "PED::IS_PED_IN_ANY_VEHICLE",
    vehicle: "PED::GET_VEHICLE_PED_IS_USING",
    speed: "ENTITY::GET_ENTITY_SPEED",
    siren: "VEHICLE::IS_VEHICLE_SIREN_ON",
    radio: "AUDIO::_GET_PLAYER_RADIO_STATION_HASH",
    own_radio: "AUDIO::_GET_LOCAL_PLAYER_RADIO_IS_ON",
    car_radio: "AUDIO::_GET_ENTITY_RADIO_IS_ON",
    track: "AUDIO::GET_CURRENT_TRACK_SOUND_NAME",
    track_left: "AUDIO::_GET_CURRENT_TRACK_TIME_REMAINING",
    track_length: "AUDIO::_GET_CURRENT_TRACK_DURATION",
    swim: "PED::IS_PED_SWIMMING",
    under: "PED::IS_PED_SWIMMING_UNDER_WATER",
    fire: "FIRE::IS_ENTITY_ON_FIRE",
    focus: "PLAYER::IS_SPECIAL_ABILITY_ACTIVE",
    interior: "INTERIOR::GET_INTERIOR_FROM_ENTITY",
    interior_name: "INTERIOR::GET_INTERIOR_LOCATION_AND_NAMEHASH",
    room: "INTERIOR::GET_ROOM_KEY_FROM_ENTITY",
    inventory: "INVENTORY::_INVENTORY_GET_INVENTORY_ID_FROM_PED",
    wind: "MISC::GET_WIND_SPEED",
    snow: "MISC::GET_SNOW_LEVEL",
    shooting: "PED::IS_PED_SHOOTING",
    coords: "ENTITY::GET_ENTITY_COORDS",
    explosion: "FIRE::IS_EXPLOSION_IN_SPHERE",
    engine: "VEHICLE::GET_VEHICLE_ENGINE_HEALTH",
    air: "ENTITY::IS_ENTITY_IN_AIR",
    height: "ENTITY::GET_ENTITY_HEIGHT_ABOVE_GROUND",
    chute: "PED::GET_PED_PARACHUTE_STATE",
    free_fall: "PED::IS_PED_IN_PARACHUTE_FREE_FALL",
    black: "CAM::IS_SCREEN_FADED_OUT",
    fading: "CAM::IS_SCREEN_FADING_OUT",
    switching: "STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS",
    character: "PLAYER::VI_GET_PLAYER_CHARACTER_HASH",
    amount: "INVENTORY::_INVENTORY_GET_ITEM_QUANTITY_WITH_ITEMID",
}

/// ViceHook and VISE do not call all of the game's functions the same.
fn other_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "CAM::IS_SCREEN_FADED_OUT" => "CAMERA::IS_SCREEN_FADED_OUT",
        "CAM::IS_SCREEN_FADING_OUT" => "CAMERA::IS_SCREEN_FADING_OUT",
        "PLAYER::VI_GET_PLAYER_CHARACTER_HASH" => "PLAYER::_GET_PLAYER_CHARACTER_HASH",
        "INVENTORY::_INVENTORY_GET_ITEM_QUANTITY_WITH_ITEMID" => "INVENTORY::_INVENTORY_GET_INVENTORY_ITEM_COUNT_WITH_ITEMID",
        _ => return None,
    })
}

/// LAW::_HAS_LAW_LOST_TRACK_OF_PED, by its number: loaders name it differently (build 1.0.2.1).
const WANTED_INFO: u64 = 0x67F5_50CE_A206_9617;

/// LAW::_GET_EVASION_STATE_FOR_PED: the figure, which of the chases, and whether one that is over counts.
const EVASION: u64 = 0x336F_F3B1_61B9_577A;

/// The condition of an engine in percent. This game has 1 for a new one and 0 for one that is gone, not 1000 as those
/// before it: taken for that, every engine was at its end.
fn condition(health: f32) -> i64 {
    (health * 100.0).clamp(0.0, 100.0).round() as i64
}

/// An explosion within this many metres shows.
const NEAR: f32 = 60.0;

/// What is read together in one tick. Every call into the game costs a good part of a millisecond on some
/// runners, and all of them at once made the game stutter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// Who the player is. Seldom: the handle stays the same for a long time.
    Player,
    Health,
    Wanted,
    Vehicle,
    Water,
    Body,
    Purse,
    Sky,
}

/// The health most often, for a hit shows at once; then the stars and the vehicle; the rest once a round.
const ORDER: [Part; 16] = {
    use Part::*;
    [Health, Vehicle, Wanted, Water, Health, Vehicle, Player, Body, Health, Vehicle, Wanted, Purse, Health, Vehicle, Wanted, Sky]
};

pub struct Reader {
    natives: Natives,
    game: Game,
    ped: Option<[u64; 2]>,
    /// The vehicle the player is in.
    car: Option<[u64; 2]>,
    /// The game has said of a vehicle that its radio is on: from then on its no is believed as well.
    tells_radio: bool,
    /// What the radio of the vehicle does, and how many times in a row it was silent though it is switched on.
    state: fn() -> Option<i64>,
    silent: u32,
    /// How many times in a row there was no radio to look at.
    none: u32,
    /// The interior whose name was asked for.
    inside: i64,
    next: usize,
    /// Counts the times the player's turn came.
    rounds: u32,
    /// Somebody else is played now: the figure is another one.
    renew: bool,
    /// ViceHook tells of the stars, vehicles and the player's figure. The game is asked as well, but for the figure
    /// only seldom.
    told: bool,
    /// The stars and the vehicle by ViceHook's word alone, to see whether it comes.
    heard: (i64, bool),
    /// Everything is read, as at the start.
    all: bool,
    /// How often the game said something else than the events.
    missed: u32,
    /// What the game said last, word for word.
    pub said: Said,
    pub track: Track,
    /// What was read last, and how long it took.
    pub last: (Part, std::time::Duration),
    /// The call of it that took longest.
    pub slowest: (&'static str, std::time::Duration),
}

/// What the game answered about the vehicle and its radio, word for word. For the log only.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Said {
    /// In a vehicle.
    pub inside: bool,
    /// The station, None while it was not asked for.
    pub station: Option<i64>,
    /// Whether the radio of the vehicle is switched on, what it does (`stations::state`), and whether what the player
    /// carries is on.
    pub car: Option<bool>,
    pub state: Option<i64>,
    pub own: Option<bool>,
}

/// What a station plays now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub radio: i64,
    /// The number of its sound, 0 nothing, -1 without an answer.
    pub sound: i64,
    /// In seconds, -1 unknown.
    pub left: i64,
    pub length: i64,
}

impl Track {
    pub const NONE: Self = Self { radio: 0, sound: -1, left: -1, length: -1 };
}

/// Where the game writes something, as it wants it to lie.
#[repr(C, align(16))]
struct Room([u64; 4]);

impl Reader {
    pub fn new(natives: Natives) -> Self {
        Self { natives, game: Game::NONE, ped: None, car: None, tells_radio: false, state: crate::stations::state, silent: u32::MAX, none: 0, inside: 0, next: 0, rounds: 0, renew: false, told: false, heard: (0, false), all: false, missed: 0, said: Said::default(), track: Track::NONE, last: (Part::Player, std::time::Duration::ZERO), slowest: ("none", std::time::Duration::ZERO) }
    }

    /// Reads the next part. The game as far as it is known; None while there is no player, as in a loading
    /// screen. With a new player everything is read once.
    pub fn step(&mut self, host: &Host) -> Option<Game> {
        let began = std::time::Instant::now();
        let part = ORDER[self.next % ORDER.len()];
        self.next += 1;
        self.slowest = ("none", std::time::Duration::ZERO);
        if self.ped.is_none() {
            self.all = true;
            [Part::Player, Part::Health, Part::Wanted, Part::Vehicle, Part::Water, Part::Body, Part::Purse, Part::Sky].into_iter().for_each(|p| self.read(p, host));
            self.all = false;
        } else {
            self.read(part, host);
        }
        if self.renew {
            [Part::Player, Part::Body, Part::Health].into_iter().for_each(|p| self.read(p, host));
        }
        self.last = (part, began.elapsed());
        self.ped.map(|_| self.game)
    }

    /// Whether ViceHook tells what happens. What it told before anybody listened is lost, a new figure as well:
    /// the one of the loading screen would be read for ever, and it is dead some time.
    pub fn listen(&mut self, told: bool) {
        self.renew |= told && !self.told;
        self.told = told;
    }

    /// What ViceHook told.
    pub fn hear(&mut self, event: Event) {
        match event {
            Event::Wanted(stars) => {
                self.heard.0 = stars.clamp(0, 6);
                self.game.wanted = self.heard.0;
            }
            Event::Vehicle(inside) => (self.heard.1, self.game.vehicle) = (inside, inside),
            Event::Died => self.game.health = 0,
            Event::Spawned => self.renew = true,
        }
    }

    /// The player's figure as the game gives it now, not as it was a while ago.
    pub fn figure(&self, host: &Host) -> Option<[u64; 2]> {
        host.call(self.natives.player?, &[]).ok().map(|r| [r[0], r[1]]).filter(|h| *h != [0, 0])
    }

    /// The stars the game draws, how many, whether they flash, and whether the police have the
    /// player. The game as it is with that.
    pub fn drawn(&mut self, screen: i64, count: i64, blink: bool, arrest: i64) -> Game {
        (self.game.blink, self.game.arrest) = (blink, arrest);
        (self.game.screen, self.game.count) = (screen, if screen > 0 { count } else { -1 });
        self.game
    }

    /// What the police know: the heat, what of the player, and what only begins.
    /// `over`: no chase runs any more. The game as it is with that.
    pub fn law(&mut self, law: crate::heat::Law, over: bool) -> Game {
        if over && self.game.info == 0 {
            self.game.info = 1;
        }
        (self.game.heat, self.game.known, self.game.alert) = (law.heat, law.known, law.alert);
        self.game
    }

    /// In every frame: the game says only in the very frame of a shot that the player shoots.
    pub fn watch(&mut self, host: &Host) {
        if let (Some(ped), Some(shooting)) = (self.ped, self.natives.shooting)
            && host.call(shooting, &ped).is_ok_and(|r| r[0] as u32 != 0)
        {
            self.game.shots += 1;
        }
    }

    fn read(&mut self, part: Part, host: &Host) {
        // Each value sits in the low 32 bits of its cell, except where it is a 64-bit one.
        let slowest = std::cell::Cell::new(self.slowest);
        let call = |f: Option<u64>, args: &[u64]| {
            let began = std::time::Instant::now();
            let answer = f.and_then(|f| host.call(f, args).ok());
            if began.elapsed() > slowest.get().1 {
                slowest.set((self.natives.name(f.unwrap_or(0)), began.elapsed()));
            }
            answer
        };
        let int = |f, args: &[u64]| call(f, args).map_or(-1, |r| i64::from(r[0] as i32));
        let yes = |f, args: &[u64]| call(f, args).is_some_and(|r| r[0] as u32 != 0);
        let float = |f, args: &[u64], scale: f32| {
            call(f, args).map(|r| f32::from_bits(r[0] as u32)).filter(|v| v.is_finite()).map_or(-1, |v| (v * scale + 0.5).floor() as i64)
        };
        // An entity handle takes two cells, and so does an argument that is one.
        let entity = |f, args: &[u64]| call(f, args).map(|r| [r[0], r[1]]).filter(|h| *h != [0, 0]);
        // The game is asked for the stars and the vehicle every time: waiting for ViceHook's word kept the radio dark for
        // half a minute where it does not come, and a call takes a hundredth of a millisecond. Now and then what
        // ViceHook said is held against it
        let checks = !self.told || self.all || self.rounds % 40 == 0;
        let compares = self.told && !self.all;
        let (n, g, seat) = (&self.natives, &mut self.game, &mut self.car);
        let plays = |radio: i64| {
            let seconds = |f| call(f, &[radio as u64]).map_or(-1.0, |r| f32::from_bits(r[0] as u32));
            let (left, length) = (seconds(n.track_left), seconds(n.track_length));
            // seconds, by what is known of it; no episode has six hours, so more than that would be thousandths
            let scale = if length > 21600.0 { 0.001 } else { 1.0 };
            let whole = |v: f32| if v.is_finite() && v >= 0.0 { (v * scale) as i64 } else { -1 };
            Track { radio, sound: call(n.track, &[radio as u64]).map_or(-1, |r| i64::from(r[0] as u32)), left: whole(left), length: whole(length) }
        };
        let mut fresh = false;
        // Asking who the player is took 17 to 27 ms on a runner, every other call a hundredth of a millisecond,
        // and the answer stays the same for a long time: twice a minute is enough, and at once when the health
        // cannot be read any more. Where ViceHook tells of a new figure, seldom;
        // but somebody dead may be the figure of before.
        if part == Part::Player {
            self.rounds += 1;
            if std::mem::take(&mut self.renew) || self.ped.is_none() || self.rounds % if self.told { 160 } else { 40 } == 0 || (g.health == 0 && self.rounds % 4 == 0) || g.health < 0 {
                self.ped = entity(n.player, &[]);
            }
        }
        let Some(ped) = self.ped else {
            self.slowest = slowest.get();
            return;
        };
        let [a, b] = ped;
        match part {
            Part::Player => {}
            Part::Health => {
                g.health = int(n.health, &ped);
                // Here because the game knows of an explosion for about 0.3 seconds only (measured in the game).
                // A place takes two cells, as the game gives it; -1 for any kind of explosion
                let at = call(n.coords, &[a, b, 0]);
                let part = |v: u64| f32::from_bits(v as u32);
                g.at = at.map(|at| [part(at[0]), part(at[0] >> 32), part(at[1])]).filter(|at| at.iter().all(|v| v.is_finite())).map(|at| at.map(|v| (v * 10.0).round() as i64));
                g.blast = at.is_some_and(|at| yes(n.explosion, &[u64::from(u32::MAX), at[0], at[1], u64::from(NEAR.to_bits())]));
                let was = std::mem::replace(&mut g.black, yes(n.black, &[]) || yes(n.fading, &[]));
                self.renew |= was && !g.black; // after a loading screen
                let before = std::mem::replace(&mut g.switching, yes(n.switching, &[]));
                self.renew |= before && !g.switching;
            }
            Part::Wanted => {
                g.wanted = int(n.wanted, &ped).clamp(0, 6);
                if checks {
                    let before = std::mem::replace(&mut self.heard.0, g.wanted);
                    self.missed += u32::from(compares && before != g.wanted);
                }
                (g.info, g.evasion) = if g.wanted > 0 { (int(Some(WANTED_INFO), &ped), int(Some(EVASION), &[a, b, 0, 0])) } else { (-1, if g.alert > 1 { int(Some(EVASION), &[a, b, 0, 0]) } else { -1 }) };
            }
            Part::Vehicle => {
                g.vehicle = yes(n.in_vehicle, &[a, b, 0, 0, 0]);
                if checks {
                    let before = std::mem::replace(&mut self.heard.1, g.vehicle);
                    self.missed += u32::from(compares && before != g.vehicle);
                }
                let mut said = Said { inside: g.vehicle, ..Said::default() };
                let on_before = g.radio;
                (g.speed, g.siren, g.radio, g.air) = (-1, false, 0, false);
                let before = *seat;
                *seat = g.vehicle.then(|| entity(n.vehicle, &[a, b, 0])).flatten();
                if *seat != before {
                    (self.silent, self.none) = (u32::MAX, 0); // not to be heard until it plays
                    (g.engine, g.height) = (-1, -1); // another one's
                }
                if g.vehicle {
                    if let Some(car) = *seat {
                        g.speed = float(n.speed, &car, 3.6); // m/s to km/h
                        g.siren = yes(n.siren, &car);
                        g.air = yes(n.air, &car);
                    }
                    g.headphones = false;
                }
                // the same question for both: the game answers for what the player carries first, if that is on
                if g.vehicle || g.headphones {
                    g.radio = call(n.radio, &[]).map_or(-1, |r| i64::from(r[0] as u32));
                    said.station = Some(g.radio);
                    // The station stays chosen when the radio of a vehicle is switched off. The 1: the switch alone
                    if let Some(on) = seat.and_then(|[c, d]| call(n.car_radio, &[c, d, 1])).map(|r| r[0] as u32 != 0) {
                        self.tells_radio |= on;
                        // Switched on is not yet to be heard: in a parked car it is on already, and plays later. The
                        // lights showed its station all the while. The engine does not matter: it can play without.
                        // Where the state cannot be read the switch counts
                        said.state = (self.state)();
                        self.none = if said.state == Some(-1) { self.none.saturating_add(1) } else { 0 };
                        // none for some seconds: a vehicle whose radio is kept elsewhere, then the switch counts as well
                        let silent = matches!(said.state, Some(0 | 5)) || (1..30).contains(&self.none);
                        self.silent = if silent && on { self.silent.saturating_add(1) } else if on { 0 } else { u32::MAX };
                        // a moment of silence while the station changes is none
                        let plays = on && self.silent < 3;
                        // its no counts once it has said yes, and in the first vehicle of a game, whose radio is still
                        // off, when the state says the same: the station showed there after 20 seconds without a sound
                        let believed = self.tells_radio || matches!(said.state, Some(0 | 5));
                        said.car = Some(on);
                        if !on && believed {
                            said.own = Some(yes(n.own_radio, &[]));
                        }
                        if !plays && believed && said.own != Some(true) {
                            g.radio = OFF;
                        }
                    }
                }
                self.said = said;
                fresh = g.radio != on_before;
            }
            Part::Water => {
                (g.swim, g.under, g.fire) = (yes(n.swim, &ped), yes(n.under, &ped), yes(n.fire, &ped));
                let who = call(n.character, &[0]).map_or(-1, |r| i64::from(r[0] as u32));
                self.renew |= who > 0 && g.character != who;
                g.character = who;
                // 1 it opens, 2 it is open
                g.chute = matches!(int(n.chute, &ped), 1 | 2) || yes(n.free_fall, &ped);
            }
            Part::Body => {
                g.headphones = !g.vehicle && yes(n.own_radio, &[]);
                (g.focus, g.interior, g.max_health) = (yes(n.focus, &[a, b, 0]), int(n.interior, &ped), int(n.max_health, &[a, b, 0]));
                // right after the door it may not be there yet: then once more, for else the club stays unknown
                if g.interior != self.inside || g.interior > 0 && g.interior_name == 0 {
                    self.inside = g.interior;
                    // where it is, 16 bytes, and its name, 8: with room to spare
                    let (mut place, mut name) = (Room([0; 4]), Room([0; 4]));
                    if g.interior > 0 {
                        call(n.interior_name, &[g.interior as u64, (&raw mut place) as u64, (&raw mut name) as u64]);
                    }
                    g.interior_name = unsafe { (&raw const name.0[0]).read_volatile() } as i64;
                }
                // a club has other music in another room
                g.room = if g.interior > 0 { call(n.room, &ped).map_or(0, |r| i64::from(r[0] as u32)) } else { 0 };
                if let Some([c, d]) = *seat {
                    let engine = call(n.engine, &[c, d]).map(|r| f32::from_bits(r[0] as u32)).filter(|v| v.is_finite());
                    g.engine = engine.map_or(-1, condition);
                    g.height = float(n.height, &[c, d, 0], 1.0);
                }
            }
            Part::Purse => {
                g.cash = match int(n.inventory, &ped) {
                    -1 | 0 => -1,
                    id => int(n.amount, &[id as i32 as u32 as u64, CASH, 1]),
                };
                fresh = true; // once a round, for the next episode
            }
            Part::Sky => {
                (g.hour, g.minute, g.rain) = (int(n.hour, &[]), int(n.minute, &[]), float(n.rain, &[], 100.0));
                (g.snow, g.wind) = (float(n.snow, &[], 100.0), float(n.wind, &[], 1.0));
            }
        }
        if fresh {
            self.track = if g.radio_on() { plays(g.radio) } else { Track::NONE };
            (g.track, g.left, g.length) = (self.track.sound, self.track.left, self.track.length);
        }
        self.slowest = slowest.get();
        // Once can be an event that is still on its way. More often: they do not come, as after a reload of ViceHook
        if self.missed > 2 {
            (self.told, self.missed) = (false, 0);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::vise::{Handle, NativeCall, OK, Str, Tick};
    use std::ffi::c_void;
    use std::cell::Cell;

    // Each test has its own game: tests run side by side
    thread_local! {
        static CALLS: Cell<usize> = const { Cell::new(0) };
        static NAMED: Cell<usize> = const { Cell::new(0) }; // how often a name was asked for
        static HEALTH: Cell<i32> = const { Cell::new(150) };
        static HOUR: Cell<i32> = const { Cell::new(9) };
        static WHO: Cell<i32> = const { Cell::new(1) };
        static PED: Cell<i32> = const { Cell::new(7) };
        static SHOOTS: Cell<i32> = const { Cell::new(0) };
        static INSIDE: Cell<i32> = const { Cell::new(0) };
        static LISTENS: Cell<i32> = const { Cell::new(0) };
        static STARS: Cell<i32> = const { Cell::new(0) };
        static STATION: Cell<i64> = const { Cell::new(0x8AA1_5692) };
        static TRACK: Cell<(u32, f32, f32)> = const { Cell::new((0, 0.0, 0.0)) }; // the sound, what is left, how long
        static CAR_RADIO: Cell<i32> = const { Cell::new(0) };
        static STATE: Cell<Option<i64>> = const { Cell::new(None) };
        static PLACE: Cell<(i32, u32)> = const { Cell::new((0, 0)) }; // the interior and its name
    }

    /// A function's number, made of its name.
    fn number(name: &[u8]) -> u64 {
        name.iter().fold(7u64, |n, byte| n.wrapping_mul(31).wrapping_add(u64::from(*byte)))
    }

    extern "C" fn log(_: *mut c_void, _: i32, _: Str) {}
    extern "C" fn tick(_: *mut c_void, _: Tick, _: *mut c_void, _: *mut Handle) -> i32 {
        OK
    }
    extern "C" fn untick(_: *mut c_void, _: Handle) -> i32 {
        OK
    }
    extern "C" fn capability(_: *mut c_void, _: Str, there: *mut i32) -> i32 {
        unsafe { *there = 1 };
        OK
    }
    extern "C" fn resolve(_: *mut c_void, name: Str, hash: *mut u64) -> i32 {
        unsafe { *hash = number(std::slice::from_raw_parts(name.data, name.len)) };
        OK
    }
    extern "C" fn invoke(_: *mut c_void, hash: u64, call: *mut NativeCall) -> i32 {
        CALLS.set(CALLS.get() + 1);
        let is = |name: &str| hash == number(name.as_bytes());
        let value = match () {
            // the player's figure, by both ways to it
            () if is("PLAYER::PLAYER_PED_ID") || is("PLAYER::GET_PLAYER_PED") => PED.get(),
            () if is("PLAYER::VI_GET_PLAYER_CHARACTER_HASH") => WHO.get(),
            () if is("PED::IS_PED_IN_ANY_VEHICLE") => INSIDE.get(),
            () if is("PLAYER::GET_PLAYER_WANTED_LEVEL") => STARS.get(),
            () if is("AUDIO::_GET_LOCAL_PLAYER_RADIO_IS_ON") => LISTENS.get(),
            () if is("AUDIO::_GET_ENTITY_RADIO_IS_ON") => CAR_RADIO.get(),
            () if is("AUDIO::_GET_PLAYER_RADIO_STATION_HASH") => STATION.get() as i32,
            () if is("AUDIO::GET_CURRENT_TRACK_SOUND_NAME") => TRACK.get().0 as i32,
            () if is("AUDIO::_GET_CURRENT_TRACK_TIME_REMAINING") => TRACK.get().1.to_bits() as i32,
            () if is("AUDIO::_GET_CURRENT_TRACK_DURATION") => TRACK.get().2.to_bits() as i32,
            () if is("INTERIOR::GET_INTERIOR_FROM_ENTITY") => PLACE.get().0,
            () if is("INTERIOR::GET_INTERIOR_LOCATION_AND_NAMEHASH") => {
                NAMED.set(NAMED.get() + 1);
                unsafe { ((*call).args[2] as *mut u64).write(PLACE.get().1.into()) };
                0
            }
            () if is("PED::IS_PED_SHOOTING") => SHOOTS.get(),
            () if is("ENTITY::GET_ENTITY_HEALTH") => HEALTH.get(),
            () if is("CLOCK::GET_CLOCK_HOURS") => HOUR.get(),
            _ => 0,
        };
        unsafe { (*call).returns = [value as u32 as u64, 1, 0, 0] };
        OK
    }

    /// A game that answers every call at once.
    pub fn host() -> Host {
        Host {
            size: size_of::<Host>() as u32, abi_major: 1, abi_minor: 1, ctx: std::ptr::null_mut(), log, register_tick: tick, unregister_tick: untick,
            query_capability: capability, register_ui: std::ptr::null(), unregister_ui: std::ptr::null(), invoke_native: invoke,
            invoke_interface: std::ptr::null(), resolve_native_name: resolve,
        }
    }

    /// The loading screen has a figure of its own. It was read for ever: no shots, no explosions, and red light once
    /// it was gone.
    /// VISE's own scripts and a mod that reads the game's code say the same: 1 is a new one.
    #[test]
    fn a_new_engine_is_whole() {
        assert_eq!([1.0, 0.794, 0.4, 0.05, 0.0].map(condition), [100, 79, 40, 5, 0]);
        assert_eq!([-4000.0, 1.2].map(condition), [0, 100]);
    }

    #[test]
    fn the_figure_of_the_loading_screen_is_forgotten() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.step(&host);
        PED.set(8); // nobody listens yet
        reader.listen(true);
        reader.step(&host);
        assert_eq!(reader.ped, Some([8, 1]));
        // Dead, and another figure lives, without a word from ViceHook
        HEALTH.set(0);
        PED.set(9);
        (0..ORDER.len() * 6).for_each(|_| _ = reader.step(&host));
        assert_eq!(reader.ped, Some([9, 1]));
    }

    /// Right after the door the game may not know the name yet. It was asked for once, and a club stayed dark.
    #[test]
    fn the_name_of_an_interior_is_asked_for_until_it_is_there() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        let mut rounds = |n: usize| (0..ORDER.len() * n).fold(0, |last, _| reader.step(&host).map_or(last, |g| g.interior_name));
        PLACE.set((5, 0));
        assert_eq!(rounds(6), 0);
        assert!(NAMED.get() > 1);
        PLACE.set((5, 77));
        assert_eq!(rounds(6), 77);
        let asked = NAMED.get();
        assert_eq!((rounds(6), NAMED.get()), (77, asked)); // and no more once it is known
        PLACE.set((0, 77));
        assert_eq!((rounds(6), NAMED.get()), (0, asked));
    }

    #[test]
    fn the_radio_plays_in_a_vehicle_and_in_headphones() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.step(&host);
        let mut now = |inside: i32, listens: i32| {
            (INSIDE.set(inside), LISTENS.set(listens));
            let game = (0..ORDER.len() * 2).map(|_| reader.step(&host).unwrap()).last().unwrap();
            (game.radio_on(), game.headphones)
        };
        // on foot the game still names the station of the last car
        assert_eq!([now(0, 0), now(0, 1), now(1, 1), now(1, 0), now(0, 0)], [(false, false), (true, true), (true, false), (true, false), (false, false)]);
    }

    /// ViceHook can be there and say nothing: the radio stayed dark for 28 seconds in the game, and the vehicle was
    /// left as late.
    #[test]
    fn a_vehicle_and_the_stars_are_seen_at_once_without_a_word_from_vicehook() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.step(&host);
        reader.listen(true);
        (0..ORDER.len() * 2).for_each(|_| _ = reader.step(&host));
        for on in [true, false, true, false, true] {
            (INSIDE.set(on.into()), STARS.set(if on { 3 } else { 0 }));
            let seen = |is: &mut dyn FnMut() -> bool| (0..ORDER.len()).position(|_| is());
            let vehicle = seen(&mut || reader.step(&host).unwrap().vehicle == on).unwrap();
            let stars = seen(&mut || (reader.step(&host).unwrap().wanted == 3) == on).unwrap();
            assert!(vehicle < 5 && stars < 8, "{vehicle} {stars}");
        }
        // and what it does say counts at once
        reader.hear(Event::Vehicle(false));
        assert!(!reader.game.vehicle);
    }

    /// Which song or episode plays and how much of it is left.
    #[test]
    fn the_episode_and_what_is_left_of_it() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.step(&host);
        INSIDE.set(1);
        let mut now = |station: i64, track: (u32, f32, f32)| {
            (STATION.set(station), TRACK.set(track));
            let g = (0..ORDER.len()).map(|_| reader.step(&host).unwrap()).last().unwrap();
            assert_eq!((g.track, g.left, g.length), (reader.track.sound, reader.track.left, reader.track.length));
            (g.track, g.left, g.length)
        };
        let episode = 0x3DE6_41DB;
        let player = vice_lights_core::station::PLAYER;
        assert_eq!(now(player, (episode, 90.6, 1800.0)), (episode.into(), 90, 1800));
        assert_eq!(now(player, (0xDBFC_7E05, 1_790_000.0, 25_200_000.0)), (0xDBFC_7E05, 1790, 25200)); // thousandths
        assert_eq!(now(player, (episode, f32::NAN, -1.0)), (episode.into(), -1, -1));
        assert_eq!(now(0x8AA1_5692, (5, 9.0, 200.0)), (5, 9, 200));
        INSIDE.set(0);
        assert_eq!(now(0x8AA1_5692, (5, 9.0, 200.0)), (-1, -1, -1));
    }

    #[test]
    fn the_radio_of_a_vehicle_can_be_off() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.step(&host);
        let mut now = |inside: i32, plays: i32| {
            (INSIDE.set(inside), CAR_RADIO.set(plays));
            (0..ORDER.len() * 2).map(|_| reader.step(&host).unwrap()).last().unwrap().radio_on()
        };
        // a game that never says yes is not believed
        assert_eq!([now(1, 0), now(1, 1), now(1, 0), now(1, 1), now(0, 0), now(1, 0)], [true, true, false, true, false, false]);
        // what the player carries still plays
        LISTENS.set(1);
        assert!(now(1, 0));
    }

    /// The first car of a game was parked with its radio on: its station showed for 15 seconds, and nothing was to be
    /// heard. But a radio can play without the engine.
    #[test]
    fn a_radio_that_is_on_shows_once_it_plays() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.state = || STATE.get();
        reader.step(&host);
        let mut now = |inside: i32, on: i32, state: Option<i64>| {
            (INSIDE.set(inside), CAR_RADIO.set(on), STATE.set(state));
            (0..ORDER.len() * 2).map(|_| reader.step(&host).unwrap()).last().unwrap().radio_on()
        };
        // parked; it plays; switched off and on
        assert_eq!([now(1, 1, Some(0)), now(1, 1, Some(2)), now(1, 0, Some(0)), now(1, 1, Some(2))], [false, true, false, true]);
        // out, into the next parked one, and one without a station
        assert_eq!([now(0, 1, None), now(1, 1, Some(0)), now(1, 1, Some(5)), now(1, 1, Some(1))], [false, false, false, true]);
        // where it cannot be read: the switch
        assert_eq!([now(1, 1, None), now(1, 0, None), now(1, 1, None)], [true, false, true]);
        // not there yet, right after getting in; and one that never is
        assert_eq!([now(0, 1, None), now(1, 1, Some(-1)), now(1, 1, Some(2)), now(0, 1, None), now(1, 1, Some(-1))], [false, false, true, false, false]);
        assert!((0..4).map(|_| now(1, 1, Some(-1))).last().unwrap());
        // one look at a silence between two stations is none
        STATE.set(Some(2));
        (0..ORDER.len()).for_each(|_| _ = reader.step(&host));
        STATE.set(Some(0));
        while reader.last.0 != Part::Vehicle {
            reader.step(&host);
        }
        reader.step(&host);
        assert!((0..4).all(|_| reader.step(&host).unwrap().radio_on()));
        (0..ORDER.len()).for_each(|_| _ = reader.step(&host));
        assert!(!reader.game.radio_on());
    }

    /// The first vehicle of a game with its radio off: the game had not said of any that it is on, so its no did not count,
    /// and after 20 seconds the station that was chosen showed, without a sound.
    #[test]
    fn a_radio_that_was_never_on_is_off() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.state = || STATE.get();
        reader.step(&host);
        let mut now = |on: i32, listens: i32, state: Option<i64>| {
            (INSIDE.set(1), CAR_RADIO.set(on), LISTENS.set(listens), STATE.set(state));
            (0..ORDER.len() * 2).map(|_| reader.step(&host).unwrap()).last().unwrap().radio_on()
        };
        assert_eq!([now(0, 0, Some(0)), now(0, 0, Some(5)), now(0, 0, Some(0))], [false; 3]);
        // what the player carries plays all the same, and the radio once it is switched on
        assert_eq!([now(0, 1, Some(0)), now(0, 0, Some(0)), now(1, 0, Some(2)), now(0, 0, Some(0))], [true, false, true, false]);
        // where the state cannot be read a game that never says yes is not believed, as before
        let mut other = Reader::new(Natives::find(&host).0);
        other.state = || None;
        CAR_RADIO.set(0);
        assert!((0..ORDER.len() * 3).filter_map(|_| other.step(&host)).last().unwrap().radio_on());
    }

    #[test]
    fn a_chase_that_is_over_is_no_sight_of_the_player() {
        let mut reader = Reader::new(Natives::find(&host()).0);
        let law = crate::heat::Law { heat: 0, known: 0, alert: 0 };
        let mut info = |info: i64, over: bool| {
            (reader.game.wanted, reader.game.info) = (1, info);
            reader.law(law, over).info
        };
        assert_eq!([info(0, false), info(0, true), info(1, true), info(-1, true)], [0, 1, 1, -1]);
    }

    #[test]
    fn what_vicehook_tells_counts_at_once() {
        let host = host();
        let count = |told: bool| {
            let mut reader = Reader::new(Natives::find(&host).0);
            reader.step(&host);
            reader.listen(told);
            reader.step(&host);
            reader.next = 0;
            CALLS.set(0);
            (0..ORDER.len()).for_each(|_| assert!(reader.step(&host).is_some()));
            (reader, CALLS.get())
        };
        let ((_, asked), (mut reader, told)) = (count(false), count(true));
        assert!(told <= asked, "{told} calls instead of {asked}");
        reader.hear(Event::Wanted(3));
        reader.hear(Event::Vehicle(true));
        let game = reader.step(&host).unwrap();
        assert_eq!((game.wanted, game.vehicle), (3, true));
        reader.hear(Event::Died);
        assert_eq!(reader.game.health, 0);
        PED.set(9);
        reader.hear(Event::Spawned);
        reader.step(&host);
        assert_eq!(reader.ped, Some([9, 1]));
        // Nothing comes any more and the game says otherwise, again and again: it is not relied on any more
        for _ in 0..41 * 6 {
            for _ in 0..ORDER.len() {
                reader.step(&host);
            }
            reader.hear(Event::Wanted(3));
        }
        assert!(!reader.told);
    }

    #[test]
    fn another_character_is_another_figure() {
        let host = host();
        let mut reader = Reader::new(Natives::find(&host).0);
        reader.step(&host);
        (WHO.set(2), PED.set(8));
        (0..ORDER.len()).for_each(|_| assert!(reader.step(&host).is_some()));
        assert_eq!((reader.game.character, reader.ped), (2, Some([8, 1]))); // and not only half a minute later
        reader.watch(&host);
        SHOOTS.set(1);
        reader.watch(&host);
        assert_eq!(reader.game.shots, 1);
    }

    #[test]
    fn the_game_is_read_a_few_values_at_a_time() {
        let host = host();
        let (natives, missing) = Natives::find(&host);
        assert!(missing.is_empty());
        let mut reader = Reader::new(natives);
        // everything once, so that nothing is shown that is not known
        let game = reader.step(&host).unwrap();
        let first = CALLS.replace(0);
        assert!((game.health, game.hour, game.vehicle) == (150, 9, false) && first > 10, "{first} calls");
        HEALTH.set(40);
        HOUR.set(22);
        let mut most = 0;
        let seen: Vec<(i64, i64)> = (0..ORDER.len()).map(|_| {
            let game = reader.step(&host).unwrap();
            most = most.max(CALLS.replace(0));
            (game.health, game.hour)
        }).collect();
        // never more than a handful of calls in one tick; the health follows within two, the clock within a round
        assert!(most <= 6, "{most} calls in one tick");
        assert_eq!((seen[0], seen[3], seen[ORDER.len() - 3], seen[ORDER.len() - 2]), ((150, 9), (40, 9), (40, 9), (40, 22)));
        assert!(reader.slowest.0.contains("::"), "{}", reader.slowest.0);
    }
}
