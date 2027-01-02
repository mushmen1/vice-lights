//! The heat that stays once the wanted stars are gone, and what the police know of the player, read out of the game
//! itself, so that VISE alone is enough. Where it lies was found by ViceHook (src/heatfields.cpp, MIT, Ethan Aldrich)
//! and Kerosene's research for build 1.0.2.1: a component of the player leads to the police's records of him. What the
//! game itself keeps of the player's crimes was found by KillianG/gta6-mod-sdk (src/game/wanted.cpp, MIT).
//!
//! Nothing is written. Memory is only read through Windows, which says no to a bad address instead of crashing. Three
//! small functions of the game are called, all only if its first bytes are the ones expected.
use std::ffi::c_void;
use std::time::{Duration, Instant};

use crate::vise::Host;
use vice_lights_engine::win;

const TIMESTAMP: u32 = 0x6AF7_83D4;
/// The figure behind a script's handle.
const FIGURE: (usize, &[u8]) = (0x0526_E340, &[0x56, 0x48, 0x83, 0xEC, 0x20, 0xE8, 0x86, 0x8F, 0x1C, 0xFB, 0x48, 0x85, 0xC0, 0x74, 0x1E, 0x48]);
/// The component with the records, by the figure's number. It starts so, and after an address of 4 bytes goes on so.
const COMPONENT: (usize, &[u8]) = (0x00C7_FF90, &[0xB8, 0x11, 0x05, 0x00, 0x00, 0x48, 0x8D, 0x15]);
const GOES_ON: &[u8] = &[0xC4, 0xE2, 0x78, 0xF7, 0xC1, 0x4C, 0x69, 0xC0, 0x38, 0x02, 0x00, 0x00];

const LIVE: u32 = 0x6B14_18B5;
const TIERS: [u32; 6] = [0xDCE6_E966, 0xB846_A9F9, 0x7989_9614, 0x622E_EB4E, 0x5D81_EFFB, 0x9326_A70C];
/// Where a record keeps what was seen: the face, the clothes, the vehicle.
const LOOKS: [std::ops::Range<usize>; 3] = [0x10..0x30, 0x30..0x3C, 0x70..0x78];

/// LAW::_GET_RECOGNITION_STATE_FOR_PED_APPEARANCE, _IDENTITY and _VEHICLE: 3 if the police would know the player as he
/// is now, 1 if not. In the game's code the first compares hair, hat, glasses and mask, the second the clothes, and the
/// third the vehicle he is in. Their options: what a chase that runs knows; what the records of the heat know; of these
/// only the ones for the place he is in.
const RECOGNISED: [u64; 3] = [0x1386_2361_F7FD_A81F, 0xB436_A07F_7A99_227E, 0x030E_16E5_AB6D_70F9];
/// The police, by the hash of "law". Their records lie under the same number.
const LAW: u64 = 0x11CA_4541;

/// What the game keeps of a figure's crimes, by its number.
const CRIMES: (usize, &[u8]) = (0x04F6_8B80, &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00]);
/// The chases that run, up to three, and one that was only just reported. These bits all set: none.
const CHASES: [usize; 3] = [0x56F0, 0x58D0, 0x5AB0];
const REPORTED: usize = 0x56F4;
const NO_CHASE: u32 = 0x1_FFFF;
/// 3 while an officer watches the player do something and has not called it in: one star flashes, without a level.
const SIGHTED: usize = 0x5F84;
/// Bit 3: the player is in the area of a heat, whatever he looks like. Bit 2: there is one somewhere.
const HERE: usize = 0xCC8D;
/// The stars. The game's own question for them says 0 as long as nobody confirmed the chase.
const LEVEL: usize = 0x5F2C;
/// Bit 1: the police are arresting him. The game's own IS_PLAYER_BEING_ARRESTED looks here.
const ARREST: usize = 0xCCC0;

/// The part of a figure that leads to the player, by the figure's number: only what this code would do is done, with
/// the three addresses in it. The player there is 0 while he plays, 1 dead, 2 arrested.
const PLAYER: (usize, &[u8; 72]) = (0x04DA_6540, &[
    0x89, 0xC8, 0x25, 0, 0, 0x3E, 0, 0x3D, 0, 0, 0x06, 0, 0x75, 0x3A, 0x81, 0xE1, 0xFF, 0xFF, 0x01, 0, 0x0F, 0xAF, 0x0D, 0x71, 0x89, 0xE1, 0x05, 0x48, 0x8B, 0x05, 0x76, 0x89, 0xE1, 0x05, 0x83, 0xC1, 0x33, 0x0F, 0xB7, 0x04, 0x48, 0x48,
    0x3D, 0xFF, 0xFF, 0, 0, 0x74, 0x17, 0x48, 0x8B, 0x0D, 0x70, 0x89, 0xE1, 0x05, 0x48, 0x0F, 0xAF, 0x81, 0x38, 0x03, 0, 0, 0x48, 0x03, 0x81, 0x30, 0x03, 0, 0, 0xC3,
]);
const PARTS: [usize; 3] = [0x0ABB_EECC, 0x0ABB_EED8, 0x0ABB_EEE8];

/// What the game's scripts say of the stars on the screen: SET_UI_STATE_COLOUR, _SET_UI_STATE and the byte beside them
/// write into the object behind the first address, _SET_WANTED_RESPONSE_MODE to the last. Each with the code that writes.
const SCREEN: usize = 0x0AB7_3228;
const COLOUR: (usize, &[u8]) = (0x04C0_2B10, &[0x48, 0x8B, 0x05, 0x11, 0x07, 0xF7, 0x05, 0x89, 0x88, 0x2C, 0x31, 0, 0, 0xC3]);
const COUNT: (usize, &[u8]) = (0x05F3_60A0, &[0x48, 0x8B, 0x05, 0x81, 0xD1, 0xC3, 0x04, 0x89, 0x88, 0x28, 0x31, 0, 0, 0xC3]);
const ACTIVE: (usize, &[u8]) = (0x05F3_60B0, &[0x48, 0x8B, 0x05, 0x71, 0xD1, 0xC3, 0x04, 0x88, 0x88, 0x30, 0x31, 0, 0, 0xC3]);
const PHASE: (usize, &[u8]) = (0x036E_3F70, &[0x89, 0x0D, 0x62, 0xA8, 0x81, 0x05, 0xC3]);
const PHASE_AT: usize = 0x08EF_E7D8;

const COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
/// GET_CURRENT_PED_WEAPON, and what it says of empty hands.
const WEAPON: (u64, i64) = (0x465F_E2AB_C578_1BB4, 0x5595_784F);
/// PLAYER::_IS_SWITCH_PARTNER_ACTIVE and _GET_PARTNER_PED.
const PARTNER: [u64; 2] = [0x1182_6210_DD98_00F0, 0xDA47_D31E_9BE2_9968];

/// What the scripts and the player's surroundings say beside that. -1: not known.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Notes {
    /// A hash: gray, white or red.
    pub colour: i64,
    pub count: i64,
    pub active: i64,
    /// 0 none, 1 the law arrives, 2 pursuit, 3 to 5 evasion, 6 heat.
    pub phase: i64,
    /// What is in his hand, 0 nothing.
    pub weapon: i64,
    /// How far away the other one of the two is, in steps, -1 without one.
    pub partner: i64,
    /// 1 while the stars flash. Seen in the game: in the search once he is out of it, and shortly before the heat ends.
    pub blink: i64,
}

impl Notes {
    pub const NONE: Self = Self { colour: -1, count: -1, active: -1, phase: -1, weapon: -1, partner: -1, blink: -1 };

    /// The stars as `Game::screen` has them, but only if all that is told of them goes together: none of it was made
    /// for others to read. `before`: they did go together once, so that no stars can be told from nothing at all.
    fn screen(&self, before: bool) -> i64 {
        match (self.colour, self.active, self.phase) {
            // seen in the game: grey is still at first, and flashes once he is out of their search. The mark for it says
            // so, and without it the phase
            (0xD411_401B, 1, phase @ 1..=5) => if self.blink == 1 || self.blink != 0 && phase > 3 { 4 } else { 1 },
            (0x875A_01C9, 1, 2) => 2,
            // the log of 2027-01-01, 18:02: one that flashed four times for 7 to 16 seconds, without a chase and without any
            // count of stars; the next time it was one
            (0x875A_01C9 | 0xD411_401B, 1, 0) if self.blink == 1 => 7,
            // white without being seen is the outline: turned so the moment they knew nothing of him any more
            (0x875A_01C9, 1, 1 | 3..=5) => 6,
            // while an officer looks at him in the heat, the colour changes twice a second
            (0x9872_324C, 1, 6) => 3,
            (0x875A_01C9, 1, 6) => 5,
            // out of the area of the heat it goes on, but nothing is drawn
            (0x9872_324C, 0, 6) | (_, 0, 0) if before => 0,
            _ => -1,
        }
    }

    pub fn colour(&self) -> String {
        match self.colour {
            -1 => "-1".into(),
            0 => "none".into(),
            0xD411_401B => "gray".into(),
            0x875A_01C9 => "white".into(),
            0x9872_324C => "red".into(),
            other => format!("{other:#x}"),
        }
    }
}

/// In steps that get longer, for the log must not get a line with every step he takes.
fn apart([a, b]: [[u64; 4]; 2]) -> i64 {
    let part = |c: [u64; 4]| [c[0] as u32, (c[0] >> 32) as u32, c[1] as u32].map(f32::from_bits);
    let (a, b) = (part(a), part(b));
    let d = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
    [0, 3, 5, 10, 15, 20, 30, 40, 50, 75, 100, 150, 200, 300].into_iter().rfind(|step| d >= *step as f32).unwrap_or(-1)
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(now: *mut [u16; 8]);
    fn GetCurrentProcess() -> *mut c_void;
    fn ReadProcessMemory(p: *mut c_void, from: *const c_void, to: *mut c_void, n: usize, got: *mut usize) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

pub fn bytes<const N: usize>(at: usize) -> Option<[u8; N]> {
    let (mut out, mut got) = ([0; N], 0);
    let ok = at > 0xFFFF && unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const c_void, out.as_mut_ptr().cast(), N, &mut got) } != 0;
    (ok && got == N).then_some(out)
}
pub fn number(at: usize) -> Option<u32> {
    bytes(at).map(u32::from_le_bytes)
}
pub fn address(at: usize) -> Option<usize> {
    bytes(at).map(u64::from_le_bytes).map(|a| a as usize).filter(|a| *a != 0)
}

/// What the entries of one of the game's maps point to. A map: how many groups, and where they are. A group: a byte for
/// each of 16 places, 0x80 for an empty one, then the places, each a number and an address.
fn entries(map: usize) -> Vec<usize> {
    let (Some(count), Some(groups)) = (number(map), address(map + 8)) else { return vec![] };
    let mut all = vec![];
    for group in (0..count.min(32) as usize).map_while(|g| bytes::<0x110>(groups + g * 0x110)) {
        for i in (0..16).filter(|i| group[*i] != 0x80) {
            let at = 0x10 + i * 16 + 8;
            all.push(u64::from_le_bytes(group[at..at + 8].try_into().unwrap()) as usize);
        }
    }
    all.retain(|a| *a != 0);
    all
}

/// The highest heat of the live records, 0 to 6, and what they hold of the player's looks, as `Game::known` counts.
fn records(component: usize) -> (i64, i64) {
    let (mut heat, mut known, mut seen) = (0, 0, 0);
    for list in entries(component + 0x58).into_iter().flat_map(entries) {
        let (Some(count), Some(array)) = (number(list + 4), address(list + 8)) else { continue };
        for record in (0..count.min(8) as usize).filter_map(|k| address(array + k * 8)).filter_map(bytes::<0xD8>) {
            let word = |at: usize| u32::from_le_bytes(record[at..at + 4].try_into().unwrap());
            if word(0xD4) != LIVE || word(4) != 1 || seen >= 16 {
                continue;
            }
            seen += 1;
            heat = heat.max(TIERS.iter().position(|t| *t == word(0xD0)).map_or(0, |i| i as i64 + 1));
            for (i, look) in LOOKS.iter().enumerate() {
                known |= i64::from(record[look.clone()].iter().any(|b| *b != 0)) << i;
            }
        }
    }
    (heat, known)
}

/// The handle as the game wants it: on an even address of 16.
#[repr(C, align(16))]
struct Handle([u64; 2]);

/// Where the game is, if it is the one this was made for.
pub fn game() -> Result<usize, &'static str> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    let stamp = number(base + 0x3C).and_then(|pe| number(base + pe as usize + 8));
    if stamp != Some(TIMESTAMP) {
        return Err("another build of the game");
    }
    let starts = |(at, first): (usize, &[u8])| bytes::<32>(base + at).is_some_and(|b| b.starts_with(first));
    let on = bytes::<32>(base + COMPONENT.0).is_some_and(|b| b[12..].starts_with(GOES_ON));
    if starts(FIGURE) && starts(COMPONENT) && starts(CRIMES) && on { Ok(base) } else { Err("the game's code is not as expected") }
}

/// How the player is, for the figure of this number. Nothing is called.
fn player(base: usize, [step, table, parts]: [usize; 3], id: u32) -> Option<i64> {
    bytes::<72>(base + PLAYER.0).filter(|code| code == PLAYER.1)?;
    let place = (id & 0x1_FFFF).wrapping_mul(number(base + step)?).wrapping_add(0x33);
    let which = bytes(address(base + table)? + place as usize * 2).map(u16::from_le_bytes).filter(|n| *n != 0xFFFF)?;
    let parts = address(base + parts)?;
    let part = address(parts + 0x330)?.checked_add(address(parts + 0x338)?.checked_mul(usize::from(which))?)?;
    number(address(part + 0x1080)? + 0xB8).map(|n| i64::from(n as i32))
}

/// What the game keeps of the player's crimes. -1: not known.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Crimes {
    pub chase: i64,
    pub reported: i64,
    pub sighted: i64,
    /// The lowest four bits of `HERE`.
    pub here: i64,
    pub level: i64,
    /// 1 while they arrest him.
    pub arrest: i64,
    /// The player: 0 plays, 1 dead, 2 arrested.
    pub player: i64,
}

impl Crimes {
    const NONE: Self = Self { arrest: -1, player: -1, chase: -1, reported: -1, sighted: -1, here: -1, level: -1 };

    fn of(at: usize) -> Self {
        let runs = |place: usize| number(at + place).map_or(-1, |c| i64::from(c & NO_CHASE != NO_CHASE));
        Self { player: -1, arrest: bytes::<1>(at + ARREST).map_or(-1, |b| i64::from(b[0] >> 1 & 1)), chase: CHASES.map(runs).into_iter().max().unwrap_or(-1), reported: runs(REPORTED), sighted: number(at + SIGHTED).map_or(-1, |n| i64::from(n as i32)), here: bytes::<1>(at + HERE).map_or(-1, |b| i64::from(b[0] & 15)), level: number(at + LEVEL).map_or(-1, |n| i64::from(n as i32)) }
    }

    /// As `Game::arrest` has it.
    pub fn hands(&self) -> i64 {
        match self {
            Self { player: 2, .. } => 2,
            Self { arrest: 1, .. } => 1,
            _ => 0,
        }
    }

    /// Whether no chase runs. With stars that are left the game then says that the police did not lose the player, for
    /// there is no chase to lose him in: that does not mean that they see him. `evasion`: the state of the chase, for a
    /// second opinion.
    pub fn over(&self, evasion: i64) -> bool {
        self.chase == 0 && (0..3).contains(&self.sighted) && evasion <= 0
    }

    /// As `Game::alert` has it.
    fn alert(&self, wanted: i64, evasion: i64) -> i64 {
        match self {
            // without stars it takes both: the chase stays for a while when only the heat is left
            Self { chase: 1, reported, .. } if wanted > 0 || *reported != 0 => 1 + self.level.clamp(1, 6),
            Self { sighted: 3.., .. } => 1,
            Self { chase: 0 | 1, .. } if wanted <= 0 || self.over(evasion) => 0,
            _ => -1,
        }
    }
}

/// What `Game` gets of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Law {
    pub heat: i64,
    pub known: i64,
    pub alert: i64,
}

impl Law {
    pub const UNKNOWN: Self = Self { heat: -1, known: -1, alert: -1 };

    /// What the police know shows as icons in the game, and full stars are those with an icon: grey while they look for
    /// the player, red in the heat afterwards. Each icon is a comparison with him as he is now, so the game is asked for
    /// it: what the records hold stays the same after he changed. The heat shows in its own area only.
    fn new((heat, held): (i64, i64), alert: i64, here: i64, answers: &Answers) -> Self {
        let heat = if here >= 0 && here & 8 == 0 { heat.min(0) } else { heat };
        Self { heat, known: if alert > 1 || heat > 0 { answers.known() } else if alert < 0 { -1 } else { held }, alert }
    }
}

/// Whether the police would know the player's face, clothes and vehicle now, as the game's own functions answer: what
/// the chase that runs knows, and then what the heat knows.
#[derive(Default)]
pub struct Answers {
    given: [Option<u32>; 6],
    /// Asked for a chase that runs, not for the heat after it.
    chase: bool,
}

impl Answers {
    /// Another chase, or the heat after it: what was said before counts no more.
    fn about(&mut self, chase: bool) {
        if self.chase != chase {
            *self = Self { chase, ..Self::default() };
        }
    }

    /// As `Game::known` counts.
    fn known(&self) -> i64 {
        let given = if self.chase { &self.given[..3] } else { &self.given[3..] };
        match given.iter().enumerate().filter(|(_, a)| **a == Some(3)).fold(0, |all, (i, _)| all | 1 << i) {
            0 if given.iter().any(|a| *a != Some(1)) => -1,
            known => known,
        }
    }

    /// For the log: a digit for each, 3 yes, 1 no, 0 not asked, 9 something else.
    pub fn digits(&self) -> i64 {
        self.given.iter().fold(0, |all, a| all * 10 + match a { Some(n @ (1 | 3)) => i64::from(*n), Some(_) => 9, None => 0 })
    }
}

pub struct Heat {
    game: Result<usize, &'static str>,
    /// How often it was asked, for what is not asked every time.
    turn: usize,
    /// Until when it is looked at closely: there were stars or heat a moment ago.
    close: Option<Instant>,
    last: Law,
    /// For the log: what the records hold, and the game's own marks.
    pub tier: i64,
    pub held: i64,
    pub crimes: Crimes,
    /// The number of the player's figure.
    figure: Option<u32>,
    pub answers: Answers,
    pub notes: Notes,
    /// Whether the code that writes the stars on the screen is as expected.
    screen: Option<usize>,
    /// What it says, how often in a row it was not clear since then, and whether it ever was.
    pub drawn: i64,
    unclear: u32,
    clear: bool,
    /// What it said when the police were asked last.
    asked: i64,
}

impl Heat {
    pub fn new() -> Self {
        let game = game();
        let same = |base: &usize| [COLOUR, COUNT, ACTIVE, PHASE].iter().all(|(at, code)| bytes::<32>(base + at).is_some_and(|b| b.starts_with(code)));
        Self { game, screen: game.ok().filter(same), notes: Notes::NONE, drawn: -1, unclear: 0, clear: false, asked: -1, turn: 0, close: None, last: Law::UNKNOWN, tier: -1, held: -1, crimes: Crimes::NONE, figure: None, answers: Answers::default() }
    }

    /// For the log.
    pub fn about(&self) -> &'static str {
        self.game.map_or_else(|why| why, |_| "read from the game")
    }

    /// The stars on the screen as the scripts tell them. Nothing is called, so it can be looked at all the time.
    pub fn watch(&mut self) {
        let Some(base) = self.screen else { return };
        let screen = address(base + SCREEN);
        let of = |at: usize| screen.and_then(|s| number(s + at)).map_or(-1, i64::from);
        (self.notes.colour, self.notes.count) = (of(0x312C), of(0x3128));
        self.notes.active = screen.and_then(|s| bytes::<1>(s + 0x3130)).map_or(-1, |b| i64::from(b[0]));
        self.notes.blink = screen.and_then(|s| bytes::<1>(s + 0x3132)).map_or(-1, |b| i64::from(b[0]));
        self.notes.phase = number(base + PHASE_AT).map_or(-1, |n| i64::from(n as i32));
        self.judge();
        // While they arrest him it is a matter of moments, and this only reads
        if self.crimes.hands() > 0 && let Some(now) = self.figure.and_then(|id| player(base, PARTS, id)) {
            self.crimes.player = now;
        }
    }

    /// The scripts write one value after the other: for a moment they need not go together.
    fn judge(&mut self) {
        let drawn = self.notes.screen(self.clear);
        self.clear |= drawn > 0;
        // The colour changes a moment before the phase: seen begins as hollow does
        let wait = match drawn {
            -1 => 6,
            6 if self.drawn != 6 => 4,
            _ => 0,
        };
        self.unclear = if wait > 0 { self.unclear + 1 } else { 0 };
        if self.unclear >= wait + u32::from(wait > 0) || wait == 0 {
            (self.drawn, self.unclear) = (drawn, 0);
        }
    }

    /// Whether other stars are drawn than when the police were asked last: then it is time to ask again.
    pub fn hurry(&self) -> bool {
        self.drawn != self.asked
    }

    /// The weapon and the other one of the two, one of them a time.
    fn look_around(&mut self, host: &Host, [a, b]: [u64; 2]) {
        if self.turn % 2 == 0 {
            let mut weapon = Box::new([0u32; 4]);
            let held = host.call(WEAPON.0, &[a, b, weapon.as_mut_ptr() as u64, 0, 0]).is_ok_and(|r| r[0] as u32 != 0);
            self.notes.weapon = if !held { -1 } else if i64::from(weapon[0]) == WEAPON.1 { 0 } else { i64::from(weapon[0]) };
        } else {
            let other = host.call(PARTNER[0], &[]).ok().filter(|r| r[0] as u32 != 0).and_then(|_| host.call(PARTNER[1], &[]).ok()).filter(|r| r[0] != 0);
            let at = |a: u64, b: u64| host.call(COORDS, &[a, b, 0]).ok();
            self.notes.partner = other.and_then(|o| Some([at(a, b)?, at(o[0], o[1])?])).map_or(-1, apart);
        }
    }

    /// `other`: the heat and the looks as ViceHook says them, for a game that is not read here. On the game's script
    /// thread only, with the player's figure as the game just gave it.
    pub fn read(&mut self, host: &Host, figure: Option<[u64; 2]>, (wanted, evasion): (i64, i64), other: impl FnOnce() -> (i64, i64)) -> Law {
        self.turn += 1;
        self.asked = self.drawn;
        if let (Some(_), Some(figure)) = (self.screen, figure) {
            self.look_around(host, figure);
        }
        if wanted > 0 || self.tier > 0 || self.drawn > 0 || self.last.alert > 0 {
            self.close = Some(Instant::now());
        }
        let close = self.close.is_some_and(|at| at.elapsed() < Duration::from_secs(6));
        if !close && self.turn % 3 != 1 {
            return self.last; // nothing is going on: a little less often is enough
        }
        let (raw, crimes, id) = match (self.game, figure) {
            (Ok(base), Some(figure)) => unsafe { Self::of(base, figure) }.map_or(((-1, -1), Crimes::NONE, None), |(raw, crimes, id)| (raw, crimes, Some(id))),
            _ => (other(), Crimes::NONE, None),
        };
        (self.tier, self.held, self.crimes, self.figure) = (raw.0, raw.1, crimes, id);
        let alert = drawn_alert(crimes.alert(wanted, evasion), self.drawn, crimes.level);
        if alert <= 1 && raw.0 <= 0 {
            self.answers = Answers::default();
        } else if let (Ok(_), Some([a, b])) = (self.game, figure) {
            self.answers.about(alert > 1);
            // The three that count at once, for a star must not begin as another. In a chase also one of the others a
            // time, only for the log: each call costs a part of the game's frame
            let (chase, one) = (alert > 1, 3 + self.turn % 3);
            for i in if chase { [Some(0), Some(1), Some(2), Some(one)] } else { [Some(3), Some(4), Some(5), None] }.into_iter().flatten() {
                let heat = u64::from(i > 2);
                self.answers.given[i] = host.call(RECOGNISED[i % 3], &[a, b, LAW, u64::from(chase), 0, heat, heat]).ok().map(|r| r[0] as u32);
            }
        }
        self.last = if self.game.is_ok() { Law::new(raw, alert, crimes.here, &self.answers) } else { Law { heat: raw.0, known: raw.1, alert: -1 } };
        self.last
    }

    unsafe fn of(base: usize, figure: [u64; 2]) -> Option<((i64, i64), Crimes, u32)> {
        let handle = Handle(figure);
        let object: unsafe extern "system" fn(*const Handle) -> usize = unsafe { std::mem::transmute(base + FIGURE.0) };
        let object = Some(unsafe { object(&handle) }).filter(|o| *o != 0)?;
        let id = number(object + 0x9C).filter(|id| id & 0x3E_0000 == 0x6_0000)?; // a figure's number
        let part = |at: usize| {
            let part: unsafe extern "system" fn(u32) -> usize = unsafe { std::mem::transmute(base + at) };
            Some(unsafe { part(id) }).filter(|p| *p != 0)
        };
        let mut crimes = part(CRIMES.0).map_or(Crimes::NONE, Crimes::of);
        crimes.player = player(base, PARTS, id).unwrap_or(-1);
        Some((part(COMPONENT.0).map_or((-1, -1), records), crimes, id))
    }
}

/// The alert, by the stars the game draws where they say more: grey and white ones are for a chase, and red ones for the
/// heat after it, also if the chase stays in the game's books for half a minute more. What the police know is another
/// question then.
fn drawn_alert(alert: i64, drawn: i64, level: i64) -> i64 {
    match (alert, drawn) {
        (..=0, 1 | 2 | 4 | 6) => 1 + level.clamp(1, 6),
        (2.., 3 | 5) => 0,
        _ => alert,
    }
}

/// The time of day, to find the place in a film.
pub fn clock() -> String {
    let mut now = [0u16; 8];
    unsafe { GetLocalTime(&mut now) };
    format!("{:02}:{:02}:{:02}.{}", now[4], now[5], now[6], now[7] / 100)
}

/// Beside this file, where the log goes.
pub fn log_path() -> std::path::PathBuf {
    win::this_file().with_file_name("StarStates.log")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of the game's maps with these entries, spread over two groups.
    fn map(targets: &[usize]) -> Vec<u8> {
        let mut groups = vec![0u8; 0x220];
        for g in 0..2 {
            groups[g * 0x110..g * 0x110 + 16].fill(0x80);
        }
        for (i, target) in targets.iter().enumerate() {
            let (g, place) = (i % 2, 3 + i);
            groups[g * 0x110 + place] = 0x11;
            let at = g * 0x110 + 0x10 + place * 16 + 8;
            groups[at..at + 8].copy_from_slice(&(*target as u64).to_le_bytes());
        }
        groups
    }
    fn head(count: u32, at: usize) -> Vec<u8> {
        [&count.to_le_bytes()[..], &[0; 4], &(at as u64).to_le_bytes()].concat()
    }
    fn record(tag: u32, tier: u32, looks: &[usize]) -> Vec<u8> {
        let mut r = vec![0u8; 0xD8];
        r[4] = 1;
        r[0xD0..0xD4].copy_from_slice(&tier.to_le_bytes());
        r[0xD4..0xD8].copy_from_slice(&tag.to_le_bytes());
        looks.iter().for_each(|at| r[*at] = 7);
        r
    }
    fn walk(all: &[Vec<u8>]) -> (i64, i64) {
        let array: Vec<u8> = all.iter().flat_map(|r| (r.as_ptr() as u64).to_le_bytes()).collect();
        let list = [&[0; 4][..], &(all.len() as u32).to_le_bytes(), &(array.as_ptr() as u64).to_le_bytes()].concat();
        let inner = map(&[list.as_ptr() as usize, 0x1234_5678_9000]); // and one that leads nowhere
        let inner_head = head(2, inner.as_ptr() as usize);
        let outer = map(&[inner_head.as_ptr() as usize, 8]);
        let component = [vec![0; 0x58], head(2, outer.as_ptr() as usize)].concat();
        records(component.as_ptr() as usize)
    }

    #[test]
    fn the_records_of_the_police_are_read() {
        assert_eq!(walk(&[]), (0, 0));
        assert_eq!(walk(&[record(LIVE, TIERS[2], &[0x14, 0x30])]), (3, 3));
        // the highest counts, an idle one does not, and what lies beside the looks is none
        assert_eq!(walk(&[record(LIVE, TIERS[0], &[0x74]), record(LIVE, TIERS[1], &[0x3C, 0x78]), record(0x471C_315C, TIERS[5], &[0x10])]), (2, 4));
        assert_eq!(walk(&[record(LIVE, 0, &[])]), (0, 0));
        // addresses that are none are no crash
        assert_eq!((records(0), records(0x10), records(0x7FFF_FFFF_0000)), ((0, 0), (0, 0), (0, 0)));
    }

    #[test]
    fn another_program_is_left_alone() {
        let mut heat = Heat::new();
        assert!(heat.game.is_err());
        let host = crate::read::tests::host();
        assert_eq!(heat.read(&host, Some([8, 1]), (1, 0), || (2, 1)), Law { heat: 2, known: 1, alert: -1 }); // what ViceHook says goes on
        assert_eq!(heat.answers.digits(), 0); // and nothing is asked
    }

    #[test]
    fn the_game_s_own_marks_are_read() {
        let mut state = vec![0u8; 0xCD00];
        for at in CHASES.into_iter().chain([REPORTED]) {
            state[at..at + 4].copy_from_slice(&[0xFF, 0xFF, 1, 0]);
        }
        let of = |state: &[u8]| Crimes::of(state.as_ptr() as usize);
        assert_eq!(of(&state), Crimes { chase: 0, reported: 0, sighted: 0, here: 0, level: 0, arrest: 0, player: -1 });
        assert!(of(&state).alert(0, -1) == 0 && of(&state).over(-1) && !Crimes::NONE.over(-1));
        // stars that are left are over, unless the state of a chase says otherwise
        assert_eq!((of(&state).alert(1, 0), of(&state).alert(1, 1), Crimes::NONE.alert(1, 0)), (0, -1, -1));
        state[SIGHTED] = 3;
        assert_eq!((of(&state).alert(0, -1), of(&state).over(-1)), (1, false));
        state[SIGHTED] = 0;
        state[CHASES[2] + 2] = 0; // some chase, in any of the places
        assert!(!of(&state).over(0));
        assert_eq!((of(&state).alert(0, -1), of(&state).alert(1, 3)), (0, 2));
        state[REPORTED + 2] = 0;
        state[HERE] = 0x0C;
        assert_eq!((of(&state).alert(0, -1), of(&state).here), (2, 12));
        state[LEVEL] = 2; // as many as there are, also as long as the game's own question says none
        assert_eq!(of(&state).alert(0, -1), 3);
        assert_eq!(Crimes::of(0x10), Crimes::NONE);
    }

    #[test]
    fn what_is_noted_for_the_film() {
        let at = |x: f32, y: f32, z: f32| [u64::from(x.to_bits()) | u64::from(y.to_bits()) << 32, u64::from(z.to_bits()), 0, 0];
        assert_eq!([at(0.0, 0.0, 0.0), at(2.0, 1.0, 0.0), at(0.0, -30.0, 0.0), at(300.0, 400.0, 0.0), at(0.0, 0.0, 5.5)].map(|b| apart([at(0.0, 0.0, 0.0), b])), [0, 0, 30, 300, 5]);
        assert_eq!([0xD411_401B, 0x9872_324C, 0, -1, 0x12].map(|colour| Notes { colour, ..Notes::NONE }.colour()), ["gray", "red", "none", "-1", "0x12"]);
        let time = clock();
        assert!(time.len() == 10 && time.as_bytes()[2] == b':' && time.as_bytes()[8] == b'.', "{time}");
        let mut heat = Heat::new();
        heat.watch();
        assert_eq!(heat.notes, Notes::NONE); // another program
    }

    #[test]
    fn what_the_game_draws_counts_only_if_it_goes_together() {
        let notes = |colour, active, phase| Notes { colour, active, phase, ..Notes::NONE };
        let (gray, white, red) = (0xD411_401B, 0x875A_01C9, 0x9872_324C);
        let is = |n: Notes| n.screen(true);
        assert_eq!([is(notes(gray, 1, 1)), is(notes(white, 1, 2)), is(notes(gray, 1, 4)), is(notes(red, 1, 6)), is(notes(red, 0, 0)), is(notes(white, 1, 6)), is(notes(red, 0, 6)), is(notes(gray, 1, 3)), is(notes(gray, 1, 5)), is(notes(white, 1, 3)), is(notes(white, 1, 4)), is(notes(white, 1, 1))], [1, 2, 4, 3, 0, 5, 0, 1, 4, 6, 6, 6]);
        assert_eq!([is(notes(gray, 0, 1)), is(notes(red, 1, 2)), is(notes(white, 1, 0)), is(notes(0, 1, 2)), is(notes(5, 1, 2)), is(Notes::NONE)], [-1; 6]);
        assert_eq!(notes(0, 0, 0).screen(false), -1); // never seen to work
        // a moment in between is no change, longer is
        let mut heat = Heat::new();
        let mut tell = |n: Notes, times: usize| {
            heat.notes = n;
            (0..times).for_each(|_| heat.judge());
            heat.drawn
        };
        assert_eq!([tell(notes(0, 0, 0), 9), tell(notes(gray, 1, 1), 1), tell(notes(white, 1, 0), 6), tell(notes(white, 1, 2), 1), tell(notes(gray, 1, 6), 7), tell(notes(red, 1, 6), 1), tell(notes(red, 0, 0), 1)], [-1, 1, 1, 2, -1, 3, 0]);
        assert!(heat.hurry());
    }

    #[test]
    fn full_stars_are_those_with_an_icon() {
        let asked = |chase, digits: &str| {
            let mut answers = Answers { chase, ..Answers::default() };
            digits.bytes().enumerate().for_each(|(i, d)| answers.given[i] = (d != b'0').then(|| u32::from(d - b'0')));
            answers
        };
        let law = |chase: bool, here: i64, digits: &str| Law::new((3, 3), if chase { 2 } else { 0 }, here, &asked(chase, digits));
        // a chase goes by what it knows itself, whatever the records hold; unknown is not nothing
        assert_eq!(["331000", "131111", "113111", "111333", "101333", "000000"].map(|d| law(true, 12, d).known), [3, 2, 4, 0, -1, -1]);
        // the heat goes by its own
        assert_eq!(["000131", "331111", "000113", "000101"].map(|d| law(false, 12, d).known), [2, 0, 4, -1]);
        // and shows in its area only, or where that is not known
        assert_eq!([12, 8, 4, 0, -1].map(|here| law(false, here, "000331").heat), [3, 3, 0, 0, 3]);
        let mut answers = asked(true, "331111");
        answers.about(true);
        assert_eq!(answers.digits(), 331_111);
        answers.about(false);
        assert_eq!(answers.digits(), 0);
    }

    /// The chase of 2026-12-27, 20:51 to 21:00: colour, how many, shown, phase, and what the keys have to be.
    #[test]
    fn a_chase_as_the_game_drew_it() {
        let (gray, white, red) = (0xD411_401B, 0x875A_01C9, 0x9872_324C);
        let mut heat = Heat::new();
        for (colour, count, active, phase, right) in [
            (0, 0, 0, 0, -1), (white, 1, 1, 2, 2), (gray, 1, 1, 2, 1), (gray, 1, 1, 3, 1), (white, 1, 1, 2, 2), (white, 2, 1, 2, 2), (gray, 2, 1, 3, 1), (gray, 2, 1, 4, 4), (gray, 2, 1, 5, 4),
            (red, 0, 0, 6, 0), (red, 2, 0, 6, 0), (red, 2, 1, 6, 3), (white, 2, 1, 6, 5), (red, 2, 1, 6, 3), (white, 2, 1, 2, 2), (white, 0, 0, 0, 0), (red, 2, 1, 6, 3), (red, 0, 0, 0, 0), (0, 0, 0, 0, 0), (gray, 2, 1, 1, 1), (gray, 2, 1, 4, 4),
        ] {
            heat.notes = Notes { colour, count, active, phase, ..Notes::NONE };
            heat.judge();
            assert_eq!(heat.drawn, right, "{:?}", heat.notes);
        }
    }

    #[test]
    fn an_arrest_is_read_where_the_game_keeps_it() {
        let mut state = vec![0u8; ARREST + 8];
        for (byte, right) in [(0, 0), (2, 1), (0xFD, 0), (0xFF, 1)] {
            state[ARREST] = byte;
            assert_eq!(Crimes::of(state.as_ptr() as usize).hands(), right);
        }
        assert_eq!([(1, 0), (1, 2), (0, 2), (0, 1), (-1, -1)].map(|(arrest, player)| Crimes { arrest, player, ..Crimes::NONE }.hands()), [1, 2, 2, 0, 0]);
        // the figure's number leads to a part, that to the player
        let mut image = vec![0u8; PLAYER.0 + 72];
        let base = image.as_ptr() as usize;
        let put = |to: &mut [u8], at: usize, n: usize| to[at..at + 8].copy_from_slice(&n.to_le_bytes());
        let (mut table, mut parts, mut all, mut him) = (vec![0u8; 0x400], vec![0u8; 0x340], vec![0u8; 0x1100 * 3], vec![0u8; 0xC0]);
        him[0xB8] = 2;
        table[(5 * 0x40 + 0x33) * 2] = 2; // the figure 5 has the part 2
        table[(6 * 0x40 + 0x33) * 2..][..2].fill(0xFF); // and 6 none
        put(&mut all, 0x1100 * 2 + 0x1080, him.as_ptr() as usize);
        put(&mut parts, 0x330, all.as_ptr() as usize);
        put(&mut parts, 0x338, 0x1100);
        image[0x100] = 0x40;
        put(&mut image, 0x110, table.as_ptr() as usize);
        put(&mut image, 0x120, parts.as_ptr() as usize);
        let at = [0x100, 0x110, 0x120];
        assert_eq!(player(base, at, 0x6_0005), None); // the code is another
        image[PLAYER.0..].copy_from_slice(PLAYER.1);
        assert_eq!([player(base, at, 0x6_0005), player(base, at, 0x6_0006), player(base, at, 0x6_0007)], [Some(2), None, None]);
    }

    /// The end of the chase of 22:38: the stars were red, the chase still in the books, and they knew his clothes in the
    /// heat but not in the chase. The keys breathed for 25 seconds.
    #[test]
    fn red_stars_go_by_what_the_heat_knows() {
        let given = [1, 1, 1, 1, 3, 1].map(Some);
        let crimes = Crimes { chase: 1, reported: 0, sighted: 0, here: 12, level: 0, arrest: 0, player: 0 };
        let known = |drawn: i64| {
            let alert = drawn_alert(crimes.alert(1, 3), drawn, crimes.level);
            Law::new((1, 3), alert, crimes.here, &Answers { given, chase: alert > 1 })
        };
        assert_eq!(known(3), Law { heat: 1, known: 2, alert: 0 });
        assert_eq!(known(5).known, 2);
        assert_eq!(known(4).known, 0); // the chase
        assert_eq!([drawn_alert(1, 3, 0), drawn_alert(0, 3, 0), drawn_alert(-1, 3, 0), drawn_alert(0, 1, 2), drawn_alert(3, 1, 2)], [1, 0, -1, 3, 3]);
    }

    #[test]
    fn grey_flashes_when_the_game_says_so() {
        let grey = |phase, blink| Notes { colour: 0xD411_401B, active: 1, phase, blink, ..Notes::NONE }.screen(true);
        assert_eq!([1, 2, 3, 4, 5].map(|phase| grey(phase, 0)), [1; 5]);
        assert_eq!([1, 2, 3, 4, 5].map(|phase| grey(phase, 1)), [4; 5]);
        assert_eq!([1, 2, 3, 4, 5].map(|phase| grey(phase, -1)), [1, 1, 1, 4, 4]); // not known
    }

    /// The search of 21:51: grey until they knew nothing of him, then white without being seen, which was hollow and
    /// still on the screen.
    #[test]
    fn white_out_of_sight_is_hollow() {
        let (gray, white) = (0xD411_401B, 0x875A_01C9);
        let mut heat = Heat::new();
        let mut after = |colour, phase, times: usize| {
            heat.notes = Notes { colour, count: 0, active: 1, phase, ..Notes::NONE };
            (0..times).for_each(|_| heat.judge());
            heat.drawn
        };
        assert_eq!([after(gray, 1, 9), after(gray, 4, 9), after(white, 4, 3), after(white, 4, 2), after(white, 3, 9)], [1, 4, 4, 6, 6]);
        // seen again: the colour comes first
        assert_eq!([after(gray, 3, 9), after(white, 3, 3), after(white, 2, 1), after(gray, 2, 1), after(gray, 3, 1)], [1, 1, 2, 1, 1]);
        // from hollow to seen, at once
        assert_eq!([after(white, 3, 9), after(white, 2, 1)], [6, 2]);
    }

    /// The evening of 2027-01-01: a white star flashed for a while, and no chase came of it until the last time.
    #[test]
    fn a_star_flashes_before_there_is_a_chase() {
        let white = 0x875A_01C9;
        let mut heat = Heat::new();
        let mut after = |count, active, phase, blink| {
            heat.notes = Notes { colour: white, count, active, phase, blink, ..Notes::NONE };
            heat.judge();
            heat.drawn
        };
        assert_eq!([after(0, 1, 0, 1), after(0, 0, 0, 1), after(0, 1, 0, 1), after(1, 1, 2, 0), after(2, 1, 2, 0)], [7, 0, 7, 2, 2]);
        // without the word that it flashes nothing is made of it
        assert_eq!(Notes { colour: white, count: 0, active: 1, phase: 0, blink: 0, ..Notes::NONE }.screen(true), -1);
        // and it is no chase
        assert_eq!(drawn_alert(0, 7, 0), 0);
    }

    /// What the user's own logs said on 2026-12-27, four searches: stars, unseen, evasion, heat, held, chase, reported,
    /// here, asked. The right one is what the stars have to show; those marked were seen on the screen.
    #[test]
    fn the_searches_of_the_logs_show_as_the_game_does() {
        use vice_lights_core::{effects::{Led, Leds}, game::Game, settings::Settings, show::Show};
        let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
        let (mut show, fx) = (Show::default(), Settings::default());
        let (mut t, mut now) = (0.0, vec![]);
        for ([wanted, info, evasion, heat, held, chase, reported, here], asked, right) in [
            ([0, -1, -1, 0, 0, 0, 1, 0], "", "none"),
            ([0, -1, -1, 0, 0, 1, 1, 0], "331111", "grey"),
            ([1, 1, 0, 0, 0, 1, 1, 0], "331111", "grey"),
            ([1, 1, 3, 0, 0, 1, 1, 0], "131111", "grey"), // seen, with the icon of the clothes
            ([1, 0, 0, 0, 0, 0, 0, 0], "", "none"),       // seen
            ([1, 0, 0, 0, 0, 0, 1, 0], "", "none"),
            ([0, -1, -1, 0, 0, 1, 1, 0], "111111", "hollow"), // told by the user
            ([0, -1, -1, 0, 0, 0, 0, 0], "", "none"),
            ([0, -1, -1, 0, 0, 0, 0, 1], "", "none"),
            // the search with heat, of a time when it was not asked for yet
            ([0, -1, -1, 1, 3, 1, 1, 12], "331111", "grey"),
            ([1, 1, 3, 1, 3, 1, 1, 12], "331111", "grey"),
            ([0, -1, -1, 1, 3, 1, 0, 12], "000331", "red"),
            ([0, -1, -1, 1, 3, 0, 0, 12], "000111", "red breath"),
            ([0, -1, -1, 1, 3, 0, 0, 4], "000331", "none"), // he left the area
            ([0, -1, -1, 0, 0, 0, 0, 8], "", "none"),
            // and a chase as it should be
            ([2, 0, 1, 0, 0, 1, 0, 0], "333111", "white"),
            ([2, 1, 3, 0, 0, 1, 0, 0], "333111", "flash"),
            ([2, 1, 4, 0, 0, 1, 0, 0], "111111", "flash"),
            ([1, 0, 0, 2, 7, 0, 0, 12], "000333", "red"),
        ] {
            let crimes = Crimes { chase, reported, sighted: 0, here, level: wanted, arrest: 0, player: 0 };
            let alert = crimes.alert(wanted, evasion);
            let mut answers = Answers { chase: alert > 1, ..Answers::default() };
            asked.bytes().enumerate().for_each(|(i, d)| answers.given[i] = Some(u32::from(d - b'0')));
            let law = Law::new((heat, held), alert, here, &answers);
            let info = if info == 0 && crimes.over(evasion) { 1 } else { info };
            let game = Game { wanted, info, heat: law.heat, known: law.known, alert: law.alert, ..Game::NOON };
            let mut keys = vec![];
            for _ in 0..60 {
                t += 0.05;
                keys.push(show.frame(t, Some(&game), &fx, &leds, None, None).colors[0]);
            }
            let none = show.frame(t, Some(&game), &fx, &leds, None, None).colors[1] != [0, 0, 0, 255] && wanted < 2 && law.heat < 2;
            let keys = &keys[10..];
            let all = |test: fn(&[u8; 4]) -> bool| keys.iter().all(test);
            now.push((match () {
                () if none => "none",
                () if all(|c| c[0] == c[2] && c[0] <= 44) && keys[0] != keys[9] => "hollow",
                () if all(|c| *c == [255, 0, 0, 255]) => "red",
                () if all(|c| *c == [255; 4]) => "white",
                () if all(|c| *c == [90, 90, 90, 255]) => "grey",
                () if all(|c| c[1] == 0 && c[2] == 0 && (12..=90).contains(&c[0])) => "red breath",
                () if all(|c| *c == [90, 90, 90, 255] || *c == [6, 6, 6, 255]) => "flash",
                () => "other",
            }, right));
        }
        assert!(now.iter().all(|(is, right)| is == right), "{now:?}");
    }
}
