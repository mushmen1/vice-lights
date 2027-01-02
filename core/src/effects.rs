//! A colour for each light of the PC, a look for each place in the room.
use std::collections::HashMap;
use std::f64::consts::PI;

use crate::game::{Game, JASON, LUCIA};
use crate::paint::{self, Paint, Shade};
use crate::settings::{Places, Settings};
use crate::signature::{EFFECTS, Hall, Lamps};
use crate::sound::{BANDS, Levels};
use crate::scene::{Scene, Stage};
use crate::station::{self, Beat};

/// Frames per second the lights are meant to run at.
pub const FPS: u32 = 20;
/// Losing this much health in one sample counts as a hit.
const HIT_FRACTION: f64 = 0.03;
/// Red/blue cycles per second on the PC at 6 stars; never 3 or more (seizure risk).
/// How long the wallet must have been the player's before more in it is a gain.
const COUNTED_AFTER: f64 = 4.0;

/// How long the arrest shows at most, and how long it stays blue after it.
const ARREST_MAX: f64 = 60.0;
const BUSTED_MAX: f64 = 20.0;
/// The fast red and blue plays for so long at least: the game often says that they arrest him only once they have him.
const ARREST_MIN: f64 = 2.0;
pub const POLICE_MAX_HZ: f64 = 2.0;

pub type Rgb = [u8; 3];
pub type Rgba = [u8; 4];
/// A picture of the screen, coarse: rows from top to bottom.
pub type Grid = Vec<Vec<Rgb>>;

pub(crate) const BLACK: Rgb = [0, 0, 0];
pub(crate) const RED: Rgb = [255, 0, 0];
pub(crate) const BLUE: Rgb = [0, 0, 255];
pub(crate) const GOLD: Rgb = [255, 170, 20];
pub(crate) const GREEN: Rgb = [0, 255, 60];
pub(crate) const AMBER: Rgb = [255, 110, 0];
/// The two characters' colours, and what anybody else gets.
const TEAL: Rgb = [0, 205, 215];
const PINK: Rgb = [255, 30, 130];
/// The least time between two flashes of different kinds, a hit, a shot or an explosion: never 3 or more in a
/// second (seizure risk).
const FLASH_GAP: f64 = 0.4;
/// So long after a shot police lights and heartbeat rest: the shots cover everything, and the two never flash
/// at the same time.
const SHOOTING: f64 = 0.5;
/// Faster fire than one shot in this time is one steady light instead of flashes.
const RAPID_FIRE: f64 = 0.4;
const STEADY: f64 = 0.6;
const MUZZLE: Rgb = [255, 225, 170];
/// How long the new character's colour shows, and the longest a change is shown on its way.
const ARRIVE_SECONDS: f64 = 2.5;
const SWITCH_SECONDS: f64 = 20.0;
/// Transparent: the device's own lighting shows through.
pub const CLEAR: Rgba = [0; 4];
/// Off the ground for this long is a jump and no bump, and it shows this long at most: a helicopter stays up.
const JUMP_AFTER: f64 = 0.7;
const JUMP_SECONDS: f64 = 5.0;
/// Metres above the ground from which a vehicle flies.
const HIGH: i64 = 50;
/// Percent of the engine below which it shows.
const WORN: i64 = 40;

/// Where a light sits on its device: x from 0 (left) to 1 (right), y from 0 (top) to 1 (bottom).
#[derive(Clone, Copy, Debug)]
pub struct Led {
    pub x: f64,
    pub y: f64,
    pub device: usize,
}

/// How the lights of a device lie, whoever makes it: iCUE says where each really is, OpenRGB and Chroma lay them in rows.
pub(crate) struct Body {
    pub lights: usize,
    /// In how many places from left to right.
    pub columns: usize,
    pub top: f64,
    pub bottom: f64,
}

impl Body {
    /// All at one height: strips.
    pub fn flat(&self) -> bool {
        self.bottom - self.top < 0.01
    }
}

/// The lights of the PC. A new set needs a new `Leds`.
#[derive(Default)]
pub struct Leds {
    all: Vec<Led>,
    /// By device: whether its lights lie in rows above each other, like a keyboard. Those can show a picture.
    tall: Vec<bool>,
    /// By light: how many its strip has, or its device where that is no strip, and where along it this one is, 0 to 1.
    run: Vec<(usize, f64)>,
    bodies: Vec<Body>,
    /// The devices that are a mouse.
    mice: Vec<usize>,
    /// The devices that are a keyboard.
    keyboards: Vec<usize>,
    /// The lights of the keys F1 to F6, where they are known.
    stars: Vec<usize>,
    /// The same for F7 to F12.
    songs: Vec<usize>,
}

impl Leds {
    pub fn new(all: Vec<Led>) -> Self {
        let mut rows: HashMap<usize, Vec<String>> = HashMap::new();
        for led in &all {
            let (y, seen) = (format!("{:.1}", led.y), rows.entry(led.device).or_default());
            if !seen.contains(&y) {
                seen.push(y);
            }
        }
        let count = rows.keys().max().map_or(0, |d| d + 1);
        let mut bodies = vec![];
        for device in 0..count {
            let own = || all.iter().filter(move |l| l.device == device);
            let (top, bottom) = own().fold((f64::MAX, f64::MIN), |(a, b), l| (a.min(l.y), b.max(l.y)));
            let columns = own().map(|l| (l.x * 10.0).round() as i64).collect::<std::collections::BTreeSet<_>>().len();
            bodies.push(Body { lights: own().count(), columns, top, bottom });
        }
        // a strip ends where the next light lies no further on; lights that lie all over the place are one
        let mut run = Vec::with_capacity(all.len());
        for strip in all.chunk_by(|a, b| a.device == b.device && (b.x > a.x || !bodies[a.device].flat())) {
            let body = &bodies[strip[0].device];
            // along it, or from top to bottom where they stand one above the other
            let mut at: Vec<f64> = strip.iter().map(|l| if !body.flat() && body.columns <= 2 { l.y } else { l.x }).collect();
            // few lights often lie in heaps, with none in the middle: there it is their order that counts
            if (3..12).contains(&strip.len()) {
                let mut order: Vec<usize> = (0..strip.len()).collect();
                order.sort_by(|&a, &b| at[a].total_cmp(&at[b]));
                order.iter().enumerate().for_each(|(nth, &light)| at[light] = nth as f64 / (strip.len() - 1) as f64);
            }
            run.extend(at.into_iter().map(|at| (strip.len(), at)));
        }
        Self { run, bodies, all, tall: (0..count).map(|d| rows.get(&d).is_some_and(|r| r.len() >= 4)).collect(), mice: vec![], keyboards: vec![], stars: vec![], songs: vec![] }
    }

    pub fn with_mice(mut self, mice: Vec<usize>) -> Self {
        self.mice = mice;
        self
    }

    pub fn with_keyboards(mut self, keyboards: Vec<usize>) -> Self {
        self.keyboards = keyboards;
        self
    }

    pub fn with_star_keys(mut self, stars: Vec<usize>) -> Self {
        self.stars = stars;
        self
    }

    pub fn with_song_keys(mut self, songs: Vec<usize>) -> Self {
        self.songs = songs;
        self
    }

    /// Which of the keys F7 to F12 this light is, 0 to 5.
    fn song_key(&self, led: &Led) -> Option<usize> {
        self.songs.iter().position(|i| self.all.get(*i).is_some_and(|l| std::ptr::eq(l, led))).map(|i| i % 6)
    }

    pub fn star_keys(&self) -> &[usize] {
        &self.stars
    }

    pub(crate) fn runs(&self) -> &[(usize, f64)] {
        &self.run
    }

    pub(crate) fn body(&self, device: usize) -> &Body {
        &self.bodies[device]
    }

    pub fn mice(&self) -> &[usize] {
        &self.mice
    }

    pub fn keyboards(&self) -> &[usize] {
        &self.keyboards
    }

    /// Takes the colours of these devices from `from`.
    pub(crate) fn lay(&self, devices: &[usize], colors: &mut [Rgba], from: &[Rgba]) {
        for ((led, color), new) in self.all.iter().zip(colors).zip(from) {
            if devices.contains(&led.device) {
                *color = *new;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The test pattern on the lights of one device, by the number `Led` has for it. All others are dark, and
    /// without a device every light is.
    pub fn check(&self, device: Option<usize>, t: f64) -> Vec<Rgba> {
        let mut colors = self.color(|led, _| if Some(led.device) == device { paint::check(led, t) } else { solid(BLACK) });
        paint::for_leds(&mut colors);
        colors
    }

    /// The average colour of the left and the right half, for a picture of what the PC's lights do. None where
    /// they keep their own.
    pub fn halves(&self, colors: &[Rgba]) -> [Option<Rgb>; 2] {
        [false, true].map(|right| {
            let part: Vec<&Rgba> = self.all.iter().zip(colors).filter(|(l, c)| (l.x >= 0.5) == right && c[3] > 0).map(|(_, c)| c).collect();
            let sum = |i: usize| part.iter().map(|c| f64::from(c[i]) * f64::from(c[3]) / 255.0).sum::<f64>();
            (!part.is_empty()).then(|| std::array::from_fn(|i| whole(sum(i) / part.len() as f64)))
        })
    }

    pub(crate) fn color(&self, mut f: impl FnMut(&Led, bool) -> Rgba) -> Vec<Rgba> {
        self.all.iter().map(|led| f(led, self.tall[led.device])).collect()
    }
}

/// Darker, by percent.
pub fn dim(colors: &mut [Rgba], percent: f64) {
    if percent < 100.0 {
        colors.iter_mut().for_each(|c| *c = see_through(mix(BLACK, [c[0], c[1], c[2]], percent / 100.0), c[3]));
    }
}

/// What a room light should show. `fire`: a lamp that has a fire effect of its own plays that.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub color: Rgb,
    /// 0 to 255
    pub level: f64,
    /// How long the change takes.
    pub seconds: f64,
    pub fire: bool,
    /// Over in a moment: it must be sent, and at once, however busy the bridge is.
    pub flash: bool,
    /// Several lamps at one place have a colour each: the next of these, from this one on. `color` is the first lamp's.
    pub shades: Option<(&'static [Rgb], f64)>,
    /// Several lamps at one place have a colour and a level each: these, over and over. `color` and `level` are the first lamp's.
    pub lamps: Option<[(Rgb, f64); LAMPS]>,
}

/// So many lamps at one place differ: they show two or three things in turn.
pub const LAMPS: usize = 6;

impl Look {
    /// Darker, by percent.
    fn dim(&mut self, percent: f64) {
        self.level *= percent / 100.0;
        self.lamps.iter_mut().flatten().for_each(|lamp| lamp.1 *= percent / 100.0);
    }

    /// What the lamp of this number at its place shows, from 0.
    pub fn lamp(&self, n: usize) -> Self {
        if let Some(lamps) = self.lamps {
            let (color, level) = lamps[n % LAMPS];
            return Self { color, level, ..*self };
        }
        Self { color: self.shades.map_or(self.color, |(colors, from)| station::between(colors, from + n as f64)), ..*self }
    }
}

fn look(color: Rgb, level: f64, seconds: f64) -> Option<Look> {
    Some(Look { color, level, seconds, fire: false, flash: false, shades: None, lamps: None })
}

fn flash(color: Rgb) -> Option<Look> {
    Some(Look { color, level: 255.0, seconds: 0.0, fire: false, flash: true, shades: None, lamps: None })
}

/// A look for each place in the room. A place without one is not ours right now and gets its own light back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Looks {
    /// The ceiling.
    pub sky: Option<Look>,
    pub left: Option<Look>,
    pub right: Option<Look>,
    pub floor: Option<Look>,
}

impl Looks {
    fn all(l: Option<Look>) -> Self {
        Self { sky: l, left: l, right: l, floor: l }
    }

    /// Off, wherever something showed.
    pub(crate) fn black(mut self) -> Self {
        self.each().into_iter().flatten().for_each(|look| *look = Look { color: BLACK, level: 0.0, seconds: 0.3, fire: false, flash: false, shades: None, lamps: None });
        self
    }

    fn each(&mut self) -> [&mut Option<Look>; 4] {
        [&mut self.sky, &mut self.left, &mut self.right, &mut self.floor]
    }

    fn dim(mut self, percent: f64) -> Self {
        self.each().into_iter().flatten().for_each(|look| look.dim(percent));
        self
    }

    /// Lays `top` over this at some places. Where `top` has nothing to say, this stays.
    fn lay(&mut self, top: &Looks, at: Places) {
        let places = [(Places::SKY, &mut self.sky, top.sky), (Places::LAMPS, &mut self.left, top.left), (Places::LAMPS, &mut self.right, top.right), (Places::FLOOR, &mut self.floor, top.floor)];
        for (place, own, new) in places {
            if at.has(place) && new.is_some() {
                *own = new;
            }
        }
    }

    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Something of the game's world that shows right now.
struct Layer {
    at: Places,
    /// Where it plays unless the user chose otherwise: with plain colours the PC shows it at these places.
    home: Places,
    looks: Looks,
    paint: Paint,
}

pub(crate) fn whole(v: f64) -> u8 {
    v.round_ties_even() as u8 // `as` keeps it within 0 to 255
}

pub fn mix(a: Rgb, b: Rgb, k: f64) -> Rgb {
    std::array::from_fn(|i| whole(f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * k))
}

pub(crate) fn solid([r, g, b]: Rgb) -> Rgba {
    [r, g, b, 255]
}

fn see_through([r, g, b]: Rgb, a: u8) -> Rgba {
    [r, g, b, a]
}

/// A colour of the rainbow at full strength, 0 to 1 and round again.
pub fn hue(h: f64) -> Rgb {
    let h = h.rem_euclid(1.0) * 6.0;
    let f = h - h.trunc();
    let (down, up) = (1.0 - f, 1.0 - (1.0 - f));
    let c = match h as u32 % 6 {
        0 => [1.0, up, 0.0],
        1 => [down, 1.0, 0.0],
        2 => [0.0, 1.0, up],
        3 => [0.0, down, 1.0],
        4 => [up, 0.0, 1.0],
        _ => [1.0, 0.0, down],
    };
    c.map(|v: f64| whole(255.0 * v))
}

pub(crate) fn wave(turns: f64) -> f64 {
    0.5 + 0.5 * turns.sin()
}

/// Hour, colour and brightness of the sky; the hours between are blended.
const DAY: [(f64, Rgb, f64); 11] = [
    (0.0, [10, 20, 110], 45.0), (5.0, [40, 30, 140], 55.0), (6.5, [255, 110, 60], 130.0), (8.0, [255, 200, 150], 190.0),
    (12.0, [200, 225, 255], 235.0), (17.0, [255, 205, 140], 205.0), (19.0, [255, 85, 40], 180.0), (20.0, [255, 25, 130], 150.0),
    (21.0, [120, 20, 210], 100.0), (22.5, [20, 20, 130], 55.0), (24.0, [10, 20, 110], 45.0),
];

pub fn sky(hour: f64) -> (Rgb, f64) {
    for w in DAY.windows(2) {
        let ((h0, c0, b0), (h1, c1, b1)) = (w[0], w[1]);
        if (h0..=h1).contains(&hour) {
            let k = (hour - h0) / (h1 - h0);
            return (mix(c0, c1, k), (b0 + (b1 - b0) * k).round_ties_even());
        }
    }
    (DAY[0].1, DAY[0].2)
}

/// What happens to the player, the same for the PC and the room: police, health, hits, escapes, death.
#[derive(Clone)]
pub struct Alerts {
    prev: Game,
    peak: i64,
    hit_at: f64,
    escaped_at: f64,
    /// The stars of a chase that runs, and since when none does although there still are some.
    chased: i64,
    over_from: Option<f64>,
    dead_at: f64,
    cash_at: f64,
    money: Option<i64>,
    phase: f64,
    last_t: Option<f64>,
    dead: bool,
    /// Since when they are arresting him, and since when they have him, which may be a moment ahead: see `ARREST_MIN`.
    /// Neither: they are not after his hands.
    cuffed_at: Option<f64>,
    busted_at: Option<f64>,
    /// This chase ended with him caught: that is no escape.
    caught: bool,
    /// Since when he is free again.
    freed_at: Option<f64>,
    /// How much of it is left, 1 to 0.
    busted: f64,
    low: bool,
    stars: i64,
    hit: bool,
    /// The same for the room: lamps need longer to show it.
    hit_room: bool,
    escaped: bool,
    got_cash: bool,
    /// When anything flashed last.
    flashed: f64,
    shot_at: f64,
    /// The last shot, whether it flashed or not.
    fired_at: f64,
    /// Rapid fire.
    firing: bool,
    shot: bool,
    /// How much the muzzle's light covers on the PC and how bright it is, both 0 to 1.
    muzzle: (f64, f64),
    /// The last shot was a moment ago.
    shooting: bool,
    shot_room: bool,
    blast_at: f64,
    blast: bool,
    who: i64,
    changed_at: f64,
    /// Until then the wallet may show more without a gain: it is somebody else's, or was not there yet.
    counted_from: f64,
    /// Since when the change is under way.
    switch_from: Option<f64>,
    switching: bool,
    arrived: bool,
    /// Since when the vehicle is off the ground.
    air_from: Option<f64>,
    /// For how long it has been a big jump.
    jump: Option<f64>,
}

impl Default for Alerts {
    fn default() -> Self {
        let never = f64::NEG_INFINITY;
        Self {
            prev: Game::NONE, peak: 0, hit_at: never, escaped_at: never, chased: 0, over_from: None, dead_at: never, cash_at: never, money: None,
            phase: 0.0, last_t: None, dead: false, cuffed_at: None, busted_at: None, caught: false, freed_at: None, busted: 0.0, low: false, stars: 0, hit: false, hit_room: false, escaped: false, got_cash: false,
            flashed: never, shot_at: never, fired_at: never, firing: false, shot: false, muzzle: (0.0, 0.0), shooting: false, shot_room: false, blast_at: never, blast: false, who: -1, changed_at: never, counted_from: never, switch_from: None, switching: false, arrived: false, air_from: None, jump: None,
        }
    }
}

impl Alerts {
    /// 0 to 1, None if health is unknown.
    fn health(&mut self, g: &Game) -> Option<f64> {
        if g.health < 0 {
            return None;
        }
        self.peak = self.peak.max(g.health);
        let full = if g.max_health > 0 { g.max_health } else { self.peak };
        (full > 0).then(|| (g.health as f64 / full as f64).clamp(0.0, 1.0))
    }

    /// Red and blue as long as they are arresting him. The rest begins once they have him, and plays to its end also if the
    /// game says so only for a moment. Then it stays blue until he is free, but not for ever. Who gets away from them has
    /// the chase back at once.
    fn arrest(&mut self, g: &Game, before: i64, t: f64) {
        let chase = matches!(g.screen, 1 | 2 | 4 | 6) || g.screen < 0 && g.wanted > 0 && g.alert != 0;
        // Let go without a chase and without a word that they have him: they do
        let quiet = g.arrest == 0 && before == 1 && !chase && self.busted_at.is_none() && self.cuffed_at.is_some_and(|at| (1.0..ARREST_MAX).contains(&(t - at)));
        if (g.arrest == 2 && before != 2 || quiet) && self.busted_at.is_none_or(|at| t - at > BUSTED_MAX) {
            let from = self.cuffed_at.filter(|_| self.busted_at.is_none()).unwrap_or(t);
            (self.cuffed_at, self.busted_at) = (Some(from), Some(t.max(from + ARREST_MIN)));
            (self.freed_at, self.escaped_at, self.caught) = (None, f64::NEG_INFINITY, true);
        } else if g.arrest == 1 && before == 0 && self.busted_at.is_none() {
            (self.cuffed_at, self.freed_at, self.escaped_at) = (Some(t), None, f64::NEG_INFINITY);
        }
        let runs = g.arrest == 0 && chase && self.busted_at.is_none_or(|at| t - at > 0.5);
        let over = match (self.busted_at, self.cuffed_at) {
            (Some(at), _) => g.arrest == 0 && t - at > paint::BUSTED_BLUE + 0.5 || t - at > BUSTED_MAX,
            (None, Some(at)) => g.arrest == 0 || t - at > ARREST_MAX,
            _ => return,
        };
        if over && self.freed_at.is_none() {
            self.freed_at = Some(t);
        }
        if runs || self.freed_at.is_some_and(|at| t - at >= 1.0) {
            (self.cuffed_at, self.busted_at) = (None, None);
        }
    }

    /// For how long they have had him. None: not yet.
    fn had_for(&self, t: f64) -> Option<f64> {
        self.busted_at.map(|at| t - at).filter(|since| *since >= 0.0)
    }

    /// Whether the arrest plays on the PC, or on the devices these settings are for.
    pub fn is_busted(&self) -> bool {
        self.busted > 0.0
    }

    /// The name of what is going on, for the status line. Call once a frame.
    pub fn update(&mut self, g: &Game, t: f64, fx: &Settings) -> String {
        let dt = self.last_t.map_or(0.0, |last| t - last);
        self.last_t = Some(t);
        let prev = self.prev;
        if g.character > 0 {
            if self.who > 0 && self.who != g.character {
                // Somebody else's health and money: neither a hit nor a gain
                (self.changed_at, self.peak, self.money) = (t, 0, None);
            }
            self.who = g.character;
        }
        let other = t - self.changed_at < 1.5;
        if g.black && t - self.changed_at < ARRIVE_SECONDS {
            self.changed_at = t; // it shows when the picture is back
        }
        let (before, ratio) = (self.health(&prev), self.health(g));
        if let (Some(before), Some(ratio)) = (before, ratio)
            && before - ratio >= HIT_FRACTION
            && t - self.hit_at > 0.8
            && !other
        {
            self.hit_at = t.max(self.flashed + FLASH_GAP); // at most one flash in 0.8 s, also under automatic fire
            self.flashed = self.hit_at;
        }
        if fx.blasts && g.blast && !prev.blast && t - self.blast_at > 0.8 {
            self.blast_at = t.max(self.flashed + FLASH_GAP);
            self.flashed = self.blast_at;
        }
        self.firing = self.firing && t - self.fired_at < RAPID_FIRE + 0.1;
        if fx.shots && g.shots > prev.shots {
            if t - self.fired_at < RAPID_FIRE {
                if !self.firing && t - self.shot_at > 0.1 {
                    self.flashed = t; // the light comes up once more, and then stays
                }
                self.firing = true;
            } else if t - self.flashed >= FLASH_GAP {
                (self.shot_at, self.flashed) = (t, t);
            }
            self.fired_at = t;
        }
        // The stars it draws come up to half a minute before its count of them, which then can stay for most of a minute
        // after the chase. A second until it ends, for a gap must not end it
        let (stars, over) = match g.screen {
            1 | 2 | 4 | 6 => ([g.count, g.wanted].into_iter().find(|n| *n > 0).unwrap_or(1).min(6), false),
            0 | 3 | 5 => (self.chased, self.chased > 0),
            _ => (g.wanted, g.wanted > 0 && g.alert == 0),
        };
        self.over_from = over.then(|| self.over_from.unwrap_or(t));
        let chased = if self.over_from.is_some_and(|from| t - from >= 1.0) { 0 } else { stars };
        self.arrest(g, prev.arrest, t);
        // The arrest belongs to its chase: it counts for one end of a chase, and nothing of it for the next one
        match (std::mem::replace(&mut self.chased, chased), chased) {
            (1.., 0) => {
                if ratio.is_some_and(|r| r > 0.0) && g.arrest == 0 && !self.caught {
                    self.escaped_at = t;
                }
                self.caught = false;
            }
            (0, 1..) => self.caught = false,
            _ => {}
        }
        if ratio == Some(0.0) {
            (self.cuffed_at, self.busted_at) = (None, None);
        }
        self.busted = match self.freed_at {
            _ if !fx.busted || self.cuffed_at.or(self.busted_at).is_none() => 0.0,
            Some(at) => 1.0 - (t - at),
            None => 1.0,
        };
        if ratio == Some(0.0) && self.health(&prev) != Some(0.0) {
            self.dead_at = t;
        }
        // The game counts nothing, or still the other one's, for a moment after loading and after a switch
        if g.switching || other || g.cash == 0 && (self.money != Some(0) || g.black) {
            self.counted_from = t + COUNTED_AFTER;
        }
        if g.cash >= 0 {
            if t >= self.counted_from && self.money.is_some_and(|had| g.cash > had) {
                self.cash_at = t;
            }
            self.money = Some(g.cash);
        }
        self.prev = *g;
        self.dead = fx.dead && ratio == Some(0.0);
        self.low = fx.low_health && ratio.is_some_and(|r| 0.0 < r && r < fx.low_health_percent / 100.0);
        self.stars = if fx.police { chased } else { 0 };
        let flash = |on: bool, at: f64, seconds: f64| on && !fx.calm && (0.0..seconds).contains(&(t - at));
        (self.hit, self.hit_room) = (flash(fx.hit, self.hit_at, 0.5), flash(fx.hit, self.hit_at, 0.6));
        let steady = if self.firing { ((RAPID_FIRE + 0.1 - (t - self.fired_at)) / 0.1).clamp(0.0, 1.0) } else { 0.0 };
        let flare = (1.0 - (t - self.shot_at) / 0.2).max(0.0);
        self.muzzle = (flare.max(steady), if steady > 0.0 { STEADY + (1.0 - STEADY) * flare } else { 1.0 });
        self.shot = fx.shots && !fx.calm && self.muzzle.0 > 0.0;
        self.shooting = fx.shots && !fx.calm && t - self.fired_at < SHOOTING;
        self.shot_room = flash(fx.shots, self.shot_at, 0.3);
        self.blast = fx.blasts && (0.0..paint::BLAST_SECONDS).contains(&(t - self.blast_at));
        self.switch_from = g.switching.then(|| self.switch_from.unwrap_or(t));
        self.switching = fx.character && self.switch_from.is_some_and(|from| t - from < SWITCH_SECONDS);
        self.arrived = fx.character && !self.switching && t - self.changed_at < ARRIVE_SECONDS;
        // Not a bump, and not a helicopter that has taken off
        self.air_from = (g.vehicle && g.air).then(|| self.air_from.unwrap_or(t));
        self.jump = self.air_from.map(|from| t - from - JUMP_AFTER).filter(|since| fx.jump && (0.0..JUMP_SECONDS).contains(since));
        self.escaped = fx.escaped && t - self.escaped_at < 3.0;
        self.got_cash = fx.cash && t - self.cash_at < 1.5;
        if self.stars > 0 {
            // Accumulate phase so a star change alters speed without a jump.
            self.phase += dt * POLICE_MAX_HZ.min(0.8 + 0.2 * self.stars as f64) * if fx.calm { 0.4 } else { 1.0 };
        }
        match self {
            Self { dead: true, .. } => "dead".into(),
            _ if self.is_busted() => if self.had_for(t).is_some() { "busted" } else { "arrest" }.into(),
            Self { switching: true, .. } | Self { arrived: true, .. } => "character".into(),
            Self { hit: true, .. } => "hit".into(),
            Self { blast: true, .. } => "explosion".into(),
            Self { shot: true, .. } => "shot".into(),
            Self { stars: 1.., low, .. } => format!("police x{}{}", self.stars, if *low { " + low health" } else { "" }),
            Self { low: true, .. } => "low health".into(),
            Self { escaped: true, .. } => "escaped".into(),
            Self { got_cash: true, .. } => "money".into(),
            Self { jump: Some(_), .. } => "jump".into(),
            _ => "normal".into(),
        }
    }

    /// The colour of who is played now.
    fn color(&self) -> Rgb {
        match self.who {
            JASON => TEAL,
            LUCIA => PINK,
            _ => GOLD,
        }
    }

    /// How often the two characters' colours have circled around each other so far.
    fn turns(&self, t: f64, fx: &Settings) -> f64 {
        self.switch_from.map_or(0.0, |from| t - from) * if fx.calm { 0.15 } else { 0.35 }
    }

    /// A colour for each light of the PC. `base` is what shows when nothing happens.
    pub fn pc(&self, t: f64, leds: &Leds, fx: &Settings, base: Option<Vec<Rgba>>) -> Vec<Rgba> {
        let n = leds.len();
        let pc = |at: Places| at.has(Places::PC);
        // Something seen through, over what shows otherwise.
        let over = |f: &dyn Fn(&Led, bool) -> Rgba| {
            let mut base = base.iter().flatten();
            leds.color(|led, tall| {
                let top = f(led, tall);
                match base.next() {
                    None => top,
                    Some(&[r, g, b, _]) => solid(mix([r, g, b], [top[0], top[1], top[2]], f64::from(top[3]) / 255.0)),
                }
            })
        };
        if self.dead && pc(fx.dead_at) {
            return if fx.gradient { leds.color(|led, tall| paint::dead(led, tall, t - self.dead_at)) } else { vec![[120, 0, 0, 255]; n] };
        }
        if self.is_busted() && pc(fx.busted_at) {
            // all lights alike: the halves, white, blue
            let plain = |led: &Led, since: f64| match since {
                _ if since < paint::BUSTED[0] => paint::arrest(led, 0.0, true),
                _ => mix([235, 235, 245], [0, 20, 110], ((since - paint::BUSTED[2]) / (paint::BUSTED_BLUE - paint::BUSTED[2])).clamp(0.0, 1.0)),
            };
            return over(&|led, _| {
                let [r, g, b] = match self.had_for(t) {
                    None => paint::arrest(led, t - self.cuffed_at.unwrap_or(t), fx.calm),
                    Some(since) if fx.gradient => paint::busted(led, since),
                    Some(since) => plain(led, since),
                };
                [r, g, b, whole(255.0 * self.busted)]
            });
        }
        if self.switching && pc(fx.character_at) {
            let turns = self.turns(t, fx);
            return leds.color(|led, tall| if fx.gradient { paint::switching(led, tall, turns, [TEAL, PINK]) } else { solid(mix(TEAL, PINK, wave(2.0 * PI * turns))) });
        }
        if self.arrived && pc(fx.character_at) {
            let (done, color) = ((t - self.changed_at) / ARRIVE_SECONDS, self.color());
            return over(&|led, tall| if fx.gradient { paint::arrived(led, tall, done, color) } else { see_through(color, (255.0 * (1.0 - done)) as u8) });
        }
        // Shots cover everything, only a hit after the last flash is newer
        if (self.shot || self.shooting) && pc(fx.shots_at) && !(self.hit && self.hit_at > self.shot_at) {
            let (cover, bright) = (if self.shot { self.muzzle.0 } else { 0.0 }, self.muzzle.1 * fx.shots_strength / 100.0);
            let under = Self { shot: false, shooting: false, stars: 0, low: false, ..self.clone() }.pc(t, leds, fx, base.clone());
            let mut under = under.into_iter();
            return leds.color(|led, tall| {
                let light = if fx.gradient { paint::shot(led, tall, bright) } else { mix(BLACK, MUZZLE, bright) };
                match under.next() {
                    Some([r, g, b, a]) if a > 0 => solid(mix([r, g, b], light, cover)),
                    _ => [light[0], light[1], light[2], whole(255.0 * cover)],
                }
            });
        }
        if self.hit && pc(fx.hit_at) {
            let since = t - self.hit_at;
            let left = (255.0 * (1.0 - since / 0.5)) as u8;
            return over(&|led, tall| if fx.gradient { paint::hit(led, tall, since) } else { see_through(AMBER, left) });
        }
        let low = self.low && pc(fx.low_health_at);
        let rate = if fx.calm { 0.5 } else { 1.1 };
        let beat = wave(2.0 * PI * rate * t);
        let pulse = [(60.0 + 195.0 * beat) as u8, 0, 0, 255];
        if self.stars > 0 && pc(fx.police_at) {
            let slow = wave(2.0 * PI * self.phase);
            let swap = self.phase % 1.0 >= 0.5;
            return leds.color(|led, _| {
                if low && 1.0 / 3.0 < led.x && led.x < 2.0 / 3.0 {
                    pulse // the centre shows health, the sides show police
                } else if fx.gradient {
                    paint::police(led, self.phase, if fx.calm { slow } else { f64::from(u8::from(swap)) })
                } else if fx.calm {
                    solid(mix(RED, BLUE, if led.x < 0.5 { slow } else { 1.0 - slow })) // a slow fade, no hard swap
                } else {
                    solid(if (led.x < 0.5) != swap { RED } else { BLUE })
                }
            });
        }
        if low {
            return if fx.gradient { leds.color(|led, tall| paint::heart(led, tall, beat)) } else { vec![pulse; n] };
        }
        if self.escaped && t - self.escaped_at < 1.5 && pc(fx.escaped_at) {
            let since = (t - self.escaped_at) / 1.5;
            return over(&|led, _| if fx.gradient { paint::escaped(led, since) } else { see_through(GREEN, (255.0 * (1.0 - since)) as u8) });
        }
        base.unwrap_or_else(|| vec![CLEAR; n])
    }
}

/// Where the equalizer plays now: while the radio is on where it was chosen for the radio, else indoors where it was
/// chosen for clubs.
pub fn equalizer_at(g: &Game, fx: &Settings) -> Places {
    match () {
        () if !fx.sound => Places::NONE,
        () if g.radio_on() => if fx.sound_radio { fx.sound_radio_at } else { Places::NONE },
        () if fx.sound_indoors && g.in_club() => fx.sound_indoors_at,
        () => Places::NONE,
    }
}

/// The effect of its own, by its number in `signature::EFFECTS`, that the club shows. None: the equalizer, or no club.
pub fn signature_at(g: &Game, fx: &Settings) -> Option<usize> {
    if g.radio_on() || !fx.sound || !fx.sound_indoors { None } else { fx.signature(g.venue()?).effect() }
}

/// What shows while the lights go with the music: "music", or the effect of the club by its English name.
pub fn music_name(g: &Game, fx: &Settings) -> &'static str {
    signature_at(g, fx).map_or("music", |n| EFFECTS[n].name[0])
}

/// Whether it is worth listening for the equalizer.
pub fn sound_wanted(g: &Game, fx: &Settings) -> bool {
    equalizer_at(g, fx) != Places::NONE
}

/// What the equalizer shows of that sound. In the music of a club the bass is ten times as loud as all else, also as the
/// game itself has it: the other lights would hardly move.
pub fn equalized(g: &Game, fx: &Settings, levels: &Levels) -> Levels {
    let balanced = if g.radio_on() { fx.sound_balanced } else { fx.sound_balanced_clubs };
    if balanced { levels.evened() } else { levels.clone() }.times(fx.sound_strength / 100.0)
}

/// Whether the lights dance right now.
pub fn sound_on(g: &Game, fx: &Settings, levels: &Levels, t: f64) -> bool {
    if !sound_wanted(g, fx) {
        return false;
    }
    if g.radio_on() {
        return levels.music_for(t) > 0.3 && (!fx.sound_music_only || levels.pure || levels.beating(t));
    }
    levels.music_for(t) > 0.5
}

/// What the lights show, in words: `name` of the status line, but for "music" and "normal", which say too little. Only
/// what a light that is there shows.
pub fn in_words(name: &str, g: &Game, fx: &Settings, leds: &Leds, dancing: bool) -> String {
    if !matches!(name, "music" | "normal") {
        return name.into();
    }
    let (keys, mouse) = (!leds.keyboards().is_empty(), !leds.mice().is_empty());
    let others = leds.tall.len() > leds.keyboards().len() + leds.mice().len();
    let there = |at: Places| if keys || mouse || others {
        at.has(Places::KEYBOARD) && keys || at.has(Places::MOUSE) && mouse || at.has(Places::PC) && others
    } else {
        at != Places::NONE
    };
    let music = if dancing { equalizer_at(g, fx) } else { Places::NONE };
    let left = [Places::KEYBOARD, Places::MOUSE, Places::PC, Places::SKY, Places::LAMPS, Places::FLOOR].into_iter().filter(|p| !music.has(*p));
    let mut parts = vec![];
    if g.radio_on() && fx.radio && left.clone().any(|p| fx.radio_at.has(p) && there(p)) {
        parts.push(station::playing(g).map_or("radio", |s| s.name));
    }
    if there(music) {
        parts.push(music_name(g, fx));
    }
    if parts.is_empty() && g.interior > 0 && fx.interior && left.clone().any(|p| fx.interior_at.has(p) && there(p)) {
        parts.push("indoors");
    }
    if parts.is_empty() { "normal".into() } else { parts.join(" + ") }
}

/// Whether the colours of a station move with what it plays.
pub fn radio_wanted(g: &Game, fx: &Settings) -> bool {
    fx.radio && fx.radio_live && !fx.calm && fx.radio_at.among(fx.radio_still_at, false) != Places::NONE && g.radio_on() && (g.radio == station::PLAYER || station::playing(g).is_some())
}

/// Whether to listen to the radio itself, and not to all the PC plays.
pub fn only_radio(g: &Game, fx: &Settings) -> bool {
    fx.sound_music_only && g.radio_on() && (sound_wanted(g, fx) || radio_wanted(g, fx))
}

/// The music of the club to listen to, and not to all the PC plays.
pub fn only_club(g: &Game, fx: &Settings) -> Option<crate::game::Music> {
    g.club_music().filter(|_| fx.sound_music_only && !g.radio_on() && sound_wanted(g, fx))
}

fn station_hue(g: &Game) -> f64 {
    (g.radio % 360) as f64 / 360.0
}

/// The colour the equalizer starts from: the station's own, or one that wanders slowly in a club.
fn sound_hue(g: &Game, t: f64) -> f64 {
    if g.radio_on() { station_hue(g) } else { (t / 40.0) % 1.0 }
}

/// A colour of the equalizer, `step` of the way around: through those of a station that is known.
fn tone(g: &Game, t: f64, step: f64) -> Rgb {
    match station::playing(g).filter(|_| g.radio_on()) {
        Some(station) => station.color(0.5 - 0.5 * (2.0 * PI * step / 0.7).cos(), t),
        None => hue(sound_hue(g, t) + step),
    }
}

/// A graphic equalizer on each device: bass on the left, treble on the right. A device with rows, like a
/// keyboard, shows bars that rise from its bottom edge; a strip shows each band by its brightness.
pub fn pc_sound(levels: &Levels, leds: &Leds, g: &Game, t: f64) -> Vec<Rgba> {
    leds.color(|led, tall| {
        let band = ((led.x * BANDS as f64) as usize).min(BANDS - 1);
        let level = levels.bands[band];
        let strength = match tall {
            true if (1.0 - led.y) * 0.9 < level => 1.0,
            true => 0.06,
            false => 0.12 + 0.88 * level,
        };
        solid(mix(BLACK, tone(g, t, band as f64 * 0.09), strength))
    })
}

/// Colour at full strength and brightness, 0 to 1, of a part of the screen.
fn vivid(cells: impl Iterator<Item = Rgb>) -> (Rgb, f64) {
    let (mut sum, mut n) = ([0u64; 3], 0u64);
    for c in cells {
        (0..3).for_each(|i| sum[i] += u64::from(c[i]));
        n += 1;
    }
    let c = sum.map(|s| s as f64 / n.max(1) as f64);
    let (top, grey) = (c[0].max(c[1]).max(c[2]), (c[0] + c[1] + c[2]) / 3.0);
    if top < 8.0 {
        return ([20, 20, 40], 0.0);
    }
    let strong = c.map(|v| (grey + (v - grey) * 1.5).max(0.0)); // a screen's average is paler than it looks
    let scale = 255.0 / strong[0].max(strong[1]).max(strong[2]);
    (strong.map(|v| whole(v * scale)), top / 255.0)
}

fn size(grid: &Grid) -> Option<(usize, usize)> {
    let columns = grid.first()?.len();
    (columns > 0 && grid.iter().all(|r| r.len() == columns)).then_some((grid.len(), columns))
}

/// The room as an ambilight: each place shows the edge of the screen it sits at.
fn screen_looks(grid: &Grid) -> Looks {
    let Some((rows, columns)) = size(grid) else { return Looks::default() };
    let (high, wide) = ((rows / 3).max(1), (columns / 3).max(1));
    let part = |r: std::ops::Range<usize>, c: std::ops::Range<usize>| {
        let (color, strength) = vivid(grid[r].iter().flat_map(|row| row[c.clone()].iter().copied()));
        look(color, 12.0 + 43.0 * (5.0 * strength).round_ties_even(), 0.4) // in steps: a still picture sends nothing
    };
    Looks {
        sky: part(0..high, 0..columns),
        floor: part(rows - high..rows, 0..columns),
        left: part(0..rows, 0..wide),
        right: part(0..rows, columns - wide..columns),
    }
}

/// The screen on the PC's lights: a device with rows, like a keyboard, shows the whole picture, a strip the
/// lower half of the screen from left to right.
pub fn pc_screen(grid: &Grid, leds: &Leds) -> Option<Vec<Rgba>> {
    let (rows, columns) = size(grid)?;
    let shade = |(color, strength): (Rgb, f64)| solid(mix(BLACK, color, strength));
    let strip: Vec<Rgba> = (0..columns).map(|x| shade(vivid(grid[rows / 2..].iter().map(|row| row[x])))).collect();
    Some(leds.color(|led, tall| {
        let x = ((led.x * columns as f64) as usize).min(columns - 1);
        if tall { shade(vivid([grid[((led.y * rows as f64) as usize).min(rows - 1)][x]].into_iter())) } else { strip[x] }
    }))
}

/// The room's colours on the PC's lights: the left lamp's colour on the left, the right one's on the right.
fn pc_base(looks: &Looks, leds: &Leds) -> Option<Vec<Rgba>> {
    let shade = |l: Look| mix(BLACK, l.color, l.level.min(255.0) / 255.0);
    let any = looks.left.or(looks.right).or(looks.floor).or(looks.sky)?;
    let (a, b) = (shade(looks.left.unwrap_or(any)), shade(looks.right.unwrap_or(any)));
    Some(leds.color(|led, _| solid(mix(a, b, led.x))))
}

/// Decides what each place in the room shows, and what the PC shows while nothing happens to the player.
pub struct Director {
    bolt_at: f64,
    next_bolt: f64,
    /// For the time between two bolts of lightning. Any number but 0.
    seed: u64,
    /// What is heard of the radio's station.
    pub beat: Beat,
    pub stage: Stage,
    /// The station and the song or episode it played last, and since when there is a new one.
    song: (i64, i64),
    song_at: f64,
    /// The colours of the station, those before it, and since when they are there.
    shade: Option<(Shade, Shade, f64)>,
    /// The shortest and the longest time between two, in seconds.
    pub bolts: (f64, f64),
}

impl Default for Director {
    fn default() -> Self {
        Self { bolt_at: f64::NEG_INFINITY, next_bolt: 0.0, seed: 0x9E37_79B9_7F4A_7C15, beat: Beat::default(), stage: Stage::default(), song: (0, 0), song_at: f64::NEG_INFINITY, shade: None, bolts: (9.0, 25.0) }
    }
}

impl Director {
    /// Once a frame: whether another song begins. Not for a jingle or an advertisement, and not when the player
    /// chooses another station.
    pub fn song(&mut self, t: f64, g: &Game) {
        let shade = station::playing(g).map_or(Shade::Radio(station_hue(g)), Shade::Station);
        self.shade = match self.shade {
            _ if !g.radio_on() => None,
            None => Some((shade, shade, t)),
            Some((old, ..)) if old != shade => Some((shade, old, t)),
            same => same,
        };
        if !g.radio_on() {
            self.song = (0, 0);
        } else if g.track > 0 && self.song != (g.radio, g.track) {
            if self.song.0 == g.radio && (g.length < 0 || g.length >= 60) {
                self.song_at = t;
            }
            self.song = (g.radio, g.track);
        }
    }

    /// What a new song and the time it has played add to the picture of its station, in the station's own colours: one
    /// wave from the middle to both edges, and F7 to F12 that fill up.
    #[allow(clippy::too_many_arguments)]
    fn song_on(&self, color: Rgb, paint: &Paint, led: &Led, leds: &Leds, bar: bool, t: f64, bright: f64, strength: f64) -> Rgb {
        let tint = |k: f64, white: f64| {
            let own = match paint {
                Paint::Station(station, _) => station.color(k, t),
                Paint::Radio(h, _) => Shade::Radio(*h).color(k),
                Paint::Still { now, .. } => now.color(k),
                _ => return None,
            };
            Some(mix(BLACK, mix(own, [255; 3], white), bright))
        };
        let mut out = color;
        let at = (t - self.song_at) / 1.9;
        if (0.0..1.0).contains(&at) && !self.beat.calm && !matches!(paint, Paint::Still { .. }) {
            let far = (led.x - 0.5).abs() * 2.0;
            let wave = strength * (-((far - (at * 1.7 - 0.3)) / 0.2).powi(2)).exp() * ((1.0 - at) / 0.2).min(1.0);
            if let Some(tint) = tint(far, 0.22) {
                out = mix(out, tint, wave);
            }
        }
        if bar && let Some(key) = leds.song_key(led) && let Some(part) = self.stage.progress(t) && let Some(tint) = tint(key as f64 / 5.0, 0.18) {
            out = mix(mix(BLACK, out, 0.28), tint, 0.92 * (part * 6.0 - key as f64).clamp(0.0, 1.0));
        }
        out
    }

    fn random(&mut self, low: f64, high: f64) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        low + (high - low) * ((self.seed >> 11) as f64 / (1u64 << 53) as f64)
    }

    /// The looks of the room, and the PC's lights where an effect of the world plays there. `levels` only while
    /// the lights dance. `base`: what the music or the screen shows on the PC.
    #[allow(clippy::too_many_arguments)]
    pub fn look(&mut self, alerts: &Alerts, g: &Game, t: f64, fx: &Settings, leds: &Leds, levels: Option<&Levels>, screen: Option<&Grid>, hall: &Hall, base: Option<Vec<Rgba>>) -> (Looks, Option<Vec<Rgba>>) {
        let world = self.world(alerts, g, t, fx);
        let events = events(alerts, g, t, fx);
        let mut room = Looks::default();
        for layer in world.iter().filter(|l| !l.paint.covers()) {
            room.lay(&layer.looks, layer.at);
        }
        if let Some(screen) = screen.filter(|_| fx.ambilight) {
            room.lay(&screen_looks(screen).dim(fx.ambilight_brightness), fx.ambilight_at);
        }
        if let Some(levels) = levels {
            let looks = match signature_at(g, fx) {
                Some(effect) if fx.club_lamps != Lamps::Equalizer => hall_looks(hall, effect, fx),
                _ => sound(levels, g, t, fx),
            };
            room.lay(&looks, equalizer_at(g, fx));
        }
        if g.in_club() {
            for (look, percent) in [(&mut room.sky, fx.club_bright_sky), (&mut room.left, fx.club_bright_lamps), (&mut room.right, fx.club_bright_lamps), (&mut room.floor, fx.club_bright_floor)] {
                look.iter_mut().for_each(|l| l.dim(percent));
            }
        }
        // Whoever burns sees fire, whatever plays, and an explosion as well
        for layer in world.iter().filter(|l| l.paint.covers()) {
            room.lay(&layer.looks, layer.at);
        }
        for (looks, at) in &events {
            room.lay(looks, *at);
        }
        let flashed = |on: bool, at: f64| if on && !fx.calm { at } else { f64::NEG_INFINITY };
        let hit = flashed(fx.hit, alerts.hit_at).max(flashed(fx.shots, alerts.shot_at.max(alerts.fired_at)));
        if t - self.bolt_at.max(hit) < 1.2 {
            // Back quickly after a flash: a slow fade would wash it out
            room.each().into_iter().flatten().for_each(|l| l.seconds = l.seconds.min(0.4));
        }

        let own: Vec<&Layer> = world.iter().filter(|l| l.at.has(Places::PC)).collect();
        let pc = if let Some(base) = base {
            let (top, mut base) = (own.iter().filter(|l| matches!(l.paint, Paint::Damage(_) | Paint::Jump(_))).collect::<Vec<_>>(), base.into_iter());
            Some(leds.color(|led, tall| {
                let below = base.next().unwrap_or(CLEAR);
                if top.is_empty() { below } else { solid(top.iter().fold([below[0], below[1], below[2]], |below, l| l.paint.over(below, led, tall, t, 1.0))) }
            }))
        } else if fx.gradient {
            let (usual, station) = (fx.normal_brightness / 100.0, fx.tunes.playing(g).bright / 100.0);
            (!own.is_empty()).then(|| leds.color(|led, tall| {
                let mouse = leds.mice().contains(&led.device);
                let keyboard = leds.keyboards().contains(&led.device);
                solid(own.iter().fold(BLACK, |below, l| {
                    // a station has a brightness and a clock of its own
                    let radio = l.paint.radio();
                    let (bright, own_t) = if radio { (station, self.stage.time()) } else { (usual, t) };
                    let scene = match &l.paint {
                        _ if !keyboard || self.beat.calm => None,
                        Paint::Station(station, _) => station.scene,
                        // the player of the phone: podcasts
                        Paint::Radio(_, true) => Some(Scene::Mic),
                        _ => None,
                    };
                    let color = if let Some(scene) = scene {
                        mix(BLACK, self.stage.color(scene, led), bright)
                    } else {
                        l.paint.flag(led, mouse, own_t, bright).filter(|_| mouse || keyboard).unwrap_or_else(|| l.paint.over(below, led, tall, own_t, bright))
                    };
                    if mouse || keyboard { self.song_on(color, &l.paint, led, leds, keyboard && fx.radio_bar, t, bright, fx.radio_wave / 100.0) } else { color }
                }))
            }))
        } else {
            let mut view = Looks::default();
            own.iter().for_each(|l| view.lay(&l.looks, l.home));
            if !view.is_empty() {
                events.iter().for_each(|(looks, at)| view.lay(looks, if at.has(Places::PC) { Places::ROOM } else { Places::NONE }));
            }
            pc_base(&view, leds)
        };
        let pc = pc.map(|mut colors| {
            if g.in_club() {
                dim(&mut colors, fx.club_bright_pc);
            }
            colors
        });
        (room, pc)
    }

    /// The world around the player, from what is always there to what covers everything else.
    fn world(&mut self, alerts: &Alerts, g: &Game, t: f64, fx: &Settings) -> Vec<Layer> {
        let hour = g.hour.max(0) as f64 + g.minute.max(0) as f64 / 60.0;
        let (color, level) = sky(hour);
        let night = !(6.5..19.5).contains(&hour);
        let rain = if fx.rain { g.rain.clamp(0, 100) as f64 / 100.0 } else { 0.0 };
        let snow = if fx.rain { g.snow.clamp(0, 100) as f64 / 100.0 } else { 0.0 };
        // Measured in the game: about 2 on a usual day, 15 in a thunderstorm
        let wind = if fx.rain && g.interior <= 0 { ((g.wind as f64 - 5.0) / 10.0).clamp(0.0, 1.0) } else { 0.0 };
        let mut layers = vec![];
        let station_bright = fx.tunes.playing(g).bright;
        let mut add = |on: bool, at: Places, home: Places, looks: Looks, paint: Paint| {
            if on {
                layers.push(Layer { at, home, looks: looks.dim(if paint.radio() { station_bright } else { fx.normal_brightness }), paint });
            }
        };
        let day = |color: Rgb, level: f64, floor: Option<Look>| Looks {
            sky: look(color, level, 3.0),
            left: look(mix(color, [255, 120, 180], 0.35), level * 0.8, 4.0),
            right: look(mix(color, [80, 210, 255], 0.35), level * 0.8, 4.0),
            floor,
        };
        let later = sky((hour + 2.0) % 24.0);
        add(fx.sky, fx.sky_at, Places::ROOM, day(color, level, look(color, level * 0.4, 3.0)), Paint::Sky { now: (color, level), later });
        let wet = (mix(color, [50, 80, 170], 0.8 * rain), level * (1.0 - 0.5 * rain));
        add(rain > 0.0, fx.rain_at, Places::ROOM, day(wet.0, wet.1, look(wet.0, wet.1 * 0.4, 3.0)), Paint::Rain(rain));
        // snow is bright, at night as well
        let white = (mix(color, [205, 225, 255], 0.8 * snow), level + (level.max(150.0) - level) * snow);
        add(snow > 0.0, fx.rain_at, Places::ROOM, day(white.0, white.1, look(white.0, white.1 * 0.4, 3.0)), Paint::Snow(snow));
        if wind > 0.0 {
            // A storm: the light sways, each place in its turn; every two seconds, for the lamps blend it themselves
            let (color, level) = if snow > 0.0 { white } else { wet };
            let mut gusts = day(color, level, look(color, level * 0.4, 3.0));
            for (i, look) in gusts.each().into_iter().flatten().enumerate() {
                look.level *= 1.0 - 0.5 * wind * wave((t / 2.0).trunc() * 1.9 + i as f64 * 1.6);
                look.seconds = 1.8;
            }
            add(true, fx.rain_at, Places::ROOM, gusts, Paint::Wind(wind));
        }
        let warm = [255, 170, 90]; // lamps instead of the sky
        let drift = (t / 6.0) as usize % 4; // a new shade every six seconds, blended by the lamp itself
        let pair = |a: f64, b: f64, level: f64| {
            let (left, right) = (look(hue(a), level, 4.0), look(hue(b), level, 4.0));
            Looks { left, right, sky: left, floor: right }
        };
        // pink on the left, cyan on the right
        add(fx.neon && night, fx.neon_at, Places::LAMPS, pair([0.90, 0.87, 0.83, 0.87][drift], [0.50, 0.53, 0.58, 0.53][drift], 170.0), Paint::Neon);
        // indoors the neon of the street stays outside
        add(fx.interior && g.interior > 0, fx.interior_at, Places::ROOM, day(warm, 130.0, look(warm, 60.0, 2.0)), Paint::Interior);
        // every station has its own colours
        let (h, shade) = (station_hue(g), drift as f64 * 0.02);
        let known = station::playing(g);
        let [moving, still] = [false, true].map(|there| fx.radio_at.among(fx.radio_still_at, there));
        add(fx.radio && g.radio_on() && known.is_none(), moving, Places::LAMPS, pair(h + shade, h + 0.35 + shade, 190.0), Paint::Radio(h, g.radio == station::PLAYER));
        if let Some(station) = known {
            // Each lamp has one of its colours, and goes on to the next every twelve seconds, in four steps: with two
            // lamps all of them are seen as well. With the music they get brighter and darker too, in six steps: small
            // changes send nothing
            let (n, since) = ((t / 12.0).floor() % station.colors.len() as f64, t.rem_euclid(12.0));
            let on = n + [0.0, 0.35, 0.65, 0.85][(since - 8.0).max(0.0) as usize];
            let live = self.beat.live;
            let level = 190.0 * (1.0 - live * 0.8 * (1.0 - (5.0 * station.follows(&self.beat)).round_ties_even() / 5.0));
            let part = |place: f64| Some(Look { shades: Some((station.colors, on + place)), ..look(BLACK, level.round_ties_even(), if live > 0.0 { 0.15 } else { 2.0 })? }.lamp(0));
            add(fx.radio && g.radio_on(), moving, Places::LAMPS, Looks { left: part(0.0), right: part(1.0), sky: part(2.0), floor: part(3.0) }, Paint::Station(station, self.beat));
        }
        if let Some((now, before, since)) = self.shade.filter(|_| still != Places::NONE) {
            // Each lamp keeps one of the colours: with two or three of them the same comes again
            let part = |place: usize| match now {
                Shade::Station(s) => Some(Look { shades: Some((s.colors, place as f64)), ..look(BLACK, 190.0, 2.0)? }.lamp(0)),
                Shade::Radio(_) => look(now.color((place % 2) as f64), 190.0, 2.0),
            };
            add(fx.radio && g.radio_on(), still, Places::LAMPS, Looks { left: part(0), right: part(1), sky: part(2), floor: part(3) }, Paint::Still { now, before, there: ((t - since) / 1.2).clamp(0.0, 1.0) });
        }
        // Blue all around, white clouds in the pattern. Only a vehicle in the air counts: under a boat the ground is deep
        let color = if night { [15, 60, 190] } else { [60, 160, 255] };
        let high = g.chute || (g.vehicle && g.air && g.height >= HIGH);
        add(fx.flying && high, fx.flying_at, Places::ROOM, day(color, if night { 110.0 } else { 220.0 }, look(color, 70.0, 3.0)), Paint::Flying { night });
        // teal, yellow, red at top speed; in steps, so that a steady pace sends nothing
        let k = (g.speed as f64 / fx.top_speed).clamp(0.0, 1.0);
        let step = (k * 12.0).round_ties_even() / 12.0;
        add(fx.speed && g.vehicle && g.speed >= 0, fx.speed_at, Places::FLOOR, Looks::all(look(hue(0.5 - 0.5 * step), 50.0 + 205.0 * step, 0.4)), Paint::Speed(k));
        if fx.lightning && !fx.calm && g.rain > 60 && g.interior <= 0 {
            if t >= self.next_bolt {
                self.bolt_at = if self.next_bolt > 0.0 { t } else { f64::NEG_INFINITY };
                self.next_bolt = t + self.random(self.bolts.0, self.bolts.1);
            }
            let since = t - self.bolt_at;
            if since < 0.5 {
                layers.push(Layer { at: fx.lightning_at, home: Places::SKY, looks: Looks::all(flash([235, 240, 255])), paint: Paint::Lightning(since) });
            }
        }
        let mut add = |on: bool, at: Places, looks: Looks, paint: Paint| {
            if on {
                layers.push(Layer { at, home: Places::ROOM, looks: looks.dim(fx.normal_brightness), paint });
            }
        };
        // time slows down
        let lamp = look(GOLD, 200.0, 0.4);
        add(fx.focus && g.focus, fx.focus_at, Looks { sky: look([90, 0, 255], 120.0, 0.4), floor: look([90, 0, 255], 80.0, 0.4), left: lamp, right: lamp }, Paint::Focus);
        // slow waves, darker and deeper below the surface
        let (base, top) = if g.under { ([0, 40, 255], 110.0) } else { ([0, 190, 220], 190.0) };
        let part = |i: f64| {
            let w = wave((t / 2.0).trunc() * 1.6 + i * 1.6);
            look(mix(base, [0, 255, 200], 0.35 * w), top * (0.5 + 0.5 * w), 2.0)
        };
        add(fx.water && (g.under || g.swim), fx.water_at, Looks { floor: part(0.0), left: part(1.0), right: part(2.0), sky: part(3.0) }, Paint::Water { base, deep: g.under });
        let mut always = |on: bool, at: Places, home: Places, looks: Looks, paint: Paint| {
            if on {
                layers.push(Layer { at, home, looks, paint });
            }
        };
        if g.vehicle && (0..WORN).contains(&g.engine) {
            // the last fifth breathes, in steps of a second and a half
            let gone = 1.0 - g.engine as f64 / WORN as f64;
            let level = if gone > 0.8 && (t / 1.5) as u64 % 2 == 0 { 90.0 } else { 190.0 };
            always(fx.damage, fx.damage_at, Places::FLOOR, Looks::all(look(paint::damage(gone), level, 1.4)), Paint::Damage(gone));
        }
        if let Some(since) = alerts.jump {
            let (rise, fade) = ([160, 215, 255], if fx.calm { 1.0 } else { 0.3 });
            always(true, fx.jump_at, Places::ROOM, Looks { floor: look([40, 110, 255], 60.0, fade), ..Looks::all(look(rise, 255.0, fade)) }, Paint::Jump(since));
        }
        let color = mix([255, 60, 0], [255, 150, 20], wave((t / 0.6).trunc() * 2.4));
        let flicker = Some(Look { color, level: 220.0, seconds: 0.5, fire: true, flash: false, shades: None, lamps: None });
        always(fx.fire && g.fire, fx.fire_at, Places::ROOM, Looks { sky: look([255, 70, 0], 200.0, 0.4), floor: look([255, 30, 0], 200.0, 0.4), left: flicker, right: flicker }, Paint::Fire);
        let since = t - alerts.blast_at;
        let cool = (since / paint::BLAST_SECONDS * 4.0).trunc() / 4.0; // in steps, for the bridge
        let glow = match () {
            () if fx.calm => look([255, 90, 0], 150.0, 0.8),
            () if since < 0.25 => flash([255, 215, 150]),
            () => look(mix([255, 120, 20], [160, 15, 0], cool), 230.0 - 180.0 * cool, 0.4),
        };
        always(alerts.blast, fx.blasts_at, Places::ROOM, Looks::all(glow).dim(fx.blasts_strength), Paint::Blast { since, calm: fx.calm, strength: fx.blasts_strength / 100.0 });
        always(alerts.got_cash && alerts.stars == 0, fx.cash_at, Places::LAMPS.and(Places::FLOOR), Looks::all(look(GOLD, 255.0, 0.2)), Paint::Cash((t - alerts.cash_at) / 1.5));
        layers
    }
}

/// What happens to the player, for the room: from the least to the most important.
fn events(alerts: &Alerts, g: &Game, t: f64, fx: &Settings) -> Vec<(Looks, Places)> {
    let mut out = vec![];
    if !alerts.shooting && (alerts.stars > 0 || (fx.police && g.siren)) {
        out.push((police(alerts.stars, t, fx), fx.police_at));
    }
    if alerts.low && !alerts.shooting {
        // a heartbeat: the lamps beat, the rest of the room goes dark red
        let (every, on, fade) = if fx.calm { (2.4, 1.2, 1.0) } else { (1.2, 0.5, 0.3) };
        let lamp = look(RED, if t % every < on { 230.0 } else { 40.0 }, fade);
        let quiet = alerts.stars == 0;
        // without lamps the other places beat
        let rest = |level| if fx.low_health_at.has(Places::LAMPS) { look([120, 0, 0], level, 1.0) } else { lamp };
        out.push((Looks { left: lamp, right: lamp, sky: rest(50.0).filter(|_| quiet), floor: rest(60.0).filter(|_| quiet) }, fx.low_health_at));
    }
    let hit = alerts.hit_room && !(alerts.shot_room && alerts.shot_at > alerts.hit_at);
    if hit {
        out.push((Looks::all(flash(AMBER)), fx.hit_at));
    }
    if alerts.shot_room && !hit {
        out.push((Looks::all(flash(MUZZLE)).dim(fx.shots_strength), fx.shots_at));
    } else if alerts.shot && alerts.firing && !hit {
        // Rapid fire
        out.push((Looks::all(look(MUZZLE, 255.0 * STEADY, 0.3)).dim(fx.shots_strength), fx.shots_at));
    }
    if !hit && !alerts.shot_room && !alerts.shooting && alerts.got_cash && alerts.stars == 0 {
        out.push((Looks::all(look(GOLD, 255.0, 0.2)), fx.cash_at));
    }
    if alerts.escaped {
        // cops lost: a green wave from the floor to the ceiling
        let since = t - alerts.escaped_at;
        let part = |start: f64| look(GREEN, 220.0, 0.4).filter(|_| start <= since && since < start + 1.8);
        out.push((Looks { floor: part(0.0), left: part(0.5), right: part(0.5), sky: part(1.0) }, fx.escaped_at));
    }
    if alerts.switching {
        // the two colours circle around the room
        let turns = (alerts.turns(t, fx) * 8.0).trunc() / 8.0;
        let part = |at: f64| look(mix(TEAL, PINK, wave(2.0 * PI * (at - turns))), 200.0, 0.4);
        out.push((Looks { left: part(0.0), sky: part(0.25), right: part(0.5), floor: part(0.75) }, fx.character_at));
    } else if alerts.arrived {
        // and the new one's rises from the floor to the ceiling and sinks back into the world
        let (since, color) = (t - alerts.changed_at, alerts.color());
        let part = |start: f64| match () {
            () if since < start => look(color, 60.0, 0.2),
            () if since < start + 1.2 => look(color, 255.0, 0.3),
            () => look(color, 110.0, 0.8),
        };
        out.push((Looks { floor: part(0.0), left: part(0.3), right: part(0.3), sky: part(0.6) }, fx.character_at));
    }
    if alerts.is_busted() && alerts.busted >= 1.0 {
        // BUSTED: red and blue stand still once they have him, the lamps go white between dark bars, then a cold blue
        let [close, _, melt] = paint::BUSTED;
        let halves = |swap: bool, fade: f64| {
            let (a, b) = if swap { (BLUE, RED) } else { (RED, BLUE) };
            Looks { left: look(a, 255.0, fade), right: look(b, 255.0, fade), sky: look(b, 200.0, fade.max(0.1)), floor: look(a, 200.0, fade.max(0.1)) }
        };
        let looks = match alerts.had_for(t) {
            // no faster than the police in the room: bridges and lamps need their time
            None => halves(!fx.calm && ((t - alerts.cuffed_at.unwrap_or(t)) / fx.police_seconds) as i64 % 2 == 1, 0.0),
            Some(since) if since < close => halves(false, 0.0),
            Some(since) if since < melt => {
                let (white, dark) = (look([235, 235, 245], 140.0, 0.6), look([0, 20, 110], 20.0, 1.0));
                // without lamps the other places go white
                let rest = if fx.busted_at.has(Places::LAMPS) { dark } else { white };
                Looks { left: white, right: white, sky: rest, floor: rest }
            }
            Some(_) => Looks::all(look([0, 30, 160], 110.0, 2.5)),
        };
        out.push((looks, fx.busted_at));
    }
    if alerts.dead {
        // WASTED: the room goes out, only the ceiling is left and sinks away
        let dark = look(RED, 1.0, 1.0);
        let sky = if t - alerts.dead_at > 2.5 { look([150, 0, 0], 20.0, 2.5) } else { look([150, 0, 0], 160.0, 0.2) };
        out.push((Looks { sky, left: dark, right: dark, floor: dark }, fx.dead_at));
    }
    out
}

/// The room as an equalizer: bass on the floor, the two stereo sides on the lamps, treble on the ceiling.
/// The effect of a club on the lamps of the room, however many there are.
fn hall_looks(hall: &Hall, effect: usize, fx: &Settings) -> Looks {
    let place = |place: usize| {
        let lamps: [(Rgb, f64); LAMPS] = std::array::from_fn(|n| {
            let (color, level) = hall.lamp(effect, fx.club_lamps, place, n);
            (color, 255.0 * level)
        });
        let (color, level) = lamps[0];
        look(color, level, if fx.calm { 0.6 } else { 0.15 }).map(|l| Look { lamps: lamps.iter().any(|l| *l != lamps[0]).then_some(lamps), ..l })
    };
    Looks { left: place(0), right: place(1), sky: place(2), floor: place(3) }
}

fn sound(levels: &Levels, g: &Game, t: f64, fx: &Settings) -> Looks {
    let fade = if fx.calm { 0.6 } else { 0.1 };
    let step = |level: f64| 40.0 + 43.0 * (5.0 * level.min(1.0)).round_ties_even(); // six steps: small changes send nothing
    let b = &levels.bands;
    Looks {
        floor: look(tone(g, t, 0.0), step(b[0].max(b[1])), fade),
        left: look(tone(g, t, 0.3), step(levels.left.max(b[3])), fade),
        right: look(tone(g, t, 0.6), step(levels.right.max(b[4])), fade),
        sky: look(tone(g, t, 0.45), step((b[5] + b[6] + b[7]) / 3.0) * 0.8, fade * 2.0),
    }
}

/// 1-2 stars: the two lamps; 3-4: the ceiling joins in; 5-6: the floor as well. Slower with few stars. A place
/// that would wait for one that takes no part shows it from the first star.
fn police(stars: i64, t: f64, fx: &Settings) -> Looks {
    let step = fx.police_seconds * if stars < 3 { 1.6 } else { 1.0 } * if fx.calm { 3.0 } else { 1.0 };
    let (a, b) = if (t / step) as i64 % 2 != 0 { (RED, BLUE) } else { (BLUE, RED) };
    let fade = if fx.calm { step * 0.8 } else { 0.0 };
    let soft = if fx.calm { fade } else { 0.1 };
    let at = fx.police_at;
    Looks {
        left: look(a, 255.0, fade),
        right: look(b, 255.0, fade),
        sky: look(b, 200.0, soft).filter(|_| stars >= 3 || !at.has(Places::LAMPS)),
        floor: look(a, 220.0, soft).filter(|_| stars >= 5 || !at.has(Places::LAMPS.and(Places::SKY))),
    }
}
