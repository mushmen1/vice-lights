//! The signature effects of the clubs: pictures for the keyboard that move with the music, five for each place. In every
//! one the bass, the mids and the treble each move a part of their own, and the other lights show the three in its colours.
use std::collections::VecDeque;
use std::f64::consts::PI;

use crate::effects::{Body, Led, Leds, Rgb, Rgba, solid};
use crate::settings::Value;
use crate::sound::{BANDS, Levels};

pub struct Effect {
    /// What the settings call it.
    pub slug: &'static str,
    /// English, German, French.
    pub name: [&'static str; 3],
    /// Its colours for the bass, the mids and the treble.
    pub hues: [Rgb; 3],
}

/// Five for each place, in the order of `VENUES`.
pub const EFFECTS: [Effect; 45] = [
    Effect { slug: "spiral", name: ["LED spiral", "LED-Spirale", "Spirale LED"], hues: [[198, 29, 255], [35, 85, 255], [203, 214, 255]] },
    Effect { slug: "rings", name: ["Neon rings", "Neonringe", "Anneaux de néon"], hues: [[255, 19, 160], [128, 0, 255], [63, 219, 255]] },
    Effect { slug: "chandeliers", name: ["Chandeliers", "Kronleuchter", "Lustres et velours"], hues: [[255, 0, 34], [255, 39, 165], [255, 201, 109]] },
    Effect { slug: "carpet", name: ["Pink carpet", "Rosa Teppich", "Tapis rose"], hues: [[255, 25, 150], [255, 185, 50], [242, 222, 255]] },
    Effect { slug: "wave", name: ["Violet wave", "Violette Welle", "Vague violette"], hues: [[170, 0, 255], [50, 60, 255], [233, 174, 255]] },
    Effect { slug: "skyline", name: ["City at night", "Stadt bei Nacht", "Nuit sur la ville"], hues: [[255, 40, 184], [255, 165, 40], [190, 215, 255]] },
    Effect { slug: "glow", name: ["Soft light", "Sanftes Licht", "Lumière douce"], hues: [[255, 95, 10], [255, 30, 120], [66, 85, 255]] },
    Effect { slug: "beams", name: ["Light beams", "Lichtstrahlen", "Faisceaux"], hues: [[171, 39, 255], [255, 43, 150], [142, 196, 255]] },
    Effect { slug: "palms", name: ["Palm trees", "Palmen", "Palmiers"], hues: [[255, 60, 70], [22, 255, 98], [255, 225, 150]] },
    Effect { slug: "aurora", name: ["Aurora", "Polarlicht", "Aurore"], hues: [[170, 20, 255], [0, 255, 160], [217, 238, 255]] },
    Effect { slug: "lasers", name: ["Laser fan", "Laserfächer", "Éventail laser"], hues: [[255, 24, 154], [2, 212, 255], [134, 80, 255]] },
    Effect { slug: "door", name: ["Vault door", "Tresortür", "Porte du coffre"], hues: [[60, 140, 255], [0, 255, 179], [255, 250, 235]] },
    Effect { slug: "disc", name: ["Pink disc", "Rosa Scheibe", "Disque rose"], hues: [[255, 40, 150], [10, 60, 255], [255, 115, 10]] },
    Effect { slug: "tunnel", name: ["Tunnel", "Tunnel", "Tunnel"], hues: [[255, 14, 39], [0, 200, 220], [227, 250, 255]] },
    Effect { slug: "duel", name: ["Red against blue", "Rot gegen Blau", "Rouge contre bleu"], hues: [[255, 5, 25], [10, 60, 255], [255, 250, 245]] },
    Effect { slug: "jungle", name: ["Jungle", "Dschungel", "Jungle"], hues: [[255, 20, 150], [40, 255, 50], [255, 220, 90]] },
    Effect { slug: "sunrise", name: ["Sunrise", "Sonnenaufgang", "Lever de soleil"], hues: [[255, 194, 55], [255, 50, 80], [219, 222, 255]] },
    Effect { slug: "mirrorball", name: ["Mirror ball", "Discokugel", "Boule disco"], hues: [[255, 10, 145], [0, 255, 107], [255, 240, 239]] },
    Effect { slug: "beads", name: ["Bead curtain", "Perlenvorhang", "Rideau de perles"], hues: [[255, 80, 20], [0, 255, 216], [255, 215, 90]] },
    Effect { slug: "petals", name: ["Petals", "Blütenblätter", "Pétales"], hues: [[40, 255, 88], [255, 60, 160], [255, 225, 70]] },
    Effect { slug: "heart", name: ["Heartbeat", "Herzschlag", "Battement de cœur"], hues: [[255, 10, 40], [255, 0, 140], [255, 214, 235]] },
    Effect { slug: "money", name: ["Money rain", "Geldregen", "Pluie de billets"], hues: [[255, 0, 128], [42, 255, 94], [255, 205, 50]] },
    Effect { slug: "spotlight", name: ["Pink stage", "Rosa Bühne", "Scène rose"], hues: [[255, 37, 161], [255, 0, 27], [255, 211, 239]] },
    Effect { slug: "cards", name: ["Cards", "Karten", "Cartes"], hues: [[255, 0, 31], [255, 225, 205], [255, 179, 57]] },
    Effect { slug: "vinyl", name: ["Vinyl", "Schallplatte", "Vinyle"], hues: [[255, 15, 35], [255, 40, 170], [255, 250, 240]] },
    Effect { slug: "meters", name: ["VU meters", "VU-Meter", "VU-mètre"], hues: [[255, 30, 20], [255, 155, 0], [0, 215, 70]] },
    Effect { slug: "console", name: ["Mixing desk", "Mischpult", "Console"], hues: [[255, 110, 10], [0, 160, 255], [255, 40, 180]] },
    Effect { slug: "waveform", name: ["Waveform", "Wellenform", "Forme d'onde"], hues: [[70, 40, 255], [0, 225, 255], [255, 255, 255]] },
    Effect { slug: "tape", name: ["Tape reels", "Tonband", "Bande magnétique"], hues: [[255, 110, 10], [0, 180, 255], [255, 245, 230]] },
    Effect { slug: "pads", name: ["Pads", "Pads", "Pads"], hues: [[255, 90, 10], [0, 200, 255], [255, 40, 190]] },
    Effect { slug: "sign", name: ["Old sign", "Altes Schild", "Vieille enseigne"], hues: [[255, 12, 19], [255, 114, 29], [255, 90, 180]] },
    Effect { slug: "pole", name: ["Stage pole", "Bühnenstange", "Barre de scène"], hues: [[255, 4, 29], [255, 49, 173], [225, 240, 255]] },
    Effect { slug: "curtain", name: ["Red curtain", "Roter Vorhang", "Rideau rouge"], hues: [[255, 0, 17], [255, 50, 160], [255, 190, 60]] },
    Effect { slug: "flames", name: ["Flames", "Flammen", "Flammes"], hues: [[255, 100, 0], [255, 30, 140], [255, 201, 93]] },
    Effect { slug: "stripes", name: ["Stripes", "Streifen", "Rayures"], hues: [[255, 0, 22], [255, 60, 170], [255, 250, 245]] },
    Effect { slug: "jukebox", name: ["Jukebox", "Jukebox", "Jukebox"], hues: [[255, 120, 20], [40, 220, 90], [255, 236, 197]] },
    Effect { slug: "sunset", name: ["Sunset", "Sonnenuntergang", "Coucher de soleil"], hues: [[255, 205, 70], [255, 60, 70], [90, 170, 255]] },
    Effect { slug: "beersigns", name: ["Beer signs", "Bierschilder", "Enseignes de bière"], hues: [[255, 90, 20], [40, 180, 170], [255, 130, 160]] },
    Effect { slug: "lighthouse", name: ["Lighthouse", "Leuchtturm", "Phare"], hues: [[255, 217, 112], [0, 128, 255], [209, 219, 255]] },
    Effect { slug: "pint", name: ["Pint of beer", "Bierglas", "Pinte de bière"], hues: [[255, 135, 10], [255, 210, 90], [255, 245, 220]] },
    Effect { slug: "pillars", name: ["Pillars", "Säulen", "Piliers"], hues: [[255, 85, 0], [255, 25, 135], [255, 225, 190]] },
    Effect { slug: "pyramid", name: ["Pyramid", "Pyramide", "Pyramide"], hues: [[255, 100, 10], [255, 30, 150], [255, 220, 160]] },
    Effect { slug: "fireworks", name: ["Fireworks", "Feuerwerk", "Pyrotechnie"], hues: [[255, 190, 90], [255, 60, 10], [255, 250, 245]] },
    Effect { slug: "tiles", name: ["Floor tiles", "Bodenplatten", "Dalles"], hues: [[255, 95, 0], [255, 25, 140], [255, 240, 220]] },
    Effect { slug: "propeller", name: ["Propeller", "Propeller", "Hélice"], hues: [[255, 90, 0], [255, 25, 140], [255, 240, 222]] },
];

/// The settings of the places with effects of their own, as `Game::venue` numbers them.
pub const VENUES: [&str; 9] = ["club_nine1nine", "club_terrace", "club_vault", "club_vault_up", "club_jack", "club_studio", "club_delights", "club_anchor", "club_vyb"];

/// What a place can show, for a menu: its five effects, and the equalizer as last.
pub const CHOICES: [[(&str, [&str; 3]); 6]; 9] = {
    let mut all = [[("equalizer", ["Equalizer", "Equalizer", "Égaliseur"]); 6]; 9];
    let mut i = 0;
    while i < 45 {
        all[i / 5][i % 5] = (EFFECTS[i].slug, EFFECTS[i].name);
        i += 1;
    }
    all
};

/// What a place shows: one of `EFFECTS`, or the equalizer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signature(Option<u8>);

impl Signature {
    pub const EQUALIZER: Self = Self(None);

    pub const fn new(effect: u8) -> Self {
        Self(Some(effect))
    }

    /// Its number in `EFFECTS`. None: the equalizer.
    pub fn effect(self) -> Option<usize> {
        self.0.map(usize::from).filter(|n| *n < EFFECTS.len())
    }
}

impl Value for Signature {
    fn read(text: &str) -> Option<Self> {
        if text.eq_ignore_ascii_case("equalizer") {
            return Some(Self::EQUALIZER);
        }
        EFFECTS.iter().position(|e| e.slug.eq_ignore_ascii_case(text)).map(|n| Self::new(n as u8))
    }
}

/// How the lamps of the room share what is heard, at any number of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lamps {
    /// All alike, in the colour of what is loudest.
    #[default]
    Strongest,
    /// Each has a part of its own.
    Share,
    /// The bass goes from one to the next.
    Pingpong,
    /// All alike, in a mixture of the three.
    Blend,
    /// The bass goes round the room: the floor, the left, the ceiling, the right.
    Round,
    /// As the equalizer has always had them: the bass on the floor, the mids at the sides, the treble on the ceiling.
    Equalizer,
}

/// As the settings call them, and as a menu does.
pub const LAMP_WAYS: [(&str, [&str; 3]); 6] = [
    ("strongest", ["Strongest part", "Stärkster Teil", "La plus forte"]),
    ("share", ["Shared out", "Aufgeteilt", "Partage"]),
    ("pingpong", ["Ping-pong", "Pingpong", "Ping-pong"]),
    ("blend", ["Blend", "Mischung", "Mélange"]),
    ("round", ["Round the room", "Rund um den Raum", "Tour de la pièce"]),
    ("equalizer", ["Original equalizer", "Equalizer wie zuvor", "Égaliseur d'origine"]),
];

impl Value for Lamps {
    fn read(text: &str) -> Option<Self> {
        let n = LAMP_WAYS.iter().position(|w| w.0.eq_ignore_ascii_case(text))?;
        Some([Self::Strongest, Self::Share, Self::Pingpong, Self::Blend, Self::Round, Self::Equalizer][n])
    }
}

/// A beat of the bass drum.
#[derive(Clone, Copy)]
struct Kick {
    age: f64,
    n: i64,
}

/// What is heard in a club, as the effects use it: all from 0 to 1, and each part by what it does against its usual.
pub struct Hall {
    at: Option<f64>,
    time: f64,
    calm: bool,
    usual: [f64; BANDS],
    /// Between what the mids and the treble have moved lately, the lowest and the highest.
    span: [(f64, f64); BANDS],
    bands: [f64; BANDS],
    pub bass: f64,
    pub mids: f64,
    pub treble: f64,
    /// The bass, softer: for what rises and sinks.
    pub slow: f64,
    kicks: VecDeque<Kick>,
    count: i64,
    /// The last one that turned something over: what swaps its colours does so less than three times a second, whatever
    /// the music does.
    turned: Kick,
    /// Runs on, faster when it is loud.
    go: f64,
    /// A wheel that turns by a notch with each beat.
    dial: f64,
    /// The bands, falling slowly.
    caps: [f64; BANDS],
    /// The top of each of the three lately.
    tops: [f64; 3],
    /// The three, every 0.05 s, the newest first.
    past: VecDeque<[f64; 3]>,
    past_due: f64,
}

impl Default for Hall {
    fn default() -> Self {
        Self { at: None, time: 0.0, calm: false, usual: [0.0; BANDS], span: [(0.0, 0.0); BANDS], bands: [0.0; BANDS], bass: 0.0, mids: 0.0, treble: 0.0, slow: 0.0, kicks: VecDeque::new(), count: 0, turned: Kick { age: 9.0, n: 0 }, go: 0.0, dial: 0.0, caps: [0.0; BANDS], tops: [0.0; 3], past: VecDeque::new(), past_due: 0.0 }
    }
}

const PAST: usize = 48;

type C = [f64; 3];

fn clip(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn mix(a: C, b: C, k: f64) -> C {
    let k = clip(k);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
fn mul(a: C, k: f64) -> C {
    a.map(|v| v * k.max(0.0))
}
fn add(a: C, b: C) -> C {
    std::array::from_fn(|i| a[i] + b[i])
}
/// 1 at 0, and less and less further away.
fn bell(d: f64, wide: f64) -> f64 {
    (-(d * d) / (wide * wide)).exp()
}
/// Only looks random: the same for the same place.
fn rnd(a: f64, b: f64) -> f64 {
    let s = (a * 127.1 + b * 311.7).sin() * 43758.5453;
    s - s.floor()
}
fn ramp(colors: &[C], k: f64) -> C {
    let k = clip(k) * (colors.len() - 1) as f64;
    let i = (k as usize).min(colors.len() - 2);
    mix(colors[i], colors[i + 1], k - i as f64)
}
/// From -half to half, over and over.
fn round(v: f64, all: f64) -> f64 {
    v.rem_euclid(all) - all / 2.0
}

const HEART: [&[u8; 10]; 6] = [b"0111001110", b"1111111111", b"1111111111", b"0111111110", b"0001111000", b"0000110000"];
const HEART_INSIDE: [&[u8; 10]; 6] = [b"0000000000", b"0011001100", b"0011111100", b"0001111000", b"0000110000", b"0000000000"];
const PALM: [&[u8; 7]; 6] = [b"0110110", b"1101011", b"1001001", b"0001000", b"0001000", b"0001000"];
/// How high the houses are in each column of keys.
const HOUSES: [usize; 22] = [2, 2, 4, 4, 4, 1, 3, 3, 2, 2, 5, 5, 3, 3, 1, 4, 4, 2, 2, 3, 3, 1];
const FLOWERS: [(f64, f64, bool); 6] = [(2.0, 1.0, false), (5.5, 4.0, true), (9.0, 1.3, false), (13.0, 4.0, false), (16.0, 1.0, true), (19.5, 3.7, false)];

impl Hall {
    /// Once a frame. `levels` is None while nothing is heard.
    pub fn hear(&mut self, now: f64, levels: Option<&Levels>, calm: bool) {
        let dt = self.at.map_or(0.0, |at| (now - at).clamp(0.0, 0.25));
        (self.at, self.calm) = (Some(now), calm);
        self.time += dt;
        let heard = levels.map_or([0.0; BANDS], |l| l.bands);
        let (up, down) = if calm { (5.0, 2.5) } else { (30.0, 9.0) };
        let before = self.bands[0].max(self.bands[1]);
        let mut now_bass: f64 = 0.0;
        for i in 0..BANDS {
            // a part that always plays would only be a steady light: what rises over its usual counts
            self.usual[i] += (heard[i] - self.usual[i]) * (dt / 2.5).min(1.0);
            let base = 0.55 * self.usual[i];
            let mut v = clip((heard[i] - base) / (1.0 - base));
            let (low, high) = &mut self.span[i];
            *low += (heard[i] - *low) * (dt * if heard[i] < *low { 8.0 } else { 0.35 }).min(1.0);
            *high += (heard[i] - *high) * (dt * if heard[i] > *high { 20.0 } else { 0.35 }).min(1.0);
            if i < 2 {
                now_bass = now_bass.max(v);
            } else {
                // full songs never leave the mids silent: what counts is how far they come up from their lowest. A sound
                // that only stays is a faint light
                v = 0.2 * heard[i] + 0.85 * clip((heard[i] - *low) / (*high - *low).max(0.15)) * heard[i].min(0.5) * 2.0;
                v = clip(v);
            }
            self.bands[i] += (v - self.bands[i]) * (dt * if v > self.bands[i] { up } else { down }).min(1.0);
            self.caps[i] += (self.bands[i] - self.caps[i]) * (dt * if self.bands[i] > self.caps[i] { 18.0 } else { 3.5 }).min(1.0);
        }
        let b = &self.bands;
        let (most, mean) = (b[2..6].iter().copied().fold(0.0, f64::max), b[2..6].iter().sum::<f64>() / 4.0);
        (self.bass, self.mids, self.treble) = (b[0].max(b[1]), clip(0.6 * most + 0.55 * mean), b[6].max(b[7]));
        self.slow += (self.bass - self.slow) * (dt * 5.0).min(1.0);
        for kick in &mut self.kicks {
            kick.age += dt;
        }
        self.turned.age += dt;
        let gap = if calm { 1.2 } else { 0.24 };
        if now_bass > 0.45 && now_bass - before > 0.25 && self.kicks.back().is_none_or(|k| k.age > gap) {
            self.count += 1;
            if self.turned.age > 0.335 {
                self.turned = Kick { age: 0.0, n: self.turned.n + 1 };
            }
            self.kicks.push_back(Kick { age: 0.0, n: self.count });
            if self.kicks.len() > 4 {
                self.kicks.pop_front();
            }
        }
        let loud = clip(0.45 * self.bass + 0.35 * self.mids + 0.25 * self.treble);
        self.go += dt * (0.5 + 1.3 * loud) * if calm { 0.5 } else { 1.0 };
        self.dial += (self.count as f64 * PI / 6.0 - self.dial) * (dt * 9.0).min(1.0);
        let three = [self.bass, self.mids, self.treble];
        for (top, v) in self.tops.iter_mut().zip(three) {
            *top = v.max(*top - dt * 0.35);
        }
        self.past_due += dt;
        while self.past_due > 0.05 {
            self.past_due -= 0.05;
            self.past.push_front(three);
            self.past.truncate(PAST);
        }
    }

    /// Whether this light glints right now: each at a pace of its own, and all only a few times a second.
    fn glint(&self, x: f64, y: f64, over: f64) -> f64 {
        let turn = (self.time * if self.calm { 1.0 } else { 7.0 } + rnd(x, y) * 7.0).floor();
        if rnd(x + turn * 3.1, y * 2.7 + turn) > over { 1.0 } else { 0.0 }
    }

    /// The colour of every light of the PC.
    pub fn lights(&self, effect: usize, leds: &Leds) -> Vec<Rgba> {
        let hues = EFFECTS[effect].hues.map(|c| c.map(f64::from));
        let mut runs = leds.runs().iter();
        leds.color(|led, tall| {
            let (&(run, at), body) = (runs.next().unwrap_or(&(1, 0.5)), leds.body(led.device));
            // a picture needs a field of lights; the few of a fan, a memory module or a mouse would only show a corner of it
            let field = leds.keyboards().contains(&led.device) || tall && body.columns >= 8 && body.lights >= 60;
            let color = if leds.mice().contains(&led.device) {
                self.mouse(effect, hues, led, body, tall, (run, at))
            } else if field {
                self.key(effect, led.x * 21.0, led.y * 5.0)
            } else if run < 3 {
                self.alone(effect)
            } else {
                self.strip(hues, led, at, run)
            };
            solid(color.map(|v| v.clamp(0.0, 255.0).round() as u8))
        })
    }

    /// One light or two have no middle and no ends: all three, as a lamp has them.
    fn alone(&self, effect: usize) -> C {
        let (color, level) = self.lamp(effect, Lamps::Strongest, 0, 0);
        mul(color.map(f64::from), level)
    }

    /// The bass from the middle to both ends, the mids on all the rest, and the treble as sparks. `at`: 0 to 1 along it, of
    /// `all` lights.
    fn strip(&self, hues: [C; 3], led: &Led, at: f64, all: usize) -> C {
        let below = if (at - 0.5).abs() * 2.0 <= self.bass * 0.85 { mul(hues[0], 0.35 + 0.75 * self.bass) } else { mul(hues[1], 0.08 + self.mids) };
        // each in turn, two at least: of few lights chance would often light none
        let (place, turn) = ((at * 31.0).round() + (led.y * 7.0).round() * 40.0, (self.time * if self.calm { 1.0 } else { 7.0 }).floor());
        let spark = if all < 12 {
            let nth = (at * (all - 1) as f64).round() as i64;
            f64::from(u8::from((nth - turn as i64 * 3).rem_euclid((all as i64 / 2).max(2)) == 0))
        } else {
            self.glint(place, led.device as f64 + 9.0, 0.8)
        };
        add(below, mul(hues[2], spark * self.treble))
    }

    /// The logo for the bass, the wheel for the treble, all between them for the mids. A mouse of one light or two has all
    /// three on each.
    fn mouse(&self, effect: usize, hues: [C; 3], led: &Led, body: &Body, tall: bool, (run, at): (usize, f64)) -> C {
        let wheel = mul(hues[2], 0.1 + self.treble);
        let logo = mul(hues[0], 0.12 + self.bass);
        // it runs round where there are enough lights for that
        let sway = if body.lights < 8 { 0.0 } else { 0.4 };
        let rim = |turn: f64| mul(hues[1], (0.1 + self.mids) * (1.0 - sway + sway * (turn * 2.0 - self.time * if self.calm { 1.0 } else { 4.0 }).sin()));
        match () {
            // Razer's grid: the wheel and the logo in its middle columns, round them the lights of the edge
            () if tall && body.lights >= 40 => match (led.x - 0.5).abs() < 0.25 && led.y < 0.95 {
                true if led.y < 0.42 => wheel,
                true => logo,
                false => rim((led.y - 0.5).atan2(led.x - 0.5)),
            },
            () if body.lights < 3 || body.flat() && run < 3 => self.alone(effect),
            () if body.flat() => self.strip(hues, led, at, run),
            // elsewhere the front is the wheel and the back the logo
            () if led.y - body.top < 0.01 => wheel,
            () if body.bottom - led.y < 0.01 => logo,
            () => rim(led.x * 2.0 * PI),
        }
    }

    /// What a lamp of the room shows: its colour, and its level from 0 to 1. `place`: 0 left, 1 right, 2 the ceiling, 3 the
    /// floor. `n`: which one of those there, from 0.
    pub fn lamp(&self, effect: usize, way: Lamps, place: usize, n: usize) -> (Rgb, f64) {
        // the bass softer: a lamp that jumps is a flash
        let all = [self.slow.max(self.bass * 0.8), self.mids, self.treble * 0.9].map(|v| (v * 6.0).round() / 6.0);
        const ALL: [f64; 3] = [1.0; 3];
        const NO_BASS: [f64; 3] = [0.0, 1.0, 1.0];
        let (bass, mids, treble) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let parts = match way {
            Lamps::Strongest | Lamps::Blend | Lamps::Equalizer => ALL,
            // the low sounds near the floor and the high ones at the ceiling; with more lamps at a place it has all three
            Lamps::Share => [[bass, mids, treble], [NO_BASS, bass, mids], [treble, mids, bass], [bass, treble, mids]][place % 4][n % 3],
            Lamps::Pingpong if (self.turned.n as usize + n + [0, 1, 0, 1][place % 4]).is_multiple_of(2) => ALL,
            Lamps::Round if self.turned.n % 4 == [1, 3, 2, 0][place % 4] => ALL,
            Lamps::Pingpong | Lamps::Round => NO_BASS.map(|v| v * 0.7),
        };
        let three: [f64; 3] = std::array::from_fn(|i| all[i] * parts[i]);
        // a part that is not this lamp's leaves no colour on it, also while nothing plays
        let weights: [f64; 3] = std::array::from_fn(|i| if way == Lamps::Blend { three[i] } else { three[i].powi(3) } + 0.001 * parts[i].ceil());
        let sum: f64 = weights.iter().sum();
        let hues = EFFECTS[effect].hues;
        let color = std::array::from_fn(|i| (0..3).map(|k| f64::from(hues[k][i]) * weights[k]).sum::<f64>() / sum).map(|v: f64| v.round() as u8);
        let loud = if way == Lamps::Blend { (three.iter().sum::<f64>() / 1.7).min(1.0) } else { three.into_iter().fold(0.0, f64::max) };
        (color, 0.14 + 0.86 * loud)
    }

    /// The picture on a keyboard: `x` 0 to 21 from left to right, `y` 0 to 5 from top to bottom.
    fn key(&self, effect: usize, x: f64, y: f64) -> C {
        let (b, d, h, t, go) = (self.bass, self.mids, self.treble, self.time, self.go);
        let (up, side) = ((5.0 - y) / 5.0, (x - 10.5).abs());
        let (col, row) = (x.round().clamp(0.0, 21.0) as usize, y.round().clamp(0.0, 5.0) as usize);
        match effect {
            // NINE1NINE
            0 => {
                let (u, v) = ((x - 10.5) * 0.55, y - 2.5);
                let r = u.hypot(v);
                let k = (0.5 + 0.5 * (v.atan2(u) * 2.0 - r * 1.25 + go * 3.0).cos()).powf(1.7);
                let c = add(mul([20.0, 90.0, 255.0], k * (0.12 + 1.1 * d) + 0.05), mul([225.0, 20.0, 255.0], bell(r, 0.9 + 2.2 * b) * (0.15 + b)));
                add(c, mul([225.0, 245.0, 255.0], self.glint(x, y, 0.84) * h * k * 1.3))
            }
            1 => {
                let r = ((x - 10.5) / 11.0).hypot((y - 2.5) / 5.5);
                let mut c = mul([95.0, 0.0, 190.0], 0.08 + 0.95 * d);
                for k in &self.kicks {
                    c = add(c, mul(if k.n % 2 == 1 { [255.0, 20.0, 150.0] } else { [255.0, 90.0, 220.0] }, bell(r - k.age * 1.05, 0.14) * clip(1.2 - k.age) * 1.1));
                }
                add(c, mul([60.0, 230.0, 255.0], self.glint(x, y, 0.84) * h * 1.2))
            }
            2 => {
                let fold = 0.5 + 0.5 * (x * 1.35 + (t * 0.5).sin() * 0.5).sin();
                let mut c = mul([225.0, 0.0, 30.0], (0.12 + b) * (0.25 + 0.75 * fold));
                if y > 3.4 {
                    c = add(mul(c, 0.35), mul([255.0, 40.0, 170.0], (0.08 + d) * if y > 4.4 { 1.0 } else { 0.55 }));
                }
                let wide = 2.6 - y * 0.75;
                if wide > 0.0 {
                    for middle in [3.5, 10.5, 17.5] {
                        let k = bell(x - middle, wide);
                        c = add(mul(c, 1.0 - 0.8 * k), mul([255.0, 205.0, 110.0], k * (0.14 + h * (0.6 + 0.7 * rnd(x + (t * 8.0).floor(), y)))));
                    }
                }
                c
            }
            3 => {
                let wide = 1.4 + y * 1.15;
                if side < wide - 0.5 {
                    mul([255.0, 25.0, 150.0], (0.1 + 1.1 * b) * (0.6 + 0.4 * (y * 1.6 - go * 5.0).sin()))
                } else if side < wide + 0.8 {
                    mul([255.0, 185.0, 50.0], 0.1 + d)
                } else {
                    add([20.0, 0.0, 36.0], mul([255.0, 250.0, 255.0], self.glint(x, y, 0.88) * h * 1.1))
                }
            }
            4 => {
                let top = 0.28 + 0.5 * self.slow + 0.12 * (x * 0.5 + go * 1.6).sin();
                if (up - top).abs() < 0.11 {
                    add([60.0, 20.0, 90.0], mul([255.0, 215.0, 255.0], h))
                } else if up < top {
                    mul([50.0, 60.0, 255.0], 0.1 + d)
                } else {
                    mul([170.0, 0.0, 255.0], bell(up - top, 0.5) * (0.1 + b))
                }
            }
            // its terrace
            5 => {
                let level = 5 - row;
                let (px, py) = (col as f64, row as f64);
                if level < HOUSES[col] {
                    let house = (1..=col).filter(|q| HOUSES[*q] != HOUSES[*q - 1]).count();
                    if rnd(px, py) > 0.25 {
                        mul([[255.0, 60.0, 160.0], [255.0, 165.0, 40.0], [60.0, 170.0, 255.0]][house % 3], 0.12 + (0.6 + 0.6 * rnd(px, py)) * d)
                    } else {
                        [8.0, 10.0, 38.0]
                    }
                } else {
                    let sky = mul(ramp(&[[255.0, 40.0, 120.0], [130.0, 20.0, 190.0], [40.0, 10.0, 120.0]], level as f64 / 5.0), 0.2 + b * (1.1 - level as f64 * 0.13));
                    let star = if rnd(px * 3.0, py) > 0.62 { h * (0.4 + 0.6 * self.glint(x, y, 0.5)) } else { 0.0 };
                    add(sky, mul([225.0, 235.0, 255.0], star))
                }
            }
            6 => [([255.0, 105.0, 10.0], b), ([255.0, 20.0, 120.0], d), ([60.0, 90.0, 255.0], h)].into_iter().enumerate().fold([12.0, 2.0, 22.0], |c, (i, (color, v))| {
                let i = i as f64;
                let (mx, my) = (10.5 + 9.0 * (t * 0.35 + i * 2.1).sin(), 2.5 + 1.6 * (t * 0.43 + i * 2.3).sin());
                add(c, mul(color, bell(x - mx, 3.6 + 2.6 * v) * bell(y - my, 2.2 + v) * (0.15 + v)))
            }),
            7 => {
                let high = 6.0 - y;
                let (violet, pink, pale) = ([170.0, 40.0, 255.0], [255.0, 40.0, 150.0], [150.0, 220.0, 255.0]);
                [(violet, b), (pink, d), (pale, h), (pink, d), (violet, b)].into_iter().enumerate().fold(mix([26.0, 5.0, 60.0], [8.0, 4.0, 34.0], high / 6.0), |c, (i, (color, v))| {
                    let i = i as f64;
                    let lean = (go * (0.5 + i * 0.06) + i * 1.6).sin() * 0.75;
                    add(c, mul(color, bell(x - 1.5 - i * 4.5 - high * lean, 0.75 + high * 0.16) * (0.1 + 1.1 * v)))
                })
            }
            8 => {
                let tree = if col < 11 { col.wrapping_sub(2) } else { col.wrapping_sub(13) };
                if PALM[row].get(tree) == Some(&b'1') {
                    mul([20.0, 235.0, 90.0], 0.14 + d)
                } else if row == 0 && col % 2 == 1 {
                    mul([255.0, 225.0, 150.0], 0.1 + h)
                } else {
                    mul(ramp(&[[255.0, 90.0, 20.0], [255.0, 30.0, 130.0], [90.0, 10.0, 170.0]], up), 0.12 + 0.85 * b * (1.1 - up * 0.5))
                }
            }
            9 => {
                let veil = clip(0.5 + 0.4 * (x * 0.4 + t * 0.6 + (t * 0.3).sin() * 2.0).sin() + 0.3 * (x * 0.23 - t * 0.45).sin());
                let c = add(mul(ramp(&[[0.0, 240.0, 120.0], [0.0, 190.0, 230.0]], up), veil * (0.08 + d) * (1.1 - (up - 0.55).abs())), mul([170.0, 20.0, 255.0], bell(up, 0.2 + 0.45 * b) * (0.1 + b)));
                let star = if y < 2.4 && rnd(x, y + 3.0) > 0.6 { h * (0.3 + 0.7 * self.glint(x, y, 0.5)) } else { 0.0 };
                add(c, mul([230.0, 235.0, 255.0], star))
            }
            // The Vault, below
            10 => {
                let (u, v) = ((x - 10.5) * 0.62, 6.4 - y);
                let q = v.atan2(u) * (6.2 + 0.9 * (go * 0.5).sin()) + (go * 0.8).sin() * 1.5;
                let i = (q / PI + 0.5).floor().rem_euclid(3.0) as usize % 3;
                let ray = q.cos().abs().powi(7) * (0.1 + 1.15 * [b, d, h][i]) * clip(u.hypot(v) / 1.5);
                add([2.0, 5.0, 18.0], mul([[255.0, 20.0, 140.0], [0.0, 220.0, 255.0], [140.0, 80.0, 255.0]][i], ray))
            }
            11 => {
                let (u, v) = ((x - 10.5) * 0.62, y - 2.5);
                let (r, a) = (u.hypot(v), v.atan2(u) + self.dial);
                if r < 1.5 {
                    return mul([90.0, 190.0, 255.0], 0.15 + b);
                }
                let mut c = mul([0.0, 235.0, 165.0], (0.5 + 0.5 * (a * 6.0).cos()).powf(2.2) * (0.12 + d));
                for k in &self.kicks {
                    c = add(c, mul([40.0, 110.0, 255.0], bell(r - 1.0 - k.age * 9.0, 1.0) * clip(1.0 - k.age)));
                }
                add(c, mul([255.0, 250.0, 235.0], bell(r - 3.6, 1.3) * (0.5 + 0.5 * (a * 6.0 + 3.1).cos()).powi(4) * h * 1.7))
            }
            12 => {
                let (r, big) = ((x - 10.5).hypot((y - 2.5) * 1.05), 1.6 + 1.6 * b);
                if (side - 6.5).abs() < 0.6 || (side - 8.5).abs() < 0.6 {
                    mul([255.0, 115.0, 10.0], 0.1 + h)
                } else if r < big {
                    mul(mix([255.0, 20.0, 140.0], [255.0, 130.0, 200.0], b), 0.35 + 0.7 * b)
                } else {
                    add(mul([10.0, 60.0, 255.0], 0.06 + 0.8 * d), mul([255.0, 20.0, 140.0], bell(r - big, 1.4) * b * 0.6))
                }
            }
            13 => {
                let q = (side / 10.5).max((y - 2.5).abs() / 3.0);
                let arch = (0.5 + 0.5 * ((q + 0.08).ln() * 7.0 - go * 4.0).cos()).powf(2.5);
                let c = add(mul(mix([0.0, 90.0, 255.0], [0.0, 240.0, 140.0], q), arch * (0.1 + d)), mul([255.0, 10.0, 30.0], bell(q, 0.16 + 0.4 * b) * (0.15 + b)));
                add(c, mul([240.0, 250.0, 255.0], self.glint(x, y, 0.8) * arch * h * 1.3))
            }
            14 => {
                let border = 10.5 + 7.0 * (b - d);
                let wave = 0.65 + 0.35 * (y * 1.2 + x * 0.6 - go * 3.0).sin();
                if (x - border).abs() < 0.9 {
                    mul([255.0, 250.0, 245.0], 0.15 + h)
                } else if x < border {
                    mul([255.0, 5.0, 25.0], (0.08 + b) * wave)
                } else {
                    mul([10.0, 60.0, 255.0], (0.08 + d) * wave)
                }
            }
            // The Vault, upstairs
            15 => {
                let w = go * 0.8;
                let leaf = 0.5 + 0.25 * (x * 0.95 + (y * 1.4 + w).sin() * 1.3 + w).sin() + 0.25 * (x * 0.4 - y * 1.1 - w * 0.7).sin();
                let mut c = mul(ramp(&[[0.0, 60.0, 30.0], [0.0, 170.0, 50.0], [110.0, 240.0, 30.0]], leaf), 0.12 + 0.95 * d);
                for (fx, fy, orange) in FLOWERS {
                    let flower = mul(if orange { [255.0, 110.0, 0.0] } else { [255.0, 20.0, 150.0] }, 0.25 + 0.85 * b);
                    c = mix(c, flower, bell((x - fx).hypot((y - fy) * 1.1), 0.7 + 1.3 * b) * 1.25);
                }
                add(c, mul([255.0, 240.0, 120.0], self.glint(x, y, 0.88) * h * 1.2))
            }
            16 => {
                let sky = mul(ramp(&[[255.0, 90.0, 10.0], [255.0, 30.0, 100.0], [110.0, 20.0, 160.0], [30.0, 15.0, 90.0]], up / (0.55 + 0.6 * d)), 0.12 + 0.8 * d);
                let sun = mul([255.0, 205.0, 60.0], bell(x - 10.5, 2.0 + 4.0 * b) * bell(up - 0.02, 0.2 + 0.35 * b) * (0.2 + b));
                let star = if y < 2.4 && rnd(x, y) > 0.55 { h * (0.35 + 0.65 * self.glint(x, y, 0.5)) } else { 0.0 };
                add(add(sky, sun), mul([225.0, 230.0, 255.0], star))
            }
            17 => {
                let green = 0.5 + 0.5 * (x * 0.42 + y * 0.5 - t * 0.5).sin();
                let c = add(mul([210.0, 0.0, 120.0], (1.0 - green) * (0.1 + b)), mul([0.0, 190.0, 80.0], green * (0.08 + d)));
                (0..3).map(f64::from).fold(c, |c, r| {
                    let q = x + go * (3.0 + r * 0.5) + r * 1.7;
                    let spot = bell(round(q, 4.4), 0.7) * bell(y - (r * 2.0 + 0.5 + (q / 4.4).floor().sin() * 0.4), 0.75);
                    add(c, mul([255.0, 250.0, 245.0], spot * (0.08 + 1.1 * h)))
                })
            }
            18 => {
                let floor = mul([255.0, 80.0, 20.0], bell(up, 0.2 + 0.5 * b) * (0.1 + b));
                if col % 2 == 1 {
                    return floor;
                }
                let (i, gold) = (col as f64, col % 6 == 0);
                let bead = (0.5 + 0.5 * ((y - go * (1.4 + rnd(i, 0.0))) * 2.1 + i * 2.0).sin()).powf(1.5);
                mix(floor, if gold { mul([255.0, 215.0, 90.0], 0.12 + 1.05 * h) } else { mul([0.0, 230.0, 195.0], 0.12 + 1.05 * d) }, bead)
            }
            19 => {
                let grass = add([6.0, 8.0, 20.0], mul([30.0, 220.0, 60.0], bell(up, 0.15 + 0.55 * b) * (0.1 + b)));
                (0..3).map(f64::from).fold(grass, |c, r| {
                    let q = x - go * (2.5 + r * 0.5) + y * 0.7 + r * 1.9;
                    let i = (q / 3.4).floor();
                    let petal = if (i + r).rem_euclid(3.0) < 0.5 { mul([255.0, 225.0, 70.0], 0.14 + 1.05 * h) } else { mul([255.0, 60.0, 160.0], 0.14 + 1.05 * d) };
                    mix(c, petal, bell(round(q, 3.4), 0.8) * bell(y - (r * 2.0 + 0.5 + (go + i).sin() * 0.6), 0.8) * 1.15)
                })
            }
            // Jack of Hearts
            20 => {
                let at = |shape: &[&[u8; 10]; 6]| shape[row].get(col.wrapping_sub(6)) == Some(&b'1');
                if at(&HEART_INSIDE) {
                    mul(mix([235.0, 0.0, 35.0], [255.0, 80.0, 90.0], b), 0.4 + 0.65 * b)
                } else if at(&HEART) {
                    mul([255.0, 10.0, 40.0], 0.12 + b)
                } else {
                    add(mul([200.0, 0.0, 110.0], 0.07 + 0.85 * d), mul([255.0, 225.0, 240.0], self.glint(x, y, 0.84) * h * 1.1))
                }
            }
            21 => {
                let pair = (x / 2.0).floor();
                let stage = mul([190.0, 0.0, 95.0], (0.08 + 0.8 * b) * (1.1 - side / 16.0));
                (0..3).map(f64::from).fold(stage, |c, i| {
                    let note = if (pair + i) % 3.0 < 0.5 { mul([255.0, 205.0, 50.0], 0.18 + 0.95 * h) } else { mul([40.0, 245.0, 90.0], 0.18 + 0.95 * d) };
                    let fall = (go * (2.0 + 1.6 * rnd(pair, i)) + rnd(pair, i + 5.0) * 11.0) % 11.0 - 2.0;
                    mix(c, note, bell(y - fall, 0.65))
                })
            }
            22 => {
                if side > 5.6 {
                    return mul([235.0, 0.0, 25.0], (0.1 + d) * (0.35 + 0.65 * (0.5 + 0.5 * (x * 1.5 + (t * 0.7 + y * 0.2).sin()).sin())));
                }
                let light = bell(side, 1.0 + y * 0.9);
                add(add([24.0, 0.0, 16.0], mul([255.0, 40.0, 160.0], light * (0.12 + b))), mul([255.0, 240.0, 250.0], self.glint(x, y, 0.75) * h * light * 1.4))
            }
            23 => {
                let kick = self.turned;
                let pair = (x / 2.0).floor();
                let p = clip((kick.age - (pair - 5.0).abs() * 0.04) * if self.calm { 1.2 } else { 4.5 });
                let red = (pair as i64 + (y / 2.0) as i64 + kick.n + i64::from(p < 0.5)) % 2 == 1;
                let open = 0.2 + 0.8 * (p * 2.0 - 1.0).abs();
                let card = if red { mul([245.0, 0.0, 30.0], (0.12 + b) * open) } else { mul([255.0, 225.0, 205.0], (0.07 + 0.8 * d) * open) };
                add(card, mul([255.0, 200.0, 60.0], self.glint(x, y, 0.88) * h))
            }
            24 => {
                let (u, v) = ((x - 10.5) * 0.5, y - 2.5);
                let r = u.hypot(v);
                if (x - 19.6 + y * 0.8).abs() < 0.7 && y < 4.5 {
                    mul([255.0, 250.0, 240.0], 0.15 + h)
                } else if r < 0.8 + 0.7 * b {
                    mul([255.0, 15.0, 35.0], 0.25 + 0.85 * b)
                } else if r > 4.3 {
                    [14.0, 4.0, 12.0]
                } else {
                    mul([255.0, 40.0, 170.0], (0.05 + d) * (0.5 + 0.5 * (v.atan2(u) * 2.0 - go * 2.4).cos()).powi(2) * (0.75 + 0.25 * (r * 5.0).sin()))
                }
            }
            // its studio
            25 => {
                let (i, p) = ((row / 2).min(2), x / 21.0);
                let level = [b, d, h][i];
                if (x - self.tops[i] * 21.0).abs() < 0.6 {
                    return [255.0; 3];
                }
                let c = if p < 0.6 { [0.0, 215.0, 70.0] } else if p < 0.82 { [255.0, 155.0, 0.0] } else { [255.0, 15.0, 15.0] };
                mul(c, if p > level { 0.05 } else if row % 2 == 1 { 0.6 } else { 1.0 })
            }
            26 => {
                let i = ((x / 2.75) as usize).min(7);
                let v = self.caps[i];
                if x - i as f64 * 2.75 < 1.0 {
                    return [8.0, 12.0, 18.0];
                }
                let c = if i < 2 { [255.0, 110.0, 10.0] } else if i < 6 { [0.0, 160.0, 255.0] } else { [255.0, 40.0, 180.0] };
                if (up - v).abs() < 0.11 { [255.0, 248.0, 235.0] } else { mul(c, if up < v { 0.85 } else { 0.08 }) }
            }
            27 => {
                let was = self.past.get(((21.0 - x) * 2.0).round() as usize).copied().unwrap_or_default();
                let far = (y - 2.5).abs() / 3.0;
                let in_it = |v: f64| clip((v - far) * 5.0 + 0.4);
                if x > 20.4 {
                    return mul([255.0, 20.0, 20.0], 0.3 + 0.7 * was[0]);
                }
                let c = mix(mul([70.0, 40.0, 255.0], in_it(was[0])), [0.0, 225.0, 255.0], in_it(was[1] * 0.75));
                mul(mix(c, [255.0; 3], in_it(was[2] * 0.55) * 1.3 * was[2]), 0.4 + 0.6 * x / 21.0)
            }
            28 => {
                for (middle, color, v) in [(4.5, [255.0, 110.0, 10.0], b), (16.5, [0.0, 180.0, 255.0], d)] {
                    let r = (x - middle).hypot(y - 2.5);
                    if r < 0.8 {
                        return [30.0, 30.0, 36.0];
                    }
                    if r < 3.1 {
                        let spoke = (0.5 + 0.5 * ((y - 2.5).atan2(x - middle) * 3.0 - go * 3.0).cos()).powf(1.5);
                        return mul(color, (0.1 + 1.05 * v) * (0.3 + 0.7 * spoke));
                    }
                }
                if row == 1 || row == 4 {
                    mul([255.0, 245.0, 230.0], (0.1 + h) * if (x - go * 6.0).rem_euclid(3.0) < 1.6 { 1.0 } else { 0.2 })
                } else {
                    [10.0, 8.0, 14.0]
                }
            }
            29 => {
                let (i, r) = ((x / 2.75).floor(), (row / 2).min(2));
                if x - i * 2.75 < 0.8 {
                    return [10.0, 10.0, 14.0];
                }
                let on = rnd(i + (t * if self.calm { 1.0 } else { 4.0 }).floor() * 3.0, r as f64) > 0.5;
                mul([[255.0, 40.0, 190.0], [0.0, 200.0, 255.0], [255.0, 90.0, 10.0]][r], 0.09 + [h, d, b][r] * if on { 1.1 } else { 0.2 })
            }
            // Delights
            30 => {
                if col == 0 || col == 21 || row == 0 || row == 5 {
                    let p = if row == 0 { x } else if col == 21 { 21.0 + y } else if row == 5 { 47.0 - x } else { 52.0 - y };
                    // an old tube that flickers now and then, a part of it at a time
                    let bad = !self.calm && rnd((t * 9.0).floor(), (x / 5.5).floor()) > 0.93;
                    return mul(mix([255.0, 20.0, 130.0], [255.0, 170.0, 220.0], (0.5 + 0.5 * (p * 0.75 - t * 5.0).sin()).powi(3)), (0.15 + 1.05 * h) * if bad { 0.5 } else { 1.0 });
                }
                add(mul([215.0, 0.0, 15.0], 0.07 + 0.75 * b), mul([255.0, 120.0, 30.0], bell(y - 2.5 - (x * 0.75 - go).sin() * 0.8, 0.6) * (0.08 + 1.1 * d)))
            }
            31 => {
                let a = y * 1.05 + go * 2.6;
                let (at, front) = (10.5 + a.sin() * (3.0 + 4.0 * d), a.cos() > 0.0);
                let near = bell(x - at, 1.25);
                let ribbon = mul([255.0, 50.0, 175.0], near * if front { 1.0 } else { 0.5 } * (0.15 + 1.1 * d));
                let mut c = mul([225.0, 0.0, 15.0], (0.07 + 0.8 * b) * (1.0 - side / 24.0));
                if !front {
                    c = add(c, ribbon);
                }
                if side < 0.6 {
                    c = mul([225.0, 240.0, 255.0], 0.14 + h);
                }
                if front { add(mul(c, 1.0 - 0.7 * near), ribbon) } else { c }
            }
            32 => {
                if row == 0 {
                    return mul([255.0, 190.0, 60.0], 0.1 + h * (0.55 + 0.6 * rnd(x + (t * 7.0).floor(), 0.0)));
                }
                let fold = 0.5 + 0.5 * (x * 1.25 + (t * 0.8 + x * 0.12).sin() * 1.6 + y * 0.12).sin();
                add(mul([225.0, 0.0, 15.0], fold.powf(1.5) * (0.1 + b)), mul([255.0, 50.0, 160.0], (1.0 - fold).powf(1.5) * (0.07 + d)))
            }
            33 => {
                let fire = (0.12 + 0.75 * b + 0.1 * (x * 1.3 + t * 5.0).sin() + 0.1 * (x * 0.6 - t * 7.0).sin() - up) * 2.0;
                if fire > 0.0 {
                    mul(ramp(&[[220.0, 0.0, 20.0], [255.0, 100.0, 0.0], [255.0, 225.0, 100.0]], fire), 0.9)
                } else {
                    add(mul([255.0, 30.0, 140.0], 0.06 + 0.6 * d), mul([255.0, 210.0, 90.0], self.glint(x, y, 0.86) * h * 1.1))
                }
            }
            34 => {
                let v = (x + y * 1.2 - go * 2.6).rem_euclid(7.0);
                if v < 3.0 { mul([235.0, 0.0, 20.0], 0.1 + b) } else if v < 5.8 { mul([255.0, 60.0, 170.0], 0.08 + 0.95 * d) } else { mul([255.0, 250.0, 245.0], 0.1 + h) }
            }
            // The Rusty Anchor
            35 => {
                let edge = x.min(21.0 - x);
                if edge < 4.0 {
                    let bubble = bell(round(up * 5.0 - t * 2.2 - edge * 1.7, 3.0), 0.55);
                    let tube = ramp(&[[255.0, 30.0, 20.0], [255.0, 150.0, 0.0], [40.0, 220.0, 90.0], [0.0, 150.0, 255.0]], (up * 0.7 + edge * 0.12 + t * 0.13) % 1.0);
                    add(mul(tube, 0.1 + 0.85 * d), mul([255.0, 245.0, 215.0], bubble * h * 1.1))
                } else if up <= b * (1.12 - 0.07 * side) {
                    mul(ramp(&[[255.0, 80.0, 5.0], [255.0, 215.0, 80.0]], up), 0.95)
                } else {
                    [34.0, 12.0, 2.0]
                }
            }
            36 => {
                let tide = 0.2 + 0.4 * self.slow + (x * 0.55 + t * 1.6).sin() * 0.06;
                if up < tide - 0.02 {
                    add(mix([0.0, 45.0, 120.0], [0.0, 120.0, 170.0], up / tide), mul([255.0, 215.0, 140.0], self.glint(x, y, 0.6) * h * 1.1))
                } else {
                    let sky = mul(ramp(&[[255.0, 110.0, 20.0], [255.0, 40.0, 80.0], [110.0, 20.0, 130.0]], up * 1.05), 0.12 + 0.9 * d);
                    mix(sky, [255.0, 205.0, 70.0], bell(x - 10.5, 1.6 + 2.4 * b) * bell(up - 0.45, 0.2 + 0.22 * b) * (0.35 + 0.8 * b))
                }
            }
            37 => {
                let i = ((x + 0.3) / 3.75) as usize;
                let (u, below) = (x + 0.3 - i as f64 * 3.75, row >= 3);
                if u < 3.0 && row % 3 < 2 && i < 6 {
                    let r = usize::from(below);
                    let band = [r, r, 2 + r, 4 + r, 6 + r, 7 - r][i];
                    mul([[255.0, 30.0, 30.0], [255.0, 150.0, 20.0], [30.0, 225.0, 90.0], [50.0, 130.0, 255.0], [255.0, 60.0, 170.0], [255.0, 225.0, 160.0]][i], 0.08 + 1.1 * self.bands[band])
                } else {
                    [30.0, 12.0, 4.0]
                }
            }
            38 => {
                if x < 2.4 && y < 4.0 {
                    return if row == 0 { mul([255.0, 225.0, 120.0], 0.3 + 0.8 * b) } else if row % 2 == 1 { [150.0, 20.0, 20.0] } else { [120.0, 110.0, 100.0] };
                }
                if y > 3.9 {
                    return mul([0.0, 110.0, 220.0], (0.12 + d) * (0.65 + 0.35 * (x * 0.9 - go * 3.0 + y).sin()));
                }
                let off = y - 0.6 - (go * 0.9).sin() * 0.16 * (x - 2.0) - 0.05 * (x - 2.0);
                let star = if rnd(x, y + 7.0) > 0.72 { h * (0.3 + 0.7 * self.glint(x, y, 0.5)) } else { 0.0 };
                add(add([5.0, 6.0, 26.0], mul([255.0, 215.0, 90.0], bell(off, 0.45 + x * 0.06) * (0.1 + b))), mul([225.0, 235.0, 255.0], star))
            }
            39 => {
                let full = 0.3 + 0.5 * self.slow + 0.03 * (x * 0.8 + t * 2.0).sin();
                if up > full + 0.3 {
                    [26.0, 11.0, 4.0]
                } else if up > full {
                    mul([255.0, 245.0, 220.0], 0.14 + h * (0.7 + 0.35 * rnd(x + (t * 6.0).floor(), y)))
                } else {
                    let bubble = if rnd(x, 2.0) > 0.35 { bell(round(up * 5.0 - t * 3.0 - rnd(x, 0.0) * 3.0, 3.0), 0.6) * d } else { 0.0 };
                    add(mul(ramp(&[[190.0, 75.0, 0.0], [255.0, 165.0, 20.0]], up / full), 0.25 + 0.5 * b), mul([255.0, 235.0, 140.0], bubble))
                }
            }
            // VYB
            40 => {
                let i = ((x - 2.0) / 4.25).round().clamp(0.0, 4.0) as usize;
                if (x - 2.0 - i as f64 * 4.25).abs() > 1.2 {
                    return mul([120.0, 35.0, 0.0], 0.08 + 0.4 * b * (1.0 - up));
                }
                let c = [[255.0, 85.0, 0.0], [255.0, 25.0, 135.0], [255.0, 225.0, 190.0]][if i == 2 { 2 } else { i % 2 }];
                mul(c, if up <= [b, d, h, d, if i == 4 { b } else { d }][i] * 1.1 { 0.8 + 0.2 * (x * 2.0 + t * 4.0).sin() } else { 0.07 })
            }
            41 => {
                let wide = (y + 0.6) * 1.55;
                if side > wide {
                    mul([255.0, 30.0, 150.0], (0.08 + d) * (0.5 + 0.5 * ((side - wide) * 1.3 - go * 3.0).sin()).powf(1.5))
                } else if wide - side < 1.1 {
                    mul([255.0, 220.0, 160.0], 0.14 + h)
                } else {
                    mul(ramp(&[[255.0, 70.0, 0.0], [255.0, 140.0, 20.0]], up), if up <= b * 1.08 { 0.95 } else { 0.08 })
                }
            }
            42 => {
                let mut c = mul(ramp(&[[235.0, 70.0, 0.0], [130.0, 0.0, 80.0]], up), 0.07 + 0.7 * d);
                for k in self.kicks.iter().filter(|k| k.age < 1.15) {
                    for i in 0..12 {
                        let (n, j) = (k.n as f64, f64::from(i));
                        let sx = if i % 2 == 1 { 5.5 } else { 15.5 } + (rnd(n, j) - 0.5) * 13.0 * k.age;
                        let sy = 5.3 - (6.0 + 6.0 * rnd(j, n + 3.0)) * k.age + 7.0 * k.age * k.age;
                        let far = (x - sx).hypot(y - sy);
                        if far < 1.8 {
                            c = add(c, mul(mix([255.0, 235.0, 150.0], [255.0, 110.0, 10.0], k.age * 1.3), bell(far, 0.7) * clip(1.2 - k.age)));
                        }
                    }
                }
                add(c, mul([255.0; 3], self.glint(x, y, 0.88) * h))
            }
            43 => {
                let i = ((x / 2.0) as i64 + (y / 2.0) as i64 * 2 + self.turned.n) as usize % 3;
                mul([[255.0, 95.0, 0.0], [255.0, 25.0, 140.0], [255.0, 240.0, 220.0]][i], 0.08 + [b, d, h][i])
            }
            _ => {
                let (u, v) = ((x - 10.5) * 0.55, y - 2.5);
                let r = u.hypot(v);
                let w = (v.atan2(u) * 2.0 - go * 2.6).cos();
                let blade = w.abs().powf(0.7);
                let c = if w > 0.0 { mul([255.0, 90.0, 0.0], blade * (0.08 + b)) } else { mul([255.0, 25.0, 140.0], blade * (0.08 + d)) };
                add(c, mul([255.0, 245.0, 230.0], (bell(r, 0.9) + bell(r - 5.6, 0.5)) * (0.08 + h)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard() -> Leds {
        Leds::new((0..132).map(|i| Led { x: (i % 22) as f64 / 21.0, y: (i / 22) as f64 / 5.0, device: 0 }).collect()).with_keyboards(vec![0])
    }

    /// Four seconds of a part of the sound alone: a hit every half second in these bands.
    fn hall(part: std::ops::Range<usize>, calm: bool) -> Hall {
        let mut hall = Hall::default();
        for i in 0..=80 {
            let mut levels = Levels::default();
            part.clone().for_each(|band| levels.bands[band] = if i % 10 == 0 { 1.0 } else { 0.0 });
            hall.hear(i as f64 * 0.05, Some(&levels), calm);
        }
        hall
    }

    #[test]
    fn bass_mids_and_treble_each_move_every_effect() {
        let leds = keyboard();
        let quiet = hall(0..0, false);
        let parts = [hall(0..2, false), hall(2..6, false), hall(6..8, false)];
        assert!(parts[0].kicks.len() == 4 && parts[1].kicks.is_empty() && parts[2].kicks.is_empty());
        for (n, effect) in EFFECTS.iter().enumerate() {
            let light = |h: &Hall| h.lights(n, &leds).iter().map(|c| c[..3].iter().map(|v| i64::from(*v)).collect::<Vec<_>>()).collect::<Vec<_>>();
            let shown = parts.each_ref().map(light);
            let still = light(&quiet);
            for (i, lit) in shown.iter().enumerate() {
                // some keys clearly brighter than without it
                let more = lit.iter().zip(&still).filter(|(a, b)| a.iter().sum::<i64>() > b.iter().sum::<i64>() + 90).count();
                assert!(more >= 4, "{} part {i}: {more}", effect.slug);
            }
            assert!(shown[0] != shown[1] && shown[1] != shown[2], "{}", effect.slug);
        }
    }

    #[test]
    fn the_other_lights_show_all_three_as_well() {
        // a strip, a mouse as Razer has it, and one with a wheel, a logo and a strip
        let strip = (0..30).map(|i| Led { x: i as f64 / 29.0, y: 0.5, device: 0 });
        let grid = (0..63).map(|i| Led { x: (i % 7) as f64 / 6.0, y: (i / 7) as f64 / 8.0, device: 1 });
        let zones = [Led { x: 0.0, y: 0.2, device: 2 }, Led { x: 0.0, y: 0.8, device: 2 }].into_iter().chain((0..9).map(|i| Led { x: i as f64 / 8.0, y: 0.5, device: 2 }));
        let leds = Leds::new(strip.chain(grid).chain(zones).collect()).with_mice(vec![1, 2]);
        let parts = [hall(0..2, false), hall(2..6, false), hall(6..8, false)];
        for n in 0..EFFECTS.len() {
            let [bass, mids, treble] = parts.each_ref().map(|h| h.lights(n, &leds).iter().map(|c| c[..3].iter().map(|v| u32::from(*v)).sum::<u32>()).collect::<Vec<_>>());
            // the middle of the strip, its ends, and sparks
            assert!(bass[14] > mids[14] / 3 && mids[0] > bass[0] + 60 && (0..30).any(|i| treble[i] > 120), "{n}");
            // the logo, the light beside it and the wheel: of the grid, then of the other one
            for (logo, edge, wheel) in [(30 + 7 * 7 + 3, 30..30 + 63, 30 + 2 * 7 + 3), (94, 95..104, 93)] {
                assert!(bass[logo] > treble[logo] + 60 && treble[wheel] > bass[wheel] + 60 && edge.clone().any(|i| mids[i] > bass[i] + 60), "{n}");
            }
            // one lamp: the colour of what is loudest
            for (i, h) in parts.iter().enumerate() {
                let near = |(color, level): (Rgb, f64)| level > 0.3 && EFFECTS[n].hues[i].iter().zip(color).all(|(a, b)| a.abs_diff(b) < 30);
                for lamp in 0..9 {
                    assert!(near(h.lamp(n, Lamps::Strongest, lamp % 4, lamp)) && near(h.lamp(n, Lamps::Blend, lamp % 4, lamp)), "{n} {i}");
                }
                // shared out: three lamps at any place, or one at each, show every part; no lamp shows another one's
                let share = |place: usize, lamp: usize| h.lamp(n, Lamps::Share, place, lamp);
                assert!((0..4).all(|place| (0..3).filter(|l| share(place, *l).1 > 0.3).count() >= 1) && (0..4).any(|place| near(share(place, 0))), "{n} {i}");
                assert!((0..4).flat_map(|p| (0..3).map(move |l| (p, l))).all(|(p, l)| share(p, l).1 < 0.15 || near(share(p, l))), "{n} {i}");
                // the bass on every other lamp, and on left or right alone; the rest on all of them
                let ball = |place: usize, lamp: usize| h.lamp(n, Lamps::Pingpong, place, lamp).1 > 0.15;
                // round the room it is at one place at a time
                assert_eq!((0..4).filter(|place| h.lamp(n, Lamps::Round, *place, 3).1 > 0.15).count(), if i == 0 { 1 } else { 4 });
                let (left, right) = (ball(0, 0), ball(1, 0));
                assert!(if i == 0 { left != right && ball(0, 1) != left && ball(0, 2) == left } else { left && right && ball(2, 5) }, "{n} {i}");
            }
            assert!(hall(0..0, false).lamp(n, Lamps::Strongest, 0, 0).1 < 0.15);
        }
    }

    /// A full song: the mids never go below 0.6, and still their notes show; a tone that only stays is a faint light.
    #[test]
    fn the_mids_of_a_full_song_still_move() {
        let run = |mids: fn(f64) -> f64| {
            let (mut hall, mut low, mut high) = (Hall::default(), 1.0f64, 0.0f64);
            for i in 0..400 {
                let t = i as f64 * 0.05;
                let mut levels = Levels::default();
                levels.bands = std::array::from_fn(|b| if (2..6).contains(&b) { mids(t) } else { 0.0 });
                hall.hear(t, Some(&levels), false);
                if t > 10.0 {
                    (low, high) = (low.min(hall.mids), high.max(hall.mids));
                }
            }
            (low, high)
        };
        let (low, high) = run(|t| 0.6 + 0.35 * (-(t % 0.5) * 6.0).exp());
        assert!(low < 0.45 && high > 0.8, "{low} {high}");
        let (low, high) = run(|_| 0.9);
        assert!(low > 0.05 && high < 0.45, "{low} {high}");
    }

    #[test]
    fn what_turns_over_does_so_less_than_three_times_a_second() {
        // 200 beats a minute, as 20 frames a second show them
        let (mut hall, mut turns) = (Hall::default(), vec![]);
        for i in 0..400 {
            let mut levels = Levels::default();
            levels.bands[0] = if i % 6 == 0 { 1.0 } else { 0.0 };
            let before = hall.turned.n;
            hall.hear(i as f64 * 0.05, Some(&levels), false);
            if hall.turned.n != before {
                turns.push(i as f64 * 0.05);
            }
        }
        assert!(hall.count > 60 && turns.len() > 25 && turns.windows(2).all(|t| t[1] - t[0] > 1.0 / 3.0), "{} {}", hall.count, turns.len());
    }

    #[test]
    fn a_strip_of_one_light_or_two_shows_all_three() {
        let zone = |n: usize, device: usize| (0..n).map(move |i| Led { x: i as f64 / (n.max(2) - 1) as f64, y: 0.5, device });
        // one device with strips of 1, 2, 1, 8 and 2 lights, and another one with a single light
        let leds = Leds::new(zone(1, 0).chain(zone(2, 0)).chain(zone(1, 0)).chain(zone(8, 0)).chain(zone(2, 0)).chain(zone(1, 1)).collect());
        assert_eq!(leds.runs().iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2, 2, 1, 8, 8, 8, 8, 8, 8, 8, 8, 2, 2, 1]);
        for part in [0..2, 2..6, 6..8] {
            let (on, off) = (hall(part.clone(), false), hall(0..0, false));
            for n in 0..EFFECTS.len() {
                let sum = |h: &Hall, i: usize| h.lights(n, &leds)[i][..3].iter().map(|v| u32::from(*v)).sum::<u32>();
                assert!([0, 1, 2, 3, 12, 13, 14].iter().all(|i| sum(&on, *i) > sum(&off, *i) + 60), "{n} {part:?}");
            }
        }
    }

    /// Whatever somebody has: iCUE says where each light really is, and a mouse has from one to five zones.
    #[test]
    fn every_device_shows_all_three_in_every_effect() {
        let at = |p: &[(f64, f64)]| p.iter().map(|&(x, y)| Led { x, y, device: 0 }).collect::<Vec<_>>();
        let ring = |n: usize| (0..n).map(|i| (i as f64 / n as f64 * 2.0 * PI).sin_cos()).map(|(y, x)| Led { x: 0.5 + 0.5 * x, y: 0.5 + 0.5 * y, device: 0 }).collect::<Vec<_>>();
        let mice = [vec![(0.0, 0.0)], vec![(0.5, 0.0), (0.5, 1.0)], vec![(0.5, 0.0), (0.4, 0.35), (0.5, 1.0)], vec![(0.5, 0.0), (0.5, 0.2), (0.0, 0.5), (1.0, 0.5), (0.5, 1.0)], vec![(0.0, 0.5), (0.5, 0.5), (1.0, 0.5)]];
        let memory = (0..10).map(|i| Led { x: 0.0, y: f64::from(i) / 9.0, device: 0 }).collect();
        let strip = (0..8).map(|i| Led { x: f64::from(i) / 7.0, y: 0.5, device: 0 }).collect();
        let corners = at(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        let mat = at(&[(0.0, 0.1), (0.0, 0.5), (0.0, 0.9), (0.2, 1.0), (0.5, 1.0), (0.8, 1.0), (1.0, 0.9), (1.0, 0.5), (1.0, 0.1)]);
        let devices = mice.iter().map(|m| Leds::new(at(m)).with_mice(vec![0])).chain([memory, strip, corners, mat, ring(4), ring(8), ring(34)].into_iter().map(Leds::new));
        // and some that nobody thought of
        let mut dice = 7_u32;
        let mut roll = move || {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(dice >> 16) / 65535.0
        };
        let scattered: Vec<_> = (3..30).map(|n| Leds::new((0..n).map(|_| Led { x: roll(), y: roll(), device: 0 }).collect())).collect();
        let devices: Vec<_> = devices.chain(scattered).collect();
        let sizes: Vec<_> = devices.iter().map(|leds| leds.runs().len()).collect();
        for (which, leds) in devices.iter().enumerate() {
            for part in [0..2, 2..6, 6..8] {
                // several beats: what glints is at another place each time
                let (mut on, mut off) = (Hall::default(), Hall::default());
                let mut missed = [0; EFFECTS.len()];
                for i in 0..=90 {
                    let mut levels = Levels::default();
                    part.clone().for_each(|band| levels.bands[band] = if i % 10 == 0 { 1.0 } else { 0.0 });
                    on.hear(i as f64 * 0.05, Some(&levels), false);
                    off.hear(i as f64 * 0.05, None, false);
                    if i < 50 || i % 10 != 1 {
                        continue;
                    }
                    for (n, missed) in missed.iter_mut().enumerate() {
                        let sums = |h: &Hall| h.lights(n, leds).iter().map(|c| c[..3].iter().map(|v| u32::from(*v)).sum::<u32>()).collect::<Vec<_>>();
                        *missed += u32::from(!sums(&on).iter().zip(sums(&off)).any(|(a, b)| *a > b + 50));
                    }
                }
                // the sparks of a longer strip fall by chance: now and then none does
                let most = u32::from(sizes[which] >= 12);
                let bad: Vec<_> = (0..EFFECTS.len()).filter(|&n| missed[n] > most).map(|n| EFFECTS[n].slug).collect();
                assert!(bad.is_empty(), "device {which} of {} lights, {part:?}: {bad:?}", sizes[which]);
            }
        }
    }

    #[test]
    fn names_are_read_and_each_place_has_five() {
        assert_eq!((Signature::read("spiral"), Signature::read("Equalizer"), Signature::read("nothing")), (Some(Signature::new(0)), Some(Signature::EQUALIZER), None));
        assert!(LAMP_WAYS.iter().zip([Lamps::Strongest, Lamps::Share, Lamps::Pingpong, Lamps::Blend, Lamps::Round, Lamps::Equalizer]).all(|(w, lamps)| Lamps::read(w.0) == Some(lamps)) && Lamps::read("other").is_none());
        assert_eq!((CHOICES[8][4].0, CHOICES[8][5].0, Signature::new(44).effect(), Signature::new(45).effect()), ("propeller", "equalizer", Some(44), None));
        for (i, effect) in EFFECTS.iter().enumerate() {
            assert!(EFFECTS[i + 1..].iter().all(|e| e.slug != effect.slug) && effect.name.iter().all(|n| n.chars().count() <= 20));
        }
    }

    /// How fast the whole keyboard changes, at 128 beats a minute: no flashes with `calm`.
    #[test]
    fn without_flashes_the_light_moves_slowly() {
        let leds = keyboard();
        for n in 0..EFFECTS.len() {
            let jump = |calm: bool| {
                let (mut hall, mut last, mut most) = (Hall::default(), None::<f64>, vec![]);
                for i in 0..200 {
                    let at = (i as f64 * 0.05 / 0.47).fract();
                    let mut levels = Levels::default();
                    levels.bands = std::array::from_fn(|b| if b < 2 { (1.0 - at * 2.5).max(0.0) } else { 0.5 });
                    hall.hear(i as f64 * 0.05, Some(&levels), calm);
                    let light = hall.lights(n, &leds).iter().map(|c| c[..3].iter().map(|v| f64::from(*v)).sum::<f64>()).sum::<f64>() / 396.0;
                    if i > 40 {
                        most.push(last.map_or(0.0, |l: f64| (light - l).abs()));
                    }
                    last = Some(light);
                }
                most
            };
            // hardly ever a step that is seen as one: now and then a row of bars goes down together
            let steps = jump(true).into_iter().filter(|j| *j > 20.0).count();
            assert!(steps <= 2, "{}: {steps}", EFFECTS[n].slug);
        }
    }
}
