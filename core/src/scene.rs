//! Pictures for the keyboard, one for the theme of each station. All of what is heard draws them: the eight bands and
//! the last seconds of each, so that a bass starts somewhere and travels over the keys.
use std::f64::consts::PI;

use crate::effects::{Led, Rgb, whole};
use crate::sound::{BANDS, Levels};
use crate::tune::Tune;

/// What a station's keyboard shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    /// Candy paint with a golden trim, on springs that the bass lets jump.
    Lowrider,
    /// It runs down from the top, thick and slow.
    Honey,
    /// A wall of flames, each part of the sound with its own.
    Fire,
    /// A low sun and its way over the water.
    Swamp,
    /// Six rows, six strings.
    Strings,
    /// Three beams over a stage.
    Beams,
    /// It beats, and each beat runs out over the keys.
    Heart,
    /// Petals of coloured glass that turn.
    Glass,
    /// Rings of light that come nearer.
    Tunnel,
    /// The stripes of a circus tent, turning.
    Tent,
    /// Three ribbons that wind around each other.
    Ribbons,
    /// Three rows of waves under an evening sky.
    Sea,
    /// Woven stripes with a bend.
    Kente,
    /// Green, yellow, red, and every sound comes back.
    Dub,
    /// Lit where the players sit: violins on the left, the double basses on the right.
    Orchestra,
    /// The shape of a voice, from one who talks to the other.
    Call,
    /// Towers of neon at night, one for each part of the sound.
    Skyline,
    /// One line that goes up and down with the melody, and runs to the right.
    Solo,
    /// Painted panels that pass by, like the buses of Haiti.
    TapTap,
    /// A microphone, and the voice that leaves it.
    Mic,
    /// Palms before a low sun, pink and turquoise.
    Dusk,
    /// Its eyes burn with the drums.
    Skull,
    /// Trails of glow sticks in the dark.
    Sticks,
    /// Two halves that knock together.
    Coconuts,
    /// A glass that the music fills, before the flag of the USA.
    Beer,
    /// It stands still, and its stones burn with the voice.
    Crown,
    /// A heart, a ring and a knife, one after the other.
    Three,
    /// An old film runs by.
    Film,
    /// Three figures, each in the light in turn.
    Suspects,
    /// The doors of a shelter, that are shut when the episode is over.
    Shelter,
}

impl Scene {
    /// Goes with a voice, and not with all of the music.
    pub fn talks(self) -> bool {
        matches!(self, Self::Call | Self::Mic | Self::Crown | Self::Three | Self::Film | Self::Suspects | Self::Shelter)
    }
}

type Color = [f64; 3];

const HISTORY: usize = 240;
/// Steps of the history per second.
const STEPS: f64 = 60.0;
/// The doors are this far open at the start, and shut for so many seconds at the end.
const OPEN: f64 = 8.6;
const SHUT: f64 = 10.0;
/// The middle of the letters, on a keyboard that is 22 keys wide.
const MIDDLE: f64 = 7.6;

fn unit(k: f64) -> f64 {
    k.clamp(0.0, 1.0)
}

fn mix(a: Color, b: Color, k: f64) -> Color {
    let k = unit(k);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

fn times(a: Color, k: f64) -> Color {
    a.map(|v| v * k)
}

/// `b` as light on top of `a`.
fn lit(a: Color, b: Color, k: f64) -> Color {
    std::array::from_fn(|i| 255.0 - (255.0 - a[i]) * (1.0 - unit(b[i] * k / 255.0)))
}

fn smooth(from: f64, to: f64, v: f64) -> f64 {
    let v = unit((v - from) / (to - from));
    v * v * (3.0 - 2.0 * v)
}

/// A soft hill around 0.
fn hill(v: f64, width: f64) -> f64 {
    (-(v / width).powi(2)).exp()
}

fn ramp<const N: usize>(colors: [Color; N], k: f64) -> Color {
    let k = unit(k) * (N - 1) as f64;
    let i = (k as usize).min(N - 2);
    mix(colors[i], colors[i + 1], k - i as f64)
}

fn chance(x: f64, y: f64) -> f64 {
    let v = (x * 127.1 + y * 311.7).sin() * 43758.5;
    v - v.floor()
}

/// Soft clouds, 0 to 1.
fn cloud(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (smooth(0.0, 1.0, x - i), smooth(0.0, 1.0, y - j));
    let row = |j: f64| chance(i, j) * (1.0 - u) + chance(i + 1.0, j) * u;
    row(j) * (1.0 - v) + row(j + 1.0) * v
}

/// What the scenes go by. It moves on once a frame, whatever is shown.
#[derive(Clone, Debug)]
pub struct Stage {
    at: Option<f64>,
    /// The clock of the pictures, and how far it is ahead of the real one: they can go at a pace of their own.
    t: f64,
    ahead: f64,
    /// Time that runs faster while it is loud.
    pace: f64,
    now: [f64; BANDS],
    /// What is usual for each band right now. What stands out of it counts most, or dense music would light all.
    usual: [f64; BANDS],
    past: Vec<[f64; BANDS]>,
    /// Where the newest of it is.
    head: usize,
    due: f64,
    low: f64,
    mid: f64,
    high: f64,
    /// How loud it has been for a while.
    slow: f64,
    /// Height and speed of the trim, left and right.
    springs: [(f64, f64); 2],
    turn: (f64, f64),
    /// How far the honey is down.
    honey: [f64; 24],
    /// Who talks, and since when nobody does.
    other: bool,
    hush: f64,
    /// When what plays is over, and how long it is, both in seconds.
    ends: Option<(f64, f64)>,
    /// How far the doors are open, in keys to each side, and how much of the alarm is on.
    doors: (f64, f64),
}

impl Default for Stage {
    fn default() -> Self {
        Self { at: None, t: 0.0, ahead: 0.0, pace: 0.0, now: [0.0; BANDS], usual: [0.0; BANDS], past: vec![[0.0; BANDS]; HISTORY], head: 0, due: 0.0, low: 0.0, mid: 0.0, high: 0.0, slow: 0.0, springs: [(2.9, 0.0); 2], turn: (0.0, 0.0), honey: [2.0; 24], other: false, hush: 0.0, ends: None, doors: (OPEN, 0.0) }
    }
}

/// Without a sound to follow: a calm rhythm, so that the picture lives.
fn clock(t: f64) -> [f64; BANDS] {
    let beat = (t * 1.6).rem_euclid(1.0);
    let note = |i: f64| 0.15 + 0.5 * (t * (0.9 + i * 0.23) + i * 1.7).sin().max(0.0).powi(2);
    [0.7 * (-beat * 4.0).exp(), 0.6 * (-beat * 3.0).exp(), note(0.0), note(1.0), note(2.0), note(3.0), 0.25 * (-(t * 3.2).rem_euclid(1.0) * 4.0).exp(), 0.3 * (-(t * 3.2 + 0.5).rem_euclid(1.0) * 5.0).exp()]
}

impl Stage {
    /// Once a frame, before `hear`: how much is left of what plays, in whole seconds, and how long it is. -1: unknown.
    pub fn plays(&mut self, now: f64, left: i64, length: i64) {
        let (left, length) = (left as f64, length as f64);
        // between two readings the clock goes on; it is only put right when it is off by more than a second
        self.ends = (left >= 0.0 && length > 2.0 * SHUT).then(|| (self.ends.map_or(now + left, |e| e.0.clamp(now + left - 1.0, now + left + 1.0)), length));
    }

    /// The clock of the pictures.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// How much of the song or episode has played, 0 to 1. None for what is short, and where the game does not say.
    pub fn progress(&self, now: f64) -> Option<f64> {
        self.ends.filter(|e| e.1 >= 60.0).map(|(end, length)| unit(1.0 - (end - now) / length))
    }

    /// Where the doors want to be, and the alarm.
    fn doors_at(&self, now: f64) -> (f64, f64) {
        if let Some((end, length)) = self.ends {
            let left = end - now;
            return (OPEN * unit((left - SHUT) / (length - SHUT)), smooth(SHUT, SHUT - 1.5, left));
        }
        // nobody says when it is over: once a minute
        let part = (now / 60.0).rem_euclid(1.0);
        (if part < 0.9 { OPEN * (1.0 - part / 0.9) } else { OPEN * smooth(0.985, 1.0, part) }, smooth(0.9, 0.92, part) * smooth(1.0, 0.985, part))
    }

    /// Once a frame. `live`: how far what is heard leads, 0 to 1.
    pub fn hear(&mut self, now: f64, levels: Option<&Levels>, live: f64, tune: &Tune) {
        let dt = self.at.map_or(0.0, |at| (now - at).clamp(0.0, 0.2));
        let (react, quick) = (tune.react / 100.0, tune.pace / 100.0);
        self.ahead += self.at.map_or(0.0, |at| (now - at).max(0.0)) * (quick - 1.0);
        (self.at, self.t) = (Some(now), now + self.ahead);
        // softer at both ends below what is usual
        let (rise, fall) = (0.02 / react.min(1.0).powi(2), 0.12 / react);
        let (heard, own) = (levels.map_or([0.0; BANDS], |l| l.bands), clock(self.t));
        let before = self.now;
        for (i, v) in self.now.iter_mut().enumerate() {
            self.usual[i] += (heard[i] - self.usual[i]) * (1.0 - (-dt / 1.5).exp());
            let stands_out = unit(heard[i] * 0.55 + (heard[i] - self.usual[i]) * 1.3);
            let to = unit(own[i] + (stands_out - own[i]) * live);
            *v += (to - *v) * (1.0 - (-dt / if to > *v { rise } else { fall }).exp());
        }
        // the past is kept in even steps, however many frames there are
        self.due += dt * STEPS;
        let steps = self.due.floor();
        self.due -= steps;
        for n in 1..=steps as usize {
            self.head = (self.head + 1) % HISTORY;
            self.past[self.head] = std::array::from_fn(|i| before[i] + (self.now[i] - before[i]) * n as f64 / steps);
        }
        self.low = self.now[0].max(self.now[1]);
        self.mid = unit(self.now[2..6].iter().sum::<f64>() / 4.0 * 1.35);
        self.high = (self.now[6] + self.now[7]) / 2.0;
        let loud = unit(0.4 * self.low + 0.45 * self.mid + 0.25 * self.high);
        self.slow += (loud - self.slow) * (1.0 - (-dt * react / 0.5).exp());
        self.pace += dt * quick * (0.55 + 1.6 * loud);
        // the bass pushes one side more than the other, in turns; in short steps, or the springs would run away
        let push = if (now * 0.9).floor().rem_euclid(2.0) == 1.0 { [70.0, 22.0] } else { [22.0, 70.0] };
        let short = dt / 12.0;
        for _ in 0..12 {
            for ((place, speed), push) in self.springs.iter_mut().zip(push) {
                *speed += ((2.9 - *place) * 70.0 - *speed * 6.0 - push * self.low * self.low) * short;
                *place = (*place + *speed * short).max(-0.2);
            }
        }
        self.turn.1 += (0.35 + self.low * self.low * 4.2 - self.turn.1) * (1.0 - (-dt / 0.12).exp());
        self.turn.0 = (self.turn.0 + self.turn.1 * dt * quick).rem_euclid(2.0 * PI);
        let old = self.honey;
        for i in 0..old.len() {
            let to = 1.5 + 2.2 * cloud(i as f64 * 0.42 + self.pace * 0.16, 7.0) + 1.7 * self.heard(i as f64 / 23.0 * 7.0, 0.05) + 0.8 * self.low;
            let beside = (old[i.saturating_sub(1)] + old[(i + 1).min(23)]) / 2.0;
            self.honey[i] += (to - old[i]) * (1.0 - (-dt / if to > old[i] { 0.16 } else { 0.55 }).exp()) + (beside - old[i]) * (dt * 7.0).min(1.0);
        }
        // the doors never jump, also when another episode begins
        let (open, alarm) = self.doors_at(now);
        self.doors = (self.doors.0 + (open - self.doors.0).clamp(-9.0 * dt, 9.0 * dt), alarm);
        // nobody can hear who it is: after a pause it is the other one
        if self.mid < 0.09 {
            self.hush += dt;
        } else {
            self.other ^= self.hush > 0.28;
            self.hush = 0.0;
        }
    }

    /// A band (0 to 7, and all between) as it was so many seconds ago.
    fn heard(&self, band: f64, ago: f64) -> f64 {
        let back = (ago.max(0.0) * STEPS).min((HISTORY - 2) as f64);
        let band = band.clamp(0.0, 7.0);
        let low = (band as usize).min(BANDS - 2);
        let at = |n: usize| {
            let then = &self.past[(self.head + HISTORY - n) % HISTORY];
            then[low] + (then[low + 1] - then[low]) * (band - low as f64)
        };
        let (n, k) = (back as usize, back.fract());
        at(n) + (at(n + 1) - at(n)) * k
    }

    fn lows(&self, ago: f64) -> f64 {
        self.heard(0.0, ago).max(self.heard(1.0, ago))
    }

    fn mids(&self, ago: f64) -> f64 {
        (2..6).map(|b| self.heard(f64::from(b), ago)).sum::<f64>() / 4.0 * 1.35
    }

    fn highs(&self, ago: f64) -> f64 {
        (self.heard(6.0, ago) + self.heard(7.0, ago)) / 2.0
    }

    /// Somebody who talks.
    fn voice(&self) -> f64 {
        self.mids(0.0).max(self.heard(3.0, 0.0)).max(0.0)
    }

    /// How high the melody is, in bands: the middle of what is heard above the bass.
    fn pitch(&self, ago: f64) -> f64 {
        let (sum, all) = (1..8).fold((0.0, 0.02), |(sum, all), b| {
            let v = self.heard(f64::from(b), ago).powi(2);
            (sum + v * f64::from(b), all + v)
        });
        sum / all
    }

    /// The colour of a key.
    pub fn color(&self, scene: Scene, led: &Led) -> Rgb {
        // the first column of a keyboard's lights is left of its keys
        let (x, y) = (led.x * 22.6 - 0.6, led.y * 5.0);
        // two strong colours side by side must not blend into a third one
        let sharp = matches!(scene, Scene::Tunnel | Scene::Tent | Scene::Kente | Scene::Skyline | Scene::TapTap | Scene::Skull | Scene::Sticks | Scene::Crown | Scene::Three | Scene::Film | Scene::Suspects | Scene::Shelter);
        let color = if sharp {
            self.point(scene, x, y, y.round())
        } else {
            let mut sum = [0.0; 3];
            for (dx, dy) in [(-0.25, -0.22), (0.25, -0.22), (-0.25, 0.22), (0.25, 0.22)] {
                let c = self.point(scene, x + dx, y + dy, y.round());
                (0..3).for_each(|i| sum[i] += c[i] / 4.0);
            }
            sum
        };
        color.map(whole)
    }

    fn point(&self, scene: Scene, x: f64, y: f64, row: f64) -> Color {
        let (t, pace, low, mid, high, slow) = (self.t, self.pace, self.low, self.mid, self.high, self.slow);
        const WHITE: Color = [255.0, 255.0, 255.0];
        match scene {
            Scene::Lowrider => {
                let [(left, _), (right, _)] = self.springs;
                let below = y - (left + (right - left) * x / 22.0);
                let gloss = hill((x + y * 1.6 - pace * 5.0).rem_euclid(26.0) - 13.0, 3.2);
                let body = if below > 0.0 {
                    lit(ramp([[168.0, 0.0, 255.0], [104.0, 0.0, 214.0], [66.0, 0.0, 160.0]], below / 4.0), [255.0, 120.0, 255.0], gloss * (0.3 + 0.6 * mid))
                } else {
                    ramp([[88.0, 12.0, 150.0], [40.0, 8.0, 96.0]], -below / 3.5)
                };
                mix(body, ramp([[232.0, 128.0, 0.0], [255.0, 186.0, 20.0], [255.0, 236.0, 150.0]], 0.35 + 0.65 * high.max(gloss)), smooth(0.85, 0.4, below.abs()))
            }
            Scene::Honey => {
                let place = x.clamp(0.0, 22.99);
                let i = place as usize;
                let inside = self.honey[i] + (self.honey[i + 1] - self.honey[i]) * place.fract() - y;
                let gloss = cloud(x * 0.22 - pace * 0.35, y * 0.5 + pace * 0.1);
                let honey = ramp([[255.0, 214.0, 96.0], [255.0, 164.0, 10.0], [214.0, 104.0, 0.0]], inside / 4.5 + 0.25 - 0.5 * gloss * (0.4 + mid));
                mix(ramp([[74.0, 28.0, 4.0], [108.0, 44.0, 4.0]], mid), lit(honey, [255.0, 240.0, 180.0], hill(inside - 0.45, 0.5) * (0.35 + 0.4 * high)), smooth(-0.55, 0.35, inside))
            }
            Scene::Fire => {
                let up = 5.4 - y;
                let flicker = (cloud(x * 0.34, y * 0.5 + t * 2.9) - 0.5) * 2.0;
                let part = self.heard((spread(x) + flicker).abs() / 11.0 * 7.0, up * 0.05);
                let height = 2.3 + 5.2 * part * (0.7 + 0.3 * slow);
                ramp([[112.0, 8.0, 0.0], [186.0, 20.0, 0.0], [246.0, 56.0, 0.0], [255.0, 136.0, 0.0], [255.0, 214.0, 74.0], [255.0, 246.0, 200.0]], (1.08 - up / height + flicker * 0.26) * 0.86 + 0.06 * slow)
            }
            Scene::Swamp => {
                const SHORE: f64 = 2.8;
                let off = x - MIDDLE;
                if y < SHORE {
                    let far = (off / 1.75).hypot((y - SHORE) * 1.25);
                    let sky = lit(ramp([[112.0, 22.0, 112.0], [222.0, 52.0, 66.0], [255.0, 116.0, 36.0]], y / SHORE), [255.0, 160.0, 60.0], hill(far, 3.4 + 2.0 * low) * 0.6);
                    return mix(sky, [255.0, 224.0, 120.0], smooth(2.1 + 0.7 * slow + 1.1 * low, 1.3, far));
                }
                let deep = y - SHORE;
                let wave = 0.5 + 0.5 * (deep * 3.4 - t * 2.4 + (x * 0.45 + t).sin() * 1.1).sin();
                let ago = off.abs() * 0.05 + deep * 0.04;
                let ripple = self.mids(ago) + 1.1 * self.highs(ago) + 0.4 * self.lows(ago);
                lit(ramp([[142.0, 44.0, 96.0], [58.0, 26.0, 112.0]], deep / 2.4), [255.0, 158.0, 44.0], unit(hill(off, 1.5 + deep * 1.1 + 2.6 * mid) * (0.5 + 0.5 * wave) + ripple * wave * 0.75))
            }
            Scene::Strings => {
                let string = 5.0 - row; // the lowest at the bottom
                let ago = (x - 13.0).abs() * 0.03;
                let sound = self.heard(string * 1.4, ago) * (1.0 - ago * 0.4);
                let shape = 0.62 + 0.38 * (x / 22.0 * PI * (1.5 + string * 0.4) + t * (1.1 + string * 0.12)).sin().abs();
                ramp([[10.0, 30.0, 132.0], [18.0, 62.0, 214.0], [214.0, 110.0, 60.0], [255.0, 152.0, 36.0], [255.0, 228.0, 160.0]], 0.1 + 0.14 * slow + 1.02 * sound * shape)
            }
            Scene::Beams => {
                let q = y - 2.5;
                let beam = |speed: f64, start: f64, lean: f64, width: f64| hill(x - 9.0 - 8.0 * (pace * speed + start).sin() + q * lean, width);
                let stage = times(ramp([[196.0, 10.0, 128.0], [120.0, 22.0, 186.0], [14.0, 80.0, 200.0]], 0.5 + 0.5 * (x * 0.13 - pace * 0.5).sin()), 0.5 + 0.3 * slow);
                let one = mix(stage, [255.0, 46.0, 172.0], beam(0.9, 0.0, -1.4, 2.3) * (0.45 + 0.7 * low));
                let two = mix(one, [0.0, 226.0, 255.0], beam(0.75, 2.2, 1.4, 2.3) * (0.45 + 0.7 * mid));
                mix(two, [255.0, 250.0, 255.0], beam(0.55, 4.0, -0.4, 1.5) * (0.3 + 0.85 * high))
            }
            Scene::Heart => {
                let size = 1.0 + 0.14 * low;
                let (u, v) = ((x - MIDDLE) / (4.3 * size), (3.05 - y) / (2.35 * size));
                let far = u.hypot(v - 0.62 * u.abs().sqrt()); // 1 on its edge
                let around = times(ramp([[92.0, 34.0, 184.0], [146.0, 46.0, 200.0], [190.0, 48.0, 160.0]], 0.5 + 0.5 * (x * 0.2 + y * 0.35 - pace * 0.6).sin() * (0.4 + 0.6 * mid)), 0.6 + 0.34 * mid);
                let wave = if far > 1.0 { self.lows((far - 0.95) * 0.36).powf(1.5) * (-(far - 1.0) * 0.4).exp() * 0.9 } else { 0.0 };
                mix(mix(around, [255.0, 70.0, 150.0], wave), ramp([[255.0, 140.0, 176.0], [255.0, 22.0, 84.0], [226.0, 0.0, 62.0]], far - 0.5 * high), smooth(1.12, 0.88, far) * (0.88 + 0.12 * low))
            }
            Scene::Glass => {
                const PANES: [Color; 5] = [[255.0, 24.0, 60.0], [255.0, 176.0, 0.0], [0.0, 190.0, 120.0], [0.0, 96.0, 255.0], [150.0, 20.0, 230.0]];
                let (u, v) = ((x - MIDDLE) / 1.75, (y - 2.5) * 1.25);
                let far = u.hypot(v);
                let petal = ((v.atan2(u) / (2.0 * PI) * 6.0 + pace * 0.12).rem_euclid(1.0) - 0.5).abs() * 2.0;
                let place = far * 0.42 - pace * 0.3 + petal * 0.75;
                let pane = |n: f64| PANES[n.rem_euclid(5.0) as usize % 5];
                times(mix(pane(place.floor()), pane(place.floor() + 1.0), smooth(0.78, 1.0, place - place.floor())), 0.46 + 0.18 * slow + 0.5 * self.heard(far * 0.75, far * 0.05))
            }
            Scene::Tunnel => {
                let far = ((x - MIDDLE).abs() / 9.6).max((y - 2.5).abs() / 3.1);
                if (far * 1.75 - pace * 0.62).rem_euclid(1.0) < 0.5 {
                    let bass = self.lows(far * 0.42);
                    times(mix([206.0, 240.0, 0.0], [250.0, 255.0, 150.0], bass * 0.6), 0.7 + 0.3 * bass)
                } else {
                    times([255.0, 0.0, 170.0], 0.5 + 0.5 * self.mids(far * 0.42))
                }
            }
            Scene::Tent => {
                let far = ((x - MIDDLE) / 11.0).hypot((y - 2.5) / 3.0);
                let white = (((y - 2.5) * 1.75).atan2(x - MIDDLE) * 4.0 + self.turn.0).sin() > 0.0;
                let stripe = if white { times([255.0, 248.0, 238.0], 0.7 + 0.3 * mid) } else { times([255.0, 0.0, 12.0], 0.58 + 0.42 * low) };
                mix(times(stripe, 0.82 + 0.2 * self.heard(far * 7.0, far * 0.12)), [255.0, 190.0, 60.0], smooth(0.3 + 0.1 * low + 0.25 * high, 0.12, far) * 0.95)
            }
            Scene::Ribbons => {
                let mut ribbons = [(0.8, low, [0.0, 124.0, 255.0]), (0.95, mid, [0.0, 214.0, 96.0]), (1.1, high * 1.15, [255.0, 178.0, 16.0])].map(|(speed, sound, color): (f64, f64, Color)| (speed, unit(sound), color, 0.0));
                for (i, ribbon) in ribbons.iter_mut().enumerate() {
                    ribbon.3 = x * 0.27 + pace * ribbon.0 + i as f64 * 2.09;
                }
                ribbons.sort_by(|a, b| a.3.cos().total_cmp(&b.3.cos())); // the nearest last
                ribbons.iter().fold([44.0, 14.0, 120.0], |below, &(_, sound, color, phase)| {
                    let off = (y - 2.5 - 2.0 * phase.sin()).abs();
                    mix(below, mix(times(color, 0.7 + 0.3 * sound), WHITE, 0.3 * sound * hill(off, 0.35)), smooth(1.55 + 0.4 * sound, 0.75, off))
                })
            }
            Scene::Sea => {
                let sky = times(ramp([[255.0, 64.0, 60.0], [255.0, 120.0, 60.0], [255.0, 190.0, 96.0]], y / 2.6), 0.62 + 0.38 * mid);
                [(1.55, 0.26, 0.8, mid, [0.0, 196.0, 186.0]), (2.75, 0.33, -1.1, low, [0.0, 146.0, 176.0]), (4.05, 0.42, 1.45, high, [0.0, 84.0, 140.0])].iter().fold(sky, |behind, &(level, length, speed, sound, color)| {
                    let below = y - (level - (0.3 + 1.15 * sound) * (x * length + pace * speed).sin() - 0.35 * low);
                    mix(behind, mix(color, [236.0, 255.0, 250.0], hill(below - 0.2, 0.42) * (0.35 + 0.6 * high)), smooth(-0.3, 0.3, below))
                })
            }
            Scene::Kente => {
                const THREADS: [Color; 4] = [[255.0, 92.0, 0.0], [92.0, 12.0, 214.0], [255.0, 196.0, 0.0], [92.0, 12.0, 214.0]];
                let place = (x + (y - 2.5).abs() * 1.55) / 3.4 - pace * 0.32;
                let n = place.floor().rem_euclid(4.0) as usize % 4;
                times(THREADS[n], 0.55 + 0.5 * [low, mid, high.max(0.6 * mid), mid][n])
            }
            Scene::Dub => {
                let part = (2.0 - (row / 2.0).floor()).clamp(0.0, 2.0) as usize;
                let sound = |ago: f64| [self.lows(ago), self.mids(ago), self.highs(ago)][part];
                let ago = x.max(0.0) * 0.036;
                let echo = sound(ago).max(0.75 * sound(ago + 0.4) * smooth(3.0, 12.0, x)).max(0.55 * sound(ago + 0.8) * smooth(9.0, 20.0, x)) * (-ago * 0.4).exp();
                let color = [[0.0, 205.0, 56.0], [255.0, 200.0, 0.0], [246.0, 16.0, 14.0]][part];
                mix(times(color, 0.52 + 0.48 * echo), mix(color, [255.0, 255.0, 236.0], 0.6), echo.max(0.0).powf(1.6) * 0.85)
            }
            Scene::Orchestra => {
                let far = ((x - MIDDLE) / 2.3).hypot(6.2 - y); // from who conducts
                let sound = self.heard((1.0 - x / 22.0) * 7.0, far * 0.05).max(0.35 * self.heard(3.0, far * 0.05));
                let arc = 0.5 + 0.5 * (far * 1.5 - pace * 1.5).sin();
                ramp([[112.0, 8.0, 26.0], [168.0, 42.0, 18.0], [230.0, 138.0, 22.0], [255.0, 208.0, 100.0], [255.0, 246.0, 220.0]], 0.1 + 0.86 * sound * (0.62 + 0.38 * arc) + 0.16 * slow)
            }
            Scene::Call => {
                const HOST: Color = [0.0, 170.0, 255.0];
                const CALLER: Color = [255.0, 60.0, 160.0];
                let ago = if self.other { 22.0 - x } else { x }.max(0.0) * 0.034;
                let voice = self.mids(ago).max(self.heard(3.0, ago)).max(0.0).powf(1.5) * (-ago * 0.4).exp();
                let off = (y - 2.5).abs();
                mix(times(mix(HOST, CALLER, smooth(5.0, 15.0, x)), 0.46), mix(if self.other { CALLER } else { HOST }, WHITE, 0.35 + 0.5 * voice * hill(off, 1.4)), smooth(0.55, -0.35, off - 0.25 - 2.7 * voice))
            }
            Scene::Skyline => {
                let tower = (x.max(0.0) / 2.76).floor().min(7.0);
                let sound = self.now[[2, 0, 5, 1, 6, 3, 7, 4][tower as usize]];
                let top = 4.1 - chance(tower, 4.0) * 0.9 - 3.7 * sound;
                if y < top {
                    return lit(ramp([[52.0, 20.0, 150.0], [124.0, 22.0, 176.0], [240.0, 40.0, 140.0]], y / 5.0), [255.0, 80.0, 170.0], 0.5 * low * smooth(0.0, 5.0, y));
                }
                let neon = if tower as usize % 2 == 1 { [0.0, 196.0, 255.0] } else { [255.0, 30.0, 150.0] };
                mix(times(neon, 0.55 + 0.4 * sound), mix(neon, WHITE, 0.55), if y < top + 1.0 { 0.45 + 0.55 * sound } else { 0.0 })
            }
            Scene::Solo => {
                let ago = x.max(0.0) * 0.05;
                let line = 4.7 - 0.78 * (self.pitch(ago) + self.pitch(ago + 0.05) + self.pitch(ago + 0.1)) / 3.0;
                let bright = unit(0.3 + 0.8 * self.mids(ago) + 0.3 * self.highs(ago));
                let club = lit(ramp([[74.0, 10.0, 92.0], [126.0, 14.0, 72.0], [170.0, 30.0, 44.0]], y / 5.0), [255.0, 90.0, 30.0], 0.4 * low * smooth(2.0, 5.4, y));
                mix(club, ramp([[255.0, 140.0, 20.0], [255.0, 196.0, 70.0], [255.0, 242.0, 200.0]], bright), smooth(1.25, 0.35, (y - line).abs()) * (0.35 + 0.65 * bright))
            }
            Scene::TapTap => {
                const PANELS: [(Color, f64); 5] = [([0.0, 84.0, 255.0], 0.0), ([255.0, 34.0, 30.0], 3.0), ([255.0, 196.0, 0.0], 5.0), ([0.0, 196.0, 110.0], 2.0), ([255.0, 60.0, 160.0], 7.0)];
                if !(0.5..=4.5).contains(&y) {
                    let lamp = 0.5 + 0.5 * ((x - pace * 5.0) / 5.5 * 2.0 * PI).sin();
                    return mix(times([255.0, 140.0, 0.0], 0.62 + 0.3 * slow), [255.0, 240.0, 170.0], lamp * (0.35 + 0.65 * high));
                }
                let (color, band) = PANELS[((x + pace * 1.5) / 4.4).floor().rem_euclid(5.0) as usize % 5];
                let sound = self.heard(band, 0.0);
                mix(times(color, 0.62 + 0.38 * sound), WHITE, 0.3 * sound * sound)
            }
            Scene::Mic => {
                let voice = |ago: f64| self.mids(ago).max(self.heard(3.0, ago)).max(0.0);
                let u = (x - MIDDLE) / 1.75;
                let head = smooth(0.95, 0.6, u.hypot(((y - 1.7).abs() - 0.95).max(0.0)));
                let stand = (smooth(0.5, 0.25, u.abs()) * smooth(3.3, 3.7, y)).max(smooth(1.5, 1.2, u.abs()) * smooth(4.4, 4.7, y));
                let far = (u * 0.92).hypot((y - 2.0) * 1.02);
                let beside = smooth(0.35, 0.75, u.abs() / (far + 0.01)) * smooth(1.2, 1.7, far);
                let wave = voice((far - 1.4) * 0.12).powf(1.3) * (-(far - 1.4) * 0.09).exp() * beside;
                let studio = ramp([[84.0, 20.0, 150.0], [44.0, 20.0, 130.0]], far / 6.0);
                mix(mix(studio, ramp([[190.0, 50.0, 230.0], [255.0, 90.0, 190.0], [255.0, 210.0, 240.0]], wave), 0.15 + 0.85 * wave), ramp([[255.0, 140.0, 30.0], [255.0, 214.0, 110.0], [255.0, 252.0, 230.0]], 0.2 + 0.8 * voice(0.0)), head.max(stand * 0.75))
            }
            Scene::Dusk => {
                let sway = if row < 3.0 { 0.55 * (pace * 1.1).sin() * (0.35 + mid) } else { 0.0 };
                if pixel(&PALM, (x - sway + 0.4).floor(), row) == b'#' || pixel(&PALM, (x - 13.6 + sway).floor(), row) == b'#' {
                    return mix([56.0, 0.0, 120.0], [0.0, 214.0, 200.0], 0.12 + 0.6 * high + 0.2 * mid);
                }
                let (far, sun) = (((x - 10.6) / 1.75).hypot((y - 3.6) * 1.02), 2.0 + 0.55 * low);
                if far < sun {
                    return ramp([[255.0, 250.0, 200.0], [255.0, 206.0, 60.0]], far / 2.4);
                }
                lit(ramp([[0.0, 140.0, 200.0], [190.0, 50.0, 190.0], [255.0, 60.0, 140.0], [255.0, 140.0, 60.0]], y / 5.0), [255.0, 120.0, 150.0], 0.4 * hill(far - sun, 1.6) * (0.3 + mid))
            }
            Scene::Skull => {
                // by whole columns of lights, or one of them would be left out
                let column = column(x) - 3.0;
                match pixel(&SKULL, column, row) {
                    b'#' => times([238.0, 232.0, 214.0], 0.7 + 0.3 * mid),
                    b'T' => times([170.0, 150.0, 130.0], 0.7 + 0.3 * high),
                    b'O' => ramp([[150.0, 0.0, 0.0], [255.0, 30.0, 0.0], [255.0, 190.0, 60.0], [255.0, 250.0, 220.0]], 0.1 + 0.9 * low),
                    _ => {
                        let far = (x - MIDDLE).abs();
                        ramp([[104.0, 0.0, 14.0], [190.0, 0.0, 12.0], [255.0, 60.0, 20.0], [255.0, 190.0, 110.0]], 0.1 + 0.3 * mid + (0.75 * self.lows((far - 5.0) * 0.045).powi(2) + 0.45 * self.highs((far - 5.0) * 0.045)) * smooth(4.0, 6.0, far))
                    }
                }
            }
            Scene::Sticks => {
                let dark = ramp([[58.0, 16.0, 170.0], [90.0, 20.0, 170.0]], 0.5 + 0.5 * (x * 0.2 - pace * 0.4).sin());
                [(1.5, 2.3, 0.0, low, [110.0, 255.0, 20.0]), (1.15, 2.9, 2.1, mid, [255.0, 30.0, 160.0]), (1.8, 2.05, 4.2, high, [0.0, 240.0, 255.0])].iter().fold(dark, |below, &(across, up, start, sound, color)| {
                    let (mut trail, mut stick) = (0.0f64, 0.0f64);
                    for i in 0..10 {
                        let then = pace * 1.05 - f64::from(i) * 0.136;
                        let (u, v) = ((x - 11.0 - 9.6 * (then * across + start).sin()) / 1.7, y - 2.5 - 2.3 * (then * up + start * 1.3).sin());
                        let here = (-(u * u + v * v) / 1.1).exp() * (1.0 - f64::from(i) / 10.6);
                        trail = trail.max(here);
                        if i == 0 {
                            stick = here;
                        }
                    }
                    mix(below, mix(color, WHITE, 0.75 * stick * sound), smooth(0.12, 0.62, trail) * (0.8 + 0.2 * sound))
                })
            }
            Scene::Beer => {
                let flag = {
                    let (row, column) = (row.clamp(0.0, 5.0), column(x));
                    let wave = 0.86 + 0.14 * (t * 2.1 - x * 0.41 + y * 0.44).sin();
                    if row < 3.0 && column < 9.0 {
                        if (row + column).rem_euclid(2.0) == 1.0 { times([235.0, 235.0, 255.0], 0.55 + 0.45 * high) } else { times([14.0, 40.0, 215.0], wave) }
                    } else {
                        times(if row.rem_euclid(2.0) == 1.0 { [225.0, 225.0, 235.0] } else { [255.0, 14.0, 22.0] }, wave)
                    }
                };
                let slosh = 0.42 * (x * 0.45 - pace * 2.2).sin() * (0.35 + low) + 0.2 * (x * 0.95 + pace * 3.0).sin() * mid;
                let (below, foam) = (y - (5.2 - 4.2 * slow - 1.1 * low + slosh), 0.9 + 0.7 * low);
                if below < 0.0 {
                    return flag;
                }
                if below < foam {
                    return mix([255.0, 232.0, 176.0], [255.0, 255.0, 248.0], 0.5 + 0.5 * high);
                }
                let gleam = 0.5 + 0.5 * (x * 0.35 + pace * 0.8).sin();
                mix(ramp([[255.0, 214.0, 60.0], [255.0, 160.0, 0.0], [214.0, 100.0, 0.0]], (below - foam) / 4.2 + 0.3 - 0.4 * gleam * (0.3 + mid)), flag, 0.24)
            }
            Scene::Coconuts => {
                let apart = 3.4 + 1.425 * (1.0 - low);
                let off = (x - MIDDLE).abs();
                let far = ((off - apart) / 1.75).hypot(y - 2.5);
                if far < 1.35 {
                    return mix([214.0, 226.0, 232.0], WHITE, mid);
                }
                if far < 2.15 {
                    return mix([140.0, 66.0, 20.0], [214.0, 120.0, 50.0], high);
                }
                lit(ramp([[255.0, 50.0, 150.0], [190.0, 40.0, 200.0], [110.0, 30.0, 200.0]], off / 13.0 + 0.15 * (y - pace).sin()), [255.0, 220.0, 120.0], self.lows((off - 5.0).max(0.0) * 0.045) * 0.75 * smooth(4.0, 7.0, off))
            }
            Scene::Crown => {
                let (voice, column) = (smooth(0.08, 0.85, self.voice()), column(x) - 1.0);
                let gloss = hill((column + row * 0.8 - t * 2.2).rem_euclid(40.0) - 10.0, 1.5);
                let near = |stone: f64| (1.0 - (column - stone).hypot((row - 4.0) * 1.1) / 2.3).max(0.0);
                match pixel(&CROWN, column, row) {
                    b'R' => ramp([[96.0, 0.0, 22.0], [236.0, 0.0, 44.0], [255.0, 70.0, 100.0], [255.0, 226.0, 230.0]], 0.08 + 0.92 * voice),
                    b'G' => ramp([[0.0, 36.0, 110.0], [0.0, 110.0, 255.0], [60.0, 200.0, 255.0], [226.0, 250.0, 255.0]], 0.08 + 0.92 * voice),
                    b'W' => ramp([[96.0, 110.0, 150.0], [190.0, 214.0, 255.0], WHITE], 0.1 + 0.9 * voice),
                    b'o' => ramp([[150.0, 156.0, 190.0], WHITE], 0.25 + 0.75 * voice),
                    b'v' => [150.0, 0.0, 36.0],
                    b'b' => lit([164.0, 84.0, 0.0], [255.0, 190.0, 60.0], 0.35 * gloss + 0.35 * voice * near(8.5)),
                    b'#' => {
                        let glow = [1.5, 5.5, 8.5, 11.5, 15.5].into_iter().map(near).fold(0.0, f64::max);
                        lit(ramp([[206.0, 112.0, 0.0], [255.0, 176.0, 0.0], [255.0, 204.0, 40.0]], 0.3 + 0.14 * (4.0 - row)), [255.0, 246.0, 200.0], 0.55 * gloss + 0.5 * voice * glow)
                    }
                    _ => ramp([[92.0, 20.0, 176.0], [54.0, 16.0, 140.0]], y / 5.0),
                }
            }
            Scene::Three => {
                const BEHIND: [Color; 3] = [[118.0, 10.0, 92.0], [20.0, 40.0, 130.0], [110.0, 4.0, 22.0]];
                let (place, voice, column) = ((t / 4.0).rem_euclid(3.0), self.voice(), column(x));
                let (n, part) = (place as usize % 3, place.fract());
                let behind = times(mix(BEHIND[n], BEHIND[(n + 1) % 3], 0.5 * smooth(0.88, 1.0, part)), 1.05 + 0.35 * voice);
                let gloss = hill((column + row - t * 7.0).rem_euclid(30.0) - 8.0, 1.6);
                let what = match (n, pixel([&HEART, &RING, &KNIFE][n], column - 1.0, row)) {
                    (0, b'#') => lit(ramp([[224.0, 14.0, 100.0], [255.0, 60.0, 150.0], [255.0, 190.0, 224.0]], 0.15 + 0.75 * voice), [255.0, 240.0, 250.0], 0.6 * gloss),
                    (1, b'd') => lit(ramp([[80.0, 190.0, 250.0], [190.0, 240.0, 255.0], WHITE], 0.15 + 0.8 * voice), WHITE, gloss),
                    (1, b'#') => lit(ramp([[214.0, 124.0, 0.0], [255.0, 190.0, 20.0], [255.0, 236.0, 140.0]], 0.2 + 0.7 * voice), [255.0, 255.0, 230.0], 0.7 * gloss),
                    (2, b'#') => lit(ramp([[150.0, 166.0, 206.0], [214.0, 226.0, 250.0], WHITE], 0.2 + 0.6 * voice + if row == 1.0 { 0.25 } else { 0.0 }), WHITE, gloss),
                    (2, b'H') => [120.0, 52.0, 16.0],
                    (2, b'G') => [236.0, 176.0, 60.0],
                    (2, b'r') => ramp([[200.0, 0.0, 16.0], [255.0, 30.0, 40.0]], voice),
                    _ => return behind,
                };
                mix(behind, what, smooth(0.0, 0.12, part) * smooth(1.0, 0.88, part))
            }
            Scene::Film => {
                const DARK: Color = [84.0, 46.0, 56.0];
                const PICTURES: [[Color; 2]; 3] = [[[255.0, 90.0, 120.0], [255.0, 170.0, 80.0]], [[0.0, 170.0, 190.0], [120.0, 230.0, 210.0]], [[190.0, 110.0, 50.0], [255.0, 214.0, 140.0]]];
                let (place, voice) = (x + t * 1.3, self.voice());
                if row <= 0.0 || row >= 5.0 {
                    return if (place / 2.2).rem_euclid(1.0) < 0.5 { ramp([[200.0, 190.0, 170.0], [255.0, 250.0, 230.0]], 0.4 + 0.6 * voice) } else { DARK };
                }
                let n = (place / 5.8).floor();
                let part = place - n * 5.8;
                if part < 0.75 {
                    return DARK;
                }
                let [above, below] = PICTURES[n.rem_euclid(3.0) as usize % 3];
                mix(times(mix(above, below, (y - 1.0) / 3.0), 0.66 + 0.34 * unit(voice)), [255.0, 250.0, 220.0], 0.4 * voice * hill(((part - 3.2) / 1.7).hypot(y - 2.5), 1.3))
            }
            Scene::Suspects => {
                const COLORS: [Color; 3] = [[40.0, 130.0, 255.0], [70.0, 220.0, 60.0], [255.0, 130.0, 20.0]];
                let (column, voice) = (column(x), self.voice());
                let n = if column < 8.0 { 0 } else if column < 15.0 { 1 } else { 2 };
                let turn = smooth(0.3, 0.95, 0.5 + 0.5 * ((t / 2.4 - n as f64) * 2.0 * PI / 3.0).cos());
                if pixel(&BUST, column - [1.0, 8.0, 15.0][n], row) == b'#' {
                    return mix(times(COLORS[n], 0.5 + 0.5 * turn), WHITE, 0.6 * turn * voice);
                }
                times(mix(COLORS[n], [30.0, 14.0, 60.0], 0.68), 0.95 + 0.55 * turn * voice)
            }
            Scene::Shelter => {
                let ((gap, alarm), voice, off) = (self.doors, self.voice(), spread(x));
                let door = off.abs() - gap;
                if door < 0.0 {
                    return ramp([[236.0, 255.0, 200.0], [120.0, 255.0, 60.0], [20.0, 160.0, 50.0]], off.abs() / 10.0 + 0.3 - 0.45 * voice);
                }
                let place = if off < 0.0 { x + y * 1.35 + gap } else { x - y * 1.35 - gap };
                let stripe = if (place / 5.2).rem_euclid(1.0) < 0.5 { [255.0, 196.0, 0.0] } else { [66.0, 56.0, 72.0] };
                let steel = lit(stripe, [90.0, 255.0, 60.0], if gap > 0.2 { 0.55 * hill(door, 1.6) * (0.4 + voice) } else { 0.0 });
                mix(steel, mix(times(steel, 0.55), [255.0, 20.0, 10.0], 0.35 + 0.5 * (0.5 + 0.5 * (t * 5.0).sin())), alarm)
            }
        }
    }
}

const CROWN: [&[u8; 17]; 6] = [b"o.....o...o.....o", b"#v...###.###...v#", b"##vv###vvv###vv##", b"#################", b"#RR##GG#WW#GG##RR", b"bbbbbbbbbbbbbbbbb"];

const HEART: [&[u8; 15]; 6] = [b"...###...###...", b"..#####.#####..", b"..###########..", b"....#######....", b"......###......", b".......#......."];
const RING: [&[u8; 15]; 6] = [b".....ddddd.....", b"......ddd......", b"....#######....", b"...##.....##...", b"...##.....##...", b"....#######...."];
const KNIFE: [&[u8; 15]; 6] = [b"...............", b"HHHHG##########", b"HHHHG#########.", b"....G#######...", b"......r...r....", b"......r........"];
const BUST: [&[u8; 7]; 6] = [b"..###..", b".#####.", b".#####.", b"..###..", b".#####.", b"#######"];
const SKULL: [&[u8; 11]; 6] = [b"..#######..", b".#########.", b".#OO###OO#.", b".#OO#.#OO#.", b"..###.###..", b"..#T#T#T#.."];
const PALM: [&[u8; 9]; 6] = [b".###.###.", b"##.###.##", b"#...#...#", b"....#....", b"....#....", b"...##...."];

/// The column of lights, from whole ones: Esc is in the first.
fn column(x: f64) -> f64 {
    ((x + 0.6) * 21.0 / 22.6).round()
}

/// What a small picture has there, a dot where it has nothing.
fn pixel<const W: usize>(picture: &[&[u8; W]; 6], column: f64, row: f64) -> u8 {
    if (0.0..W as f64).contains(&column) && (0.0..6.0).contains(&row) { picture[row as usize][column as usize] } else { b'.' }
}

/// From the middle of the letters to both edges, as far to each.
fn spread(x: f64) -> f64 {
    let off = x - MIDDLE;
    off * 11.0 / if off < 0.0 { MIDDLE } else { 22.0 - MIDDLE }
}
