//! Music as levels for the lights. Each short piece of sound becomes a few numbers and is dropped.
use crate::tune::Tune;
use std::f64::consts::PI;

pub const BANDS: usize = 8;
/// Hz; the bands are the gaps between them.
pub const EDGES: [f64; BANDS + 1] = [40.0, 90.0, 180.0, 350.0, 700.0, 1400.0, 2800.0, 5600.0, 12000.0];
/// Samples per look: 21 ms at 48 kHz, enough for a 47 Hz bass line.
pub const WINDOW: usize = 1024;
/// Below this, a level is noise, not music.
const SILENT: f64 = 0.0008;

/// The beat is looked for in the last 4 seconds of bass, in slices of this many seconds.
const SLICE: f64 = 0.025;
const SLICES: usize = 160;

/// How strongly the hits in the bass come back at one same pause, from 0 to 1, at 60 to 200 a minute.
fn regular(hits: &[f64; SLICES]) -> f64 {
    let mean = hits.iter().sum::<f64>() / SLICES as f64;
    // a little wider, so a hit that lands one slice off still meets its neighbour
    let wide: Vec<f64> = (0..SLICES).map(|i| hits[i] + 0.5 * (hits[i.saturating_sub(1)] + hits[(i + 1).min(SLICES - 1)]) - 2.0 * mean).collect();
    let power = wide.iter().map(|v| v * v).sum::<f64>() / SLICES as f64;
    let strikes = (0..SLICES).filter(|&i| hits[i] > 0.0 && (i == 0 || hits[i - 1] == 0.0)).count();
    if power < 1e-5 || strikes < 6 {
        return 0.0; // too little strikes: a hum, silence, a few shots
    }
    (12..=40).map(|lag| (lag..SLICES).map(|i| wide[i] * wide[i - lag]).sum::<f64>() / (SLICES - lag) as f64 / power).fold(0.0, f64::max)
}

/// The spectrum of 2^n real samples as (real, imaginary), plain radix-2.
fn fft(values: &[f64]) -> Vec<(f64, f64)> {
    let n = values.len();
    debug_assert!(n.is_power_of_two() && n > 1);
    let bits = n.trailing_zeros();
    let mut out: Vec<(f64, f64)> = (0..n).map(|i| (values[i.reverse_bits() >> (usize::BITS - bits)], 0.0)).collect();
    let mut size = 2;
    while size <= n {
        let half = size / 2;
        for k in 0..half {
            let (sin, cos) = (-2.0 * PI * k as f64 / size as f64).sin_cos();
            for a in (k..n).step_by(size) {
                let (re, im) = out[a + half];
                let (x, b) = (out[a], (re * cos - im * sin, re * sin + im * cos));
                out[a] = (x.0 + b.0, x.1 + b.1);
                out[a + half] = (x.0 - b.0, x.1 - b.1);
            }
        }
        size *= 2;
    }
    out
}

/// Loudness of each band of one window of samples (-1 to 1), not yet scaled to 0 to 1.
pub fn bands(mono: &[f64], rate: f64) -> [f64; BANDS] {
    let window = |i: usize| 0.5 - 0.5 * (2.0 * PI * i as f64 / (WINDOW - 1) as f64).cos();
    let spectrum = fft(&mono.iter().enumerate().map(|(i, s)| s * window(i)).collect::<Vec<_>>());
    let bin = |hz: f64| (hz * WINDOW as f64 / rate).round_ties_even() as usize;
    std::array::from_fn(|i| {
        let first = bin(EDGES[i]).max(1);
        if first >= WINDOW / 2 {
            return 0.0; // a slow source has no treble
        }
        let last = bin(EDGES[i + 1]).min(WINDOW / 2).max(first + 1);
        let power: f64 = spectrum[first..last].iter().map(|(re, im)| re * re + im * im).sum();
        (power / (last - first) as f64).sqrt() / (WINDOW as f64 / 4.0)
    })
}

/// Smoothed levels from 0 to 1. The loudest moments of the last half minute count as 1, so quiet and loud
/// music both move the lights; a rising band is followed at once, a falling one sinks slowly.
#[derive(Clone, Debug)]
pub struct Levels {
    pub bands: [f64; BANDS],
    pub left: f64,
    pub right: f64,
    /// How steady the bass is: high in a club, low for talk and street noise.
    pub thump: f64,
    /// Taken from the radio itself: nothing but music, so no beat has to be looked for.
    pub pure: bool,
    peak: f64,
    /// The loudest of each band lately, before it is scaled.
    tops: [f64; BANDS],
    /// The rise of the bass in each slice of the last seconds, a ring.
    hits: [f64; SLICES],
    slice: i64,
    bass: f64,
    /// The last moment with a regular beat.
    beat_at: f64,
    /// The last moment with music.
    heard_at: f64,
    /// Since when there has been music without a break.
    since: Option<f64>,
}

impl Default for Levels {
    fn default() -> Self {
        Self { bands: [0.0; BANDS], left: 0.0, right: 0.0, thump: 0.0, pure: false, peak: SILENT * 4.0, tops: [0.0; BANDS], hits: [0.0; SLICES], slice: 0, bass: 0.0, beat_at: f64::NEG_INFINITY, heard_at: f64::NEG_INFINITY, since: None }
    }
}

impl Levels {
    /// One window of sound: `WINDOW` samples for each side.
    pub fn feed(&mut self, left: &[f64], right: &[f64], rate: f64, now: f64, calm: bool) {
        assert!(left.len() == WINDOW && right.len() == WINDOW);
        let raw = bands(&left.iter().zip(right).map(|(a, b)| (a + b) / 2.0).collect::<Vec<_>>(), rate);
        let loudest = raw.iter().copied().fold(0.0, f64::max);
        self.peak = (self.peak * 0.998).max(loudest).max(SILENT * 4.0);
        for (top, value) in self.tops.iter_mut().zip(raw) {
            *top = (*top * 0.998).max(value);
        }
        let fall = if calm { 0.93 } else { 0.75 };
        for (band, value) in self.bands.iter_mut().zip(raw) {
            let level = if value > SILENT { (value / self.peak).min(1.0) } else { 0.0 };
            *band = if level > *band && !calm { level } else { *band * fall + level * (1.0 - fall) };
        }
        let bass = if raw[0].max(raw[1]) > SILENT { (raw[0].max(raw[1]) / self.peak).min(1.0) } else { 0.0 };
        let rise = bass - self.bass;
        self.strike(if rise > 0.25 { rise } else { 0.0 }, now); // a small one is only a hum wavering
        self.bass = bass;
        self.thump = self.thump * 0.97 + self.bands[0] * 0.03;
        for (side, samples) in [(&mut self.left, left), (&mut self.right, right)] {
            let level = (samples.iter().map(|s| s * s).sum::<f64>() / samples.len() as f64).sqrt() / (self.peak * 3.0);
            *side = level.min(1.0).max(*side * fall);
        }
        if loudest > SILENT {
            self.heard_at = now;
            self.since.get_or_insert(now);
        } else if now - self.heard_at > 1.5 {
            self.since = None;
        }
    }

    fn strike(&mut self, hit: f64, now: f64) {
        let slice = (now / SLICE) as i64;
        for passed in (self.slice + 1..=slice).rev().take(SLICES) {
            self.hits[passed as usize % SLICES] = 0.0;
        }
        let new = slice != self.slice;
        self.slice = slice;
        let at = &mut self.hits[slice as usize % SLICES];
        *at = at.max(hit);
        if new {
            let oldest = (slice as usize + 1) % SLICES;
            let mut hits = self.hits;
            hits.rotate_left(oldest);
            if regular(&hits) > 0.4 {
                self.beat_at = now;
            }
        }
    }

    /// The loudest of the last half minute, before it is scaled. For the log.
    pub fn loudest(&self) -> f64 {
        self.peak
    }

    /// Whether a regular beat was heard lately: most songs have one, engines, shots and talk do not.
    pub fn beating(&self, now: f64) -> bool {
        now - self.beat_at < 4.0
    }

    /// The same with each band measured by its own loudest: through the walls and the crowd of a club hardly any
    /// treble comes through, and the right half of the lights would stand still.
    pub fn evened(&self) -> Self {
        let mut all = self.clone();
        for (band, top) in all.bands.iter_mut().zip(self.tops) {
            if top > 0.0 {
                // a loud hit of any band goes all the way up
                *band = (0.25 * *band + 1.05 * (*band * self.peak / top.max(SILENT * 3.0)).min(1.0)).min(1.0);
            }
        }
        all
    }

    /// All of it so many times as high.
    pub fn times(mut self, strength: f64) -> Self {
        for level in self.bands.iter_mut().chain([&mut self.left, &mut self.right]) {
            *level = (*level * strength).min(1.0);
        }
        self
    }

    /// As it was chosen for a station. The middle is where people talk and sing; an instrument that plays there cannot be
    /// told from them.
    pub fn tuned(mut self, tune: &Tune) -> Self {
        let hush = tune.hush / 100.0;
        let part = |level: f64, percent: f64| (((level - hush) / (1.0 - hush)).max(0.0) * percent / 100.0).min(1.0);
        for (i, level) in self.bands.iter_mut().enumerate() {
            *level = part(*level, if i < 2 { tune.bass } else if i < 6 { tune.voice } else { tune.treble });
        }
        let all = (tune.bass + tune.voice + tune.treble) / 3.0;
        (self.left, self.right) = (part(self.left, all), part(self.right, all));
        self
    }

    /// No sound arrived: everything sinks.
    pub fn quiet(&mut self, now: f64) {
        self.bands.iter_mut().for_each(|b| *b *= 0.8);
        self.left *= 0.8;
        self.right *= 0.8;
        self.thump *= 0.97;
        if now - self.heard_at > 1.5 {
            self.since = None;
        }
    }

    /// Seconds of music without a break, 0 when there is none.
    pub fn music_for(&self, now: f64) -> f64 {
        self.since.filter(|_| now - self.heard_at < 1.5).map_or(0.0, |since| now - since)
    }

    /// Levels of a made-up tune, for the tour: a bass drum, a wandering melody, hi-hats.
    pub fn synthetic(t: f64) -> Self {
        let beat = (t * 2.0) % 1.0;
        let melody = |i: f64| 0.25 + 0.75 * (t * (1.3 + i * 0.37) + i).sin().max(0.0).powi(2);
        Self {
            bands: [
                (1.0 - beat * 3.0).max(0.0), (0.9 - beat * 2.0).max(0.0), melody(0.0), melody(1.0), melody(2.0), melody(3.0),
                if (t * 4.0) % 1.0 < 0.25 { 0.8 } else { 0.2 }, if (t * 8.0) % 1.0 < 0.3 { 0.6 } else { 0.1 },
            ],
            left: 0.4 + 0.5 * (t * 1.7).sin().max(0.0),
            right: 0.4 + 0.5 * (t * 1.7 + 2.0).sin().max(0.0),
            thump: 0.6,
            pure: true,
            beat_at: t,
            since: Some(t - 60.0),
            heard_at: t,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod beat_tests {
    use super::*;

    /// Twelve seconds of sound; whether a beat is heard over the last six.
    fn share_beating(sample: impl Fn(f64, usize) -> f64) -> f64 {
        let (mut levels, rate, mut yes, mut all) = (Levels::default(), 48000.0, 0, 0);
        for window in 0..560 {
            let start = window * WINDOW;
            let side: Vec<f64> = (0..WINDOW).map(|i| sample((start + i) as f64 / rate, start + i)).collect();
            let now = (start + WINDOW) as f64 / rate;
            levels.feed(&side, &side, rate, now, false);
            if now > 6.0 {
                all += 1;
                yes += usize::from(levels.beating(now));
            }
        }
        yes as f64 / all as f64
    }

    fn noise(i: usize) -> f64 {
        let x = (i as u64).wrapping_mul(0x9E3779B97F4A7C15);
        ((x ^ (x >> 29)).wrapping_mul(0xBF58476D1CE4E5B9) >> 40) as f64 / (1u64 << 23) as f64 - 1.0
    }

    fn tone(t: f64, hz: f64) -> f64 {
        (2.0 * PI * hz * t).sin()
    }

    #[test]
    fn a_song_beats_and_street_sounds_do_not() {
        let kick = |t: f64, every: f64| 0.8 * tone(t, 65.0) * (-(t % every) * 18.0).exp();
        for every in [0.4, 0.5, 0.67] {
            assert!(share_beating(|t, i| kick(t, every) + 0.05 * noise(i)) > 0.95, "{every}");
        }
        assert_eq!(share_beating(|t, i| 0.4 * tone(t, 80.0) + 0.1 * noise(i)), 0.0, "engine");
        assert_eq!(share_beating(|_, i| 0.3 * noise(i)), 0.0, "wind");
        // shots and blows at uneven moments
        let shots = [0.3, 1.9, 2.2, 3.9, 5.1, 6.45, 7.0, 8.8, 9.15, 10.9, 11.3];
        let share = share_beating(|t, i| 0.02 * noise(i) + shots.iter().filter(|s| t >= **s).map(|s| 0.8 * tone(t, 70.0) * (-(t - s) * 15.0).exp()).sum::<f64>());
        assert!(share < 0.3, "shots {share}");
    }
}
