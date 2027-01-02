//! Patterns for the PC's lights: every light by itself, by where it sits on its device and by the time.
use std::f64::consts::PI;

use crate::effects::{AMBER, BLACK, BLUE, GOLD, GREEN, Led, RED, Rgb, Rgba, hue, mix, solid, wave, whole};

use crate::station::{Beat, Moves, Station};

/// An effect of the game's world, with what it needs to know.
pub enum Paint {
    /// Colour and brightness of the sky now and two hours later.
    Sky { now: (Rgb, f64), later: (Rgb, f64) },
    /// 0 to 1
    Rain(f64),
    /// 0 to 1
    Snow(f64),
    /// 0 to 1
    Wind(f64),
    Interior,
    Neon,
    /// The colour of a station that is not known.
    /// ... and whether no light is to look as if it were off.
    Radio(f64, bool),
    Station(&'static Station, Beat),
    /// The colours of a station and nothing that moves. Another one comes in softly: what was before it, and how far
    /// it is there, 0 to 1.
    Still { now: Shade, before: Shade, there: f64 },
    /// 0 to 1, of the top speed.
    Speed(f64),
    /// Seconds since the bolt.
    Lightning(f64),
    Focus,
    /// How far the engine is gone, 0 to 1.
    Damage(f64),
    /// High up, `night` or day.
    Flying { night: bool },
    /// Seconds since the wheels left the ground for good.
    Jump(f64),
    Water { base: Rgb, deep: bool },
    Fire,
    /// Seconds since something exploded; `calm` without the flash.
    Blast { since: f64, calm: bool, strength: f64 },
    /// 0 to 1, of the time it shows.
    Cash(f64),
}

/// The colours of a station: its own, or those made from the number of one that is not known.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shade {
    Station(&'static Station),
    Radio(f64),
}

impl Shade {
    /// From one side of a device to the other, 0 to 1.
    pub fn color(&self, k: f64) -> Rgb {
        match *self {
            Self::Station(station) => station.still(k),
            Self::Radio(h) => mix(hue(h), hue(h + 0.35), k),
        }
    }
}

/// How long an explosion glows.
pub const BLAST_SECONDS: f64 = 1.8;

/// A number from 0 to 1 that only looks random: the same for the same place.
fn chance(n: f64) -> f64 {
    let v = (n * 12.9898 + 4.1414).sin() * 43758.5453;
    v - v.floor()
}

/// The same, without jumps between whole numbers.
fn smooth_chance(n: f64) -> f64 {
    let (low, k) = (n.floor(), n - n.floor());
    let k = k * k * (3.0 - 2.0 * k);
    chance(low) * (1.0 - k) + chance(low + 1.0) * k
}

fn turn(k: f64) -> f64 {
    wave(2.0 * PI * k)
}

/// From the middle (0) to the edge (1).
fn far(led: &Led, tall: bool) -> f64 {
    let (x, y) = ((led.x - 0.5) * 2.0, if tall { (led.y - 0.5) * 1.2 } else { 0.0 });
    (x * x + y * y).sqrt().min(1.0)
}

/// Who talks sits beside the next: `n` parts of a device side by side, each with one colour, 0 to 1.
fn sides(x: f64, n: usize) -> f64 {
    let n = n as f64;
    (1..n as usize).map(|edge| ((x * n - edge as f64) / 0.4 + 0.5).clamp(0.0, 1.0)).sum::<f64>() / (n - 1.0)
}

impl Paint {
    /// Shows in the room whatever else plays: also over the music and the screen.
    pub fn covers(&self) -> bool {
        matches!(self, Self::Fire | Self::Blast { .. } | Self::Damage(_) | Self::Jump(_))
    }

    /// A station of the radio, known or not.
    pub fn radio(&self) -> bool {
        matches!(self, Self::Station(..) | Self::Radio(..) | Self::Still { .. })
    }

    /// The flag of a station that has one, on a keyboard or a mouse: it stands still, with a light wave through it, and
    /// only the stars go with the voice. A mouse has too few lights: blue, white and red, and the white is the voice.
    pub fn flag(&self, led: &Led, mouse: bool, t: f64, bright: f64) -> Option<Rgb> {
        const RED: Rgb = [255, 14, 22];
        const WHITE: Rgb = [225, 225, 235];
        const BLUE: Rgb = [14, 40, 215];
        const STAR: Rgb = [235, 235, 255];
        let Self::Station(Station { flag: true, .. }, beat) = self else { return None };
        // keys lie in six rows of 22
        let (row, column) = ((led.y * 5.0).round(), (led.x * 21.0).round());
        let canton = !mouse && row < 3.0 && led.x < 0.4;
        let star = if mouse { (led.x - 0.5).abs() < 0.17 } else { canton && (row + column).rem_euclid(2.0) == 1.0 };
        let (color, k) = if star {
            // each at its own pace; without flashes slowly, and not with the voice
            let own = chance(column + row * 31.0) * 40.0;
            let clock = 0.35 + 0.45 * smooth_chance(t * 1.5) * turn(t / 3.1);
            let voice = if beat.calm { 0.4 } else { clock + (beat.speech - clock) * beat.live };
            let twinkle = if mouse { 0.5 } else { 0.5 + 0.5 * (t * if beat.calm { 1.0 } else { 9.0 } + own).sin() };
            (STAR, 0.42 + 0.58 * voice * (0.25 + 0.75 * twinkle))
        } else {
            let color = match () {
                () if mouse => if led.x < 0.5 { BLUE } else { RED },
                () if canton => BLUE,
                () if row.rem_euclid(2.0) == 0.0 => RED,
                () => WHITE,
            };
            (color, 0.87 + 0.13 * (t * 2.1 - led.x * 9.0 + led.y * 2.2).sin())
        };
        Some(mix(BLACK, color, k * bright))
    }

    /// This over a colour below, with `bright` (0 to 1) of its light.
    pub fn over(&self, below: Rgb, led: &Led, tall: bool, t: f64, bright: f64) -> Rgb {
        let (x, y) = (led.x, if tall { led.y } else { 0.5 });
        // A colour with a strength of its own, over all that is below
        let full = |color: Rgb, k: f64| mix(BLACK, color, (k * bright).clamp(0.0, 1.0));
        match *self {
            Self::Sky { now, later } => {
                // The sky from its colour now to the one it will have, with slow clouds of light
                let k = if tall { 0.15 + 0.85 * y } else { x };
                let cloud = 0.55 + 0.45 * turn(x * 1.3 - y * 0.4 - t / 14.0);
                full(mix(now.0, later.0, k), (now.1 + (later.1 - now.1) * k) / 255.0 * cloud)
            }
            Self::Rain(rain) => {
                let wet = mix(below, full([30, 60, 150], 0.5), 0.8 * rain);
                // Drops: each column has its own beat, on a strip each short piece
                let column = (x * if tall { 18.0 } else { 40.0 }).floor();
                let fall = (t * 1.3 + chance(column) * 7.0).fract() * 1.6;
                let gap = if tall { fall - y } else { fall };
                let drop = if (0.0..0.35).contains(&gap) { 1.0 - gap / 0.35 } else { 0.0 };
                mix(wet, full([150, 210, 255], 1.0), drop * rain)
            }
            Self::Snow(snow) => {
                // Flakes that sink slowly and sway, over a pale ground
                let column = ((x + 0.04 * (t + 3.0 * y).sin()) * if tall { 18.0 } else { 40.0 }).floor();
                let sink = (t * 0.3 + chance(column + 50.0) * 5.0).fract() * 1.3;
                let near = if tall { (sink - y).abs() / 0.14 } else { sink / 0.35 };
                mix(mix(below, full([150, 185, 235], 0.45), 0.8 * snow), full([255, 255, 255], 1.0), (1.0 - near).max(0.0) * snow)
            }
            // Gusts that pass from one side to the other
            Self::Wind(wind) => mix(below, full([185, 205, 225], 0.8), 0.6 * wind * turn(x * 0.9 + y * 0.15 - t * 0.5).powi(4)),
            Self::Interior => full(mix([255, 120, 40], [255, 190, 110], y), 0.18 + 0.42 * turn(x * 3.0).powi(2)),
            Self::Neon => {
                // Signs in pink, violet and cyan that pass by
                let sign = turn(x * 2.0 - t / 7.0).powi(2);
                full(hue(0.92 - 0.42 * (x + 0.08 * (t / 3.0).sin()).clamp(0.0, 1.0)), 0.08 + 0.8 * sign)
            }
            Self::Radio(h, filled) => {
                let k = 0.12 + 0.7 * turn(x * 1.5 + y * 0.3 - t / 2.5);
                full(hue(h + 0.35 * x + 0.03 * (t / 2.0).sin()), if filled { on_ground(k) } else { k })
            }
            Self::Station(station, beat) => {
                // By the clock, or by what is heard
                let by = |clock: f64, heard: f64| clock + (heard - clock) * beat.live;
                let steady = 0.35 + 0.65 * beat.loud;
                let moves = if beat.calm && station.moves != Moves::Rainbow { Moves::Wave } else { station.moves };
                let pulse = by((1.0 - t.rem_euclid(1.0)).powf(1.6), beat.bass);
                let drift = t * 2.0 / station.colors.len() as f64; // more colours take longer, none goes by faster
                let (color, k) = match moves {
                    Moves::Pulse => (turn(x * 0.5 + y * 0.2 - drift / 8.0), 0.2 + 0.8 * pulse),
                    Moves::Rainbow => return full(hue(x - t / 6.0), if beat.calm { 0.7 } else { 0.35 + 0.65 * pulse }),
                    Moves::Bass => {
                        let (out, since) = (far(led, tall), t.rem_euclid(1.2));
                        let clock = (-since * 3.0).exp() + if since > 0.45 { 0.7 * (-(since - 0.45) * 4.0).exp() } else { 0.0 };
                        (out, 0.08 + 0.92 * ((by(clock, beat.bass) * 1.2 - out) * 3.0).clamp(0.0, 1.0))
                    }
                    Moves::Shards => {
                        // Each light has its own turns, and only some of them count: more when it is loud
                        let own = (x * 22.0).floor() + (y * 6.0).floor() * 31.0;
                        let turns = t * 2.5 + chance(own) * 3.0;
                        let (n, since) = (turns.floor(), turns.fract());
                        let lit = chance(own * 7.0 + n * 13.0) > by(0.62, 1.0 - 0.8 * beat.treble);
                        (chance(own * 3.0 + n), 0.1 + if lit { 0.9 * (1.0 - since) * by(1.0, 0.4 + 0.6 * beat.treble) } else { 0.0 })
                    }
                    Moves::Sway => {
                        let at = 0.5 + 0.42 * (2.0 * PI * t / 2.4).sin();
                        (x, 0.15 + 0.85 * (1.0 - (x - at).abs() * 2.4).max(0.0) * by(1.0, steady))
                    }
                    Moves::Wave => (turn(x * 0.7 - drift / 9.0), 0.2 + 0.8 * turn(x + y * 0.3 - t / 6.0) * by(1.0, steady)),
                    Moves::Voice => (sides(x, station.colors.len()), by(0.45 + 0.35 * smooth_chance(t * 4.0) * turn(t / 3.1), 0.15 + 0.85 * beat.voice)),
                };
                full(station.color(color, t), on_ground(k))
            }
            Self::Still { now, before, there } => full(mix(before.color(x), now.color(x), there), 1.0),
            Self::Speed(k) => {
                // A gauge that fills up: along a strip, and in the lowest row of a keyboard
                if tall && y < 0.8 {
                    return below;
                }
                let edge = ((k + 0.02 - x) / 0.04).clamp(0.0, 1.0);
                let rest = if tall { below } else { mix(BLACK, below, 0.35) }; // no key goes dark for it
                mix(rest, full(hue(0.5 - 0.5 * x), 1.0), edge)
            }
            Self::Lightning(since) => {
                // Two strokes, then an afterglow
                let k = if since < 0.09 { 1.0 } else if since < 0.16 { 0.15 } else { (1.0 - (since - 0.16) / 0.34).max(0.0) };
                mix(below, [235, 240, 255], k)
            }
            Self::Focus => {
                let k = far(led, tall);
                full(mix([110, 0, 255], GOLD, k * k), 0.25 + 0.6 * turn(k * 0.7 - t / 3.0))
            }
            Self::Damage(gone) => {
                // A warning at both ends of every device. The middle stays as it is
                let edge = (((x - 0.5).abs() * 2.0 - 0.65) / 0.15).clamp(0.0, 1.0);
                mix(below, mix(BLACK, damage(gone), 0.35 + 0.65 * turn(t / (3.0 - 1.5 * gone))), edge)
            }
            Self::Flying { night } => {
                // Clouds that pass below
                let cloud = (turn(x * 1.1 + y * 0.7 - t / 6.0) * turn(x * 2.3 - y * 0.6 - t / 4.0)).powi(2);
                let (sky, white, level) = if night { ([10, 50, 170], [90, 130, 210], 0.55) } else { ([20, 130, 255], [235, 245, 255], 0.9) };
                full(mix(sky, white, cloud), level * (0.55 + 0.45 * cloud))
            }
            Self::Jump(since) => {
                // Light that rushes up: along the rows of a keyboard, on a strip from the middle to both ends
                let way = if tall { 1.0 - y } else { (x - 0.5).abs() * 2.0 };
                let there = ((since / 0.4 - way) / 0.3 + 0.3).clamp(0.0, 1.0);
                mix(below, mix([40, 150, 255], [225, 245, 255], turn(way * 0.8 - t / 1.5)), there)
            }
            Self::Water { base, deep } => {
                let (one, two) = (turn(x * 1.4 + y * 0.5 - t / 5.0), turn(x * 2.6 - y * 0.8 + t / 3.5));
                full(mix(base, [0, 255, 190], 0.6 * one * two), (0.06 + 0.8 * one * two + 0.15 * two) * if deep { 0.6 } else { 1.0 })
            }
            Self::Fire => {
                let heat = smooth_chance(x * 17.0 + t * 3.0) * 0.6 + smooth_chance(x * 41.0 - t * 7.0) * 0.4;
                let heat = if tall { heat * (0.35 + y) } else { heat };
                mix(BLACK, mix([255, 20, 0], [255, 190, 50], heat), (heat * 1.25).min(1.0))
            }
            Self::Blast { since, calm, strength } => {
                if !calm && since < 0.1 {
                    return mix(below, [255, 230, 175], strength);
                }
                // A ball of fire that cools down from the edge to the middle
                let k = (since / BLAST_SECONDS).clamp(0.0, 1.0);
                let heat = (1.0 - k) * (0.7 + 0.3 * smooth_chance(x * 23.0 + since * 6.0));
                let color = mix([170, 15, 0], [255, 190, 70], heat * (1.0 - 0.6 * far(led, tall)));
                mix(below, color, strength * (1.0 - k) * if calm { (since / 0.5).min(1.0) } else { 1.0 })
            }
            Self::Cash(done) => {
                // A glint that runs along
                let glint = (-((x - done * 1.4 + 0.2) / 0.16).powi(2)).exp();
                let gold = mix(mix(BLACK, GOLD, 0.35), [255, 235, 150], glint);
                mix(below, gold, (4.0 * (1.0 - done)).clamp(0.0, 1.0))
            }
        }
    }
}

/// The least light of a station: below this a key looks as if it were off.
pub const GROUND: f64 = 0.45;

/// How bright a light is over that ground.
fn on_ground(k: f64) -> f64 {
    GROUND + (1.0 - GROUND) * k
}

/// The colour of an engine that is this far gone, 0 to 1: amber to deep red.
pub fn damage(gone: f64) -> Rgb {
    mix(AMBER, [210, 0, 0], gone)
}

/// `side`: how far the two colours are swapped, 0 to 1. The light runs outward at the pace of the swap, so it
/// never flashes faster than that.
pub fn police(led: &Led, phase: f64, side: f64) -> Rgba {
    let edge = ((led.x - 0.4) / 0.2).clamp(0.0, 1.0);
    let right = edge * edge * (3.0 - 2.0 * edge);
    let run = turn(phase - (led.x - 0.5).abs());
    solid(mix(BLACK, mix(RED, BLUE, right * (1.0 - side) + (1.0 - right) * side), 0.4 + 0.6 * run))
}

/// `beat` 0 to 1: the heart in the middle grows and shrinks.
pub fn heart(led: &Led, tall: bool, beat: f64) -> Rgba {
    let k = (1.0 - (far(led, tall) - 0.15) / (0.25 + 0.75 * beat)).clamp(0.0, 1.0);
    solid(mix([25, 0, 0], RED, k * (0.45 + 0.55 * beat)))
}

/// A blow: all lights hot for a moment, then a ring that runs outward.
pub fn hit(led: &Led, tall: bool, since: f64) -> Rgba {
    if since < 0.12 {
        return solid([255, 215, 140]);
    }
    let k = (since - 0.12) / 0.38;
    let ring = (-((far(led, tall) - k * 1.1) / 0.3).powi(2)).exp();
    let [r, g, b] = mix([255, 40, 0], AMBER, ring);
    [r, g, b, whole(255.0 * (1.0 - k) * (0.35 + 0.65 * ring))]
}

/// The light of a muzzle, a little brighter in the middle. `bright` 0 to 1.
pub fn shot(led: &Led, tall: bool, bright: f64) -> Rgb {
    mix(BLACK, [255, 225, 170], bright * (1.0 - 0.3 * far(led, tall)))
}

/// Two characters' colours that circle around each other, `turns` so far.
pub fn switching(led: &Led, tall: bool, turns: f64, colors: [Rgb; 2]) -> Rgba {
    let angle = if tall { (led.y - 0.5).atan2(led.x - 0.5) / (2.0 * PI) } else { led.x };
    solid(mix(BLACK, mix(colors[0], colors[1], turn(angle - turns)), 0.35 + 0.65 * turn(2.0 * (angle - turns))))
}

/// The new character's colour opens from the middle, stays a moment and lets the world through again.
/// `done` 0 to 1.
pub fn arrived(led: &Led, tall: bool, done: f64, [r, g, b]: Rgb) -> Rgba {
    let open = ((done * 4.0 - far(led, tall)) / 0.25).clamp(0.0, 1.0);
    [r, g, b, whole(255.0 * open * ((1.0 - done) / 0.6).clamp(0.0, 1.0))]
}

/// Dark red that runs down, or in from both ends of a strip.
pub fn dead(led: &Led, tall: bool, since: f64) -> Rgba {
    let way = if tall { led.y } else { 1.0 - (led.x - 0.5).abs() * 2.0 };
    let there = ((since / 1.6 - way) / 0.15 + 1.0).clamp(0.0, 1.0);
    solid(mix(BLACK, mix([200, 0, 0], [70, 0, 0], way), there * (0.75 + 0.25 * turn(led.x * 2.0 - since / 5.0))))
}

/// Once they have him, when the parts of `busted` begin: the bars close from both sides, all of them are there, and they
/// go over into blue.
pub const BUSTED: [f64; 3] = [0.8, 2.3, 3.0];
/// The end of the last part. From then on it stays as it is.
pub const BUSTED_BLUE: f64 = 5.0;

/// Four blocks, red and blue in turn, that change places three times a second, there and back. Faster than the police ever
/// get, and hard where those glide, so that it is not taken for the chase; but no faster, for the sake of who cannot take
/// more than three flashes a second.
pub fn arrest(led: &Led, since: f64, calm: bool) -> Rgb {
    let block = ((led.x * 4.0) as i64).min(3);
    if (block % 2 == 0) != (!calm && (since * 6.0) as i64 % 2 == 1) { RED } else { BLUE }
}

/// They have him: the police lights freeze, bars close in front of them, and all goes over into a cold blue.
pub fn busted(led: &Led, since: f64) -> Rgb {
    let [close, closed, melt] = BUSTED;
    let lights = arrest(led, 0.0, true); // they stay on behind the bars
    // from the edges, 0, to the middle, 1
    let place = 1.0 - (led.x - 0.5).abs() * 2.0;
    let there = (((since - close) / (closed - close) * 1.15 - place) / 0.15).clamp(0.0, 1.0);
    let bar = (led.x * 6.0 + 0.2).rem_euclid(1.0) < 0.4;
    let bars = if bar { mix(lights, [235, 235, 245], there) } else { lights };
    let cold = mix([10, 40, 150], [15, 70, 190], turn(led.x - since / 6.0));
    let k = ((since - melt) / (BUSTED_BLUE - melt)).clamp(0.0, 1.0);
    mix(bars, cold, k * k * (3.0 - 2.0 * k))
}

/// `done` 0 to 1: a green light sweeps across and takes the police colours with it.
pub fn escaped(led: &Led, done: f64) -> Rgba {
    let behind = done * 1.5 - led.x;
    let k = if behind < 0.0 { 0.0 } else { (1.0 - behind / 0.9).clamp(0.0, 1.0) };
    let [r, g, b] = mix([0, 160, 255], GREEN, k);
    [r, g, b, whole(255.0 * k * (3.0 * (1.0 - done)).min(1.0))]
}

/// For finding a device and its lights: the rainbow turns, and a white light runs from the first to the last.
pub fn check(led: &Led, t: f64) -> Rgba {
    let dot = (t / 3.0).fract() * 1.1 - 0.05;
    let near = (1.0 - (led.x - dot).abs() / 0.05).clamp(0.0, 1.0);
    solid(mix(mix(BLACK, hue(led.x * 0.6 - t / 4.0), 0.6), [255, 255, 255], near))
}

/// A colour for the screen as the same colour for a light: lights are far too bright at half their value.
pub fn for_leds(colors: &mut [Rgba]) {
    for c in colors {
        for v in &mut c[..3] {
            *v = (255.0 * (f64::from(*v) / 255.0).powf(2.2)).round() as u8;
        }
    }
}
