//! The effects show what they showed before: golden.txt was written by the first version of the mod, in Python.
//! VICE_LIGHTS_GOLDEN names another file of the same kind.
use vice_lights_core::effects::{Grid, Led, Leds, Look, Looks};
use vice_lights_core::settings::{Places, Settings, Value};
use vice_lights_core::{game::Game, picture, show::Show, sound::Levels, sound::WINDOW, tour};

fn game(text: &str) -> Option<Game> {
    let v: Vec<i64> = text.split(' ').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    let [paused, wanted, health, max_health, hour, minute, rain, vehicle, speed, siren, radio, swim, under, fire, focus, interior, cash] = v[..] else {
        return None;
    };
    let on = |n| n == 1;
    Some(Game {
        paused: on(paused), wanted, health, max_health, hour, minute, rain, vehicle: on(vehicle), speed, siren: on(siren), radio,
        swim: on(swim), under: on(under), fire: on(fire), focus: on(focus), interior, cash, ..Game::NONE
    })
}

fn grid(k: i64) -> Option<Grid> {
    let cell = |r: i64, c: i64| match k % 5 {
        0 => [3, 3, 3],
        _ => [(r * 37 + c * 91 + k * 53) % 256, (r * 11 + c * 7 * k) % 256, (r * c * 5 + k * 101) % 256].map(|v| v as u8),
    };
    (k >= 0).then(|| (0..9).map(|r| (0..16).map(|c| cell(r, c)).collect()).collect())
}

fn look(text: &str) -> Look {
    let v: Vec<f64> = text.split(',').map(|n| n.parse().unwrap()).collect();
    Look { color: [v[0] as u8, v[1] as u8, v[2] as u8], level: v[3], seconds: v[4], fire: v[5] == 1.0, flash: false }
}

fn near(a: Option<Look>, b: Option<Look>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.color == b.color && a.fire == b.fire && (a.level - b.level).abs() < 1e-9 && (a.seconds - b.seconds).abs() < 1e-9,
        (a, b) => a.is_none() && b.is_none(),
    }
}

fn looks(text: &str) -> Option<Looks> {
    let mut out = Looks::default();
    for (place, l) in text.split(';').filter_map(|p| p.split_once(':')) {
        *match place {
            "sky" => &mut out.sky,
            "left" => &mut out.left,
            "right" => &mut out.right,
            _ => &mut out.floor,
        } = Some(look(l));
    }
    (text != "-").then_some(out)
}

#[test]
fn shows_what_the_first_version_showed() {
    let file = std::env::var("VICE_LIGHTS_GOLDEN").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden.txt").into());
    let text = std::fs::read_to_string(file).unwrap();
    let mut lines = text.lines().peekable();
    let (mut leds, mut compared, mut scenes) = (Leds::default(), 0, 0);
    let (mut show, mut fx, mut i, mut play) = (Show::default(), Settings::default(), 0, "");
    while let Some(line) = lines.next() {
        let (kind, rest) = line.split_once(' ').unwrap();
        match kind {
            "T" => {
                let s = &tour::TOUR[scenes];
                let parts: Vec<&str> = rest.split('|').collect();
                assert_eq!((s.seconds, s.title, s.music), (parts[0].parse().unwrap(), parts[1], parts[2] == "1"));
                assert_eq!(Some(s.game), game(parts[3]), "{}", s.title);
                scenes += 1;
            }
            "L" => {
                leds = Leds::new(rest.split(' ').map(|l| {
                    let v: Vec<f64> = l.split(',').map(|n| n.parse().unwrap()).collect();
                    Led { x: v[0], y: v[1], device: v[2] as usize }
                }).collect());
            }
            "S" => {
                let (name, set) = rest.split_once('|').unwrap();
                // The Python version knew no shades
                (show, fx, i, play) = (Show::default(), Settings { gradient: false, ..Settings::default() }, 0, name);
                for (k, v) in set.split(' ').filter_map(|s| s.split_once('=')) {
                    let off = v == "False";
                    match k {
                        "ambient" if off => {}
                        "ambient" => {
                            // the world's effects on the PC as well
                            for at in [&mut fx.sky_at, &mut fx.neon_at, &mut fx.radio_at, &mut fx.speed_at, &mut fx.water_at, &mut fx.focus_at, &mut fx.fire_at,
                                &mut fx.rain_at, &mut fx.interior_at, &mut fx.cash_at] {
                                *at = at.and(Places::PC);
                            }
                        }
                        "sound_pc" | "sound_room" | "ambilight_pc" | "ambilight_room" => {
                            let at = if k.starts_with("sound") { &mut fx.sound_at } else { &mut fx.ambilight_at };
                            let left = if k.ends_with("_pc") { "sky, lamps, floor" } else if at.has(Places::PC) { "pc" } else { "" };
                            let both = off && k.ends_with("_pc") && !at.has(Places::ROOM);
                            if off {
                                assert!(Settings::default().set("sound_at", left));
                                *at = Value::read(if both { "" } else { left }).unwrap();
                            }
                        }
                        _ => assert!(fx.set(k, v), "{k}={v}"),
                    }
                }
            }
            "G" => {
                let v: Vec<&str> = rest.splitn(4, ' ').collect();
                let (game, screen) = (game(v[3]), grid(v[2].parse().unwrap()));
                for _ in 0..v[0].parse::<usize>().unwrap() {
                    let now = 1000.0 + i as f64 / 20.0;
                    let levels = if v[1] == "1" { Levels::synthetic(now) } else { Levels::default() };
                    let f = show.frame(now, game.as_ref(), &fx, &leds, Some(&levels), screen.as_ref());
                    if let Some(want) = lines.next_if(|l| l.starts_with(&format!("O {i} "))) {
                        let w: Vec<&str> = want.split('|').collect();
                        let at = format!("{play}, frame {i}, {game:?}, {fx:?}");
                        assert_eq!(f.name, w[1], "{at}");
                        assert!(w[0].ends_with(&format!(" {}{}", f.listen as u8, f.watch as u8)), "{at}: {}", w[0]);
                        let hex: String = f.colors.iter().flatten().map(|v| format!("{v:02x}")).collect();
                        assert_eq!(hex, w[3], "{at}");
                        let (a, b) = (f.looks, looks(w[2]));
                        assert_eq!(a.is_some(), b.is_some(), "{at}");
                        let (a, b) = (a.unwrap_or_default(), b.unwrap_or_default());
                        assert!(near(a.sky, b.sky) && near(a.left, b.left) && near(a.right, b.right) && near(a.floor, b.floor), "{at}\n{a:?}\n{b:?}");
                        compared += 1;
                    }
                    i += 1;
                }
            }
            "H" => {
                let rate: f64 = rest.parse().unwrap();
                let mut levels = Levels::default();
                for i in 0..60 {
                    let (now, calm) = (1000.0 + i as f64 / 20.0, i % 20 > 14);
                    if (25..33).contains(&i) {
                        levels.quiet(now);
                    } else {
                        let loud = if (40..50).contains(&i) || i > 57 { 0.0 } else { 0.02 + 0.01 * (i % 7) as f64 };
                        let tone = |hz: f64, n: f64, side: f64| (2.0 * std::f64::consts::PI * hz * n / rate + side).sin();
                        let side = |s: f64, k: f64| -> Vec<f64> {
                            (0..WINDOW).map(|n| k * loud * (tone(60.0 + 5.0 * i as f64, n as f64, 0.0) + 0.5 * tone(900.0 + 40.0 * i as f64, n as f64, s))).collect()
                        };
                        levels.feed(&side(0.0, 1.0), &side(1.0, 0.5), rate, now, calm);
                    }
                    let want: Vec<f64> = lines.next().unwrap()[2..].split(' ').map(|n| n.parse().unwrap()).collect();
                    let got = levels.bands.into_iter().chain([levels.left, levels.right, levels.thump, levels.music_for(now)]);
                    for (got, want) in got.zip(&want) {
                        assert!((got - want).abs() < 1e-9, "{rate} Hz, window {i}: {got} instead of {want}");
                    }
                    compared += 1;
                }
            }
            _ => panic!("a frame was not reached: {line}"),
        }
    }
    assert_eq!(scenes, tour::TOUR.len());
    assert!(compared > 500, "{compared}");
    println!("{compared} frames compared");
}

/// The pictures for the ambilight are slow: no edge of the screen, and so no lamp, changes much within a frame.
#[test]
fn no_test_picture_flashes() {
    let light = |cells: Vec<[u8; 3]>| cells.iter().flatten().map(|v| f64::from(*v)).sum::<f64>() / (cells.len() * 3 * 255) as f64;
    let edges = |grid: &Vec<Vec<[u8; 3]>>| {
        let column = |c: usize| light(grid.iter().map(|row| row[c]).collect());
        [light(grid[0].clone()), light(grid[picture::HEIGHT - 1].clone()), column(0), column(picture::WIDTH - 1), light(grid.concat())]
    };
    for name in picture::NAMES.into_iter().chain(["show"]) {
        let mut before: Option<[f64; 5]> = None;
        for frame in 0..30 * 70 {
            let (shown, grid) = picture::picture(name, f64::from(frame) / 30.0).unwrap();
            assert!(grid.len() == picture::HEIGHT && grid.iter().all(|row| row.len() == picture::WIDTH) && picture::NAMES.contains(&shown));
            let now = edges(&grid);
            if let Some(before) = before {
                let step = now.iter().zip(before).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                assert!(step < 0.05, "{name} changes by {step:.3} within a frame, at {frame}");
            }
            before = Some(now);
        }
    }
    assert!(picture::picture("strobe", 0.0).is_none());
    assert_eq!((picture::picture("show", 1.0).unwrap().0, picture::picture("show", 9.0).unwrap().0), ("orbit", "sides"));
}

#[test]
fn the_tour_ends() {
    let length: f64 = tour::TOUR.iter().map(|s| s.seconds).sum();
    assert_eq!(tour::at(0.0).unwrap().title, "Midday");
    assert_eq!(tour::at(length - 0.1).unwrap().title, "WASTED");
    assert!(tour::at(length).is_none());
}

/// Counted on the frames themselves: how often one light changes between red and blue, at every number of stars.
#[test]
fn police_stays_below_three_flashes_a_second() {
    for (wanted, gradient) in (0..=6).flat_map(|w| [(w, true), (w, false)]) {
        for x in [0.0, 0.3, 0.45, 1.0] {
            let leds = Leds::new(vec![Led { x, y: 0.5, device: 0 }]);
            let fx = Settings { gradient, ..Settings::default() };
            let (mut show, mut last, mut swaps, mut turns, mut before, mut rising) = (Show::default(), false, 0, 0, 0, true);
            for i in 0..600 {
                let f = show.frame(i as f64 / 60.0, Some(&Game { wanted, ..Game::NOON }), &fx, &leds, None, None);
                let [r, _, b, _] = f.colors[0];
                let (blue, light) = (b > r, i32::from(r) + i32::from(b));
                swaps += i32::from(blue != last);
                if light != before {
                    turns += i32::from((light > before) != rising);
                    rising = light > before;
                }
                (last, before) = (blue, light);
            }
            // two swaps, or getting brighter and darker, are one flash
            assert!(swaps <= 2 * 10 * 2 + 1, "{wanted} stars: {swaps} swaps in 10 s");
            assert!(turns <= 2 * 10 * 3, "{wanted} stars at {x}: {turns} turns of the light in 10 s");
        }
    }
}

fn everywhere(fx: &mut Settings) {
    for effect in ["sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning", "interior", "cash", "hit", "shots", "blasts", "character"] {
        assert!(fx.set(&format!("{effect}_at"), "pc, sky, lamps, floor"));
    }
}

fn keyboard() -> Leds {
    Leds::new((0..50).map(|i| Led { x: f64::from(i % 10) / 9.0, y: f64::from(i / 10) / 4.0, device: 0 }).collect())
}

#[test]
fn shades_give_many_colours_and_none_without() {
    let day = Game::NOON;
    for game in [Game { wanted: 3, ..day }, Game { health: 10, ..day }, Game { health: 0, ..day }, Game { hour: 20, ..day }, Game { hour: 23, ..day }, Game { swim: true, ..day },
        Game { fire: true, ..day }, Game { rain: 100, ..day }, Game { focus: true, ..day }, Game { interior: 4, ..day }, Game { vehicle: true, speed: 100, radio: 305, ..day }] {
        let count = |gradient| {
            let mut fx = Settings { gradient, sound: false, ..Settings::default() };
            everywhere(&mut fx);
            let mut show = Show::default();
            show.frame(0.0, Some(&Game::NOON), &fx, &keyboard(), None, None);
            show.frame(1.0, Some(&game), &fx, &keyboard(), None, None); // losing health flashes first
            let mut colors = show.frame(2.0, Some(&game), &fx, &keyboard(), None, None).colors;
            colors.sort();
            colors.dedup();
            colors.len()
        };
        assert!(count(true) > 4 && count(true) >= count(false), "{game:?}: {} {}", count(true), count(false));
    }
}

#[test]
fn each_brightness_has_its_own_part() {
    let level = |game: Game, set: &str, screen: Option<&Grid>| {
        let mut fx = Settings { ambilight: screen.is_some(), ..Settings::default() };
        everywhere(&mut fx);
        assert!(fx.set(set, "50"));
        let f = Show::default().frame(1.0, Some(&game), &fx, &keyboard(), None, screen);
        (f.looks.unwrap().left.unwrap().level, f.colors.iter().map(|c| u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2])).sum::<u32>())
    };
    let grid = vec![vec![[200, 40, 40]; 16]; 9];
    let (quiet, police) = (Game::NOON, Game { wanted: 5, ..Game::NOON });
    let same = "low_health_percent"; // changes nothing here
    let (room, pc) = level(quiet, same, None);
    assert_eq!(level(quiet, "normal_brightness", None).0, room / 2.0);
    assert!(level(quiet, "normal_brightness", None).1 < pc * 6 / 10);
    assert_eq!(level(quiet, "pc_brightness", None).0, room); // only the PC
    assert!(level(quiet, "pc_brightness", None).1 < pc * 6 / 10);
    assert_eq!(level(police, "normal_brightness", None), level(police, same, None)); // events stay as they are
    let (room, pc) = level(quiet, same, Some(&grid));
    assert_eq!(level(quiet, "normal_brightness", Some(&grid)), (room, pc));
    assert_eq!(level(quiet, "ambilight_brightness", Some(&grid)).0, room / 2.0);
    assert!(level(quiet, "ambilight_brightness", Some(&grid)).1 < pc * 6 / 10);
}

/// Every effect that has a switch can be tried, and trying it changes what the lights show.
#[test]
fn every_effect_can_be_tried() {
    let effects = ["police", "low_health", "hit", "escaped", "dead", "cash", "shots", "blasts", "character", "sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning",
        "interior", "sound", "sound_radio", "sound_indoors"];
    for effect in effects {
        let scenes = tour::trial(effect);
        let play = |on: bool| {
            let mut fx = Settings::default();
            assert!(fx.set(effect, "false"));
            if on {
                tour::trial_settings(effect, &mut fx);
            }
            let mut show = Show::trial();
            (0..400).map(|i| {
                let t = 1000.0 + f64::from(i) / 20.0;
                let s = tour::again(&scenes, t - 1000.0).unwrap();
                let levels = if s.music { Levels::synthetic(t) } else { Levels::default() };
                let f = show.frame(t, Some(&s.game), &fx, &keyboard(), Some(&levels), None);
                (f.looks, f.colors)
            }).collect::<Vec<_>>()
        };
        assert!(play(true) != play(false), "{effect}");
    }
    assert!(tour::trial("ambilight").is_empty() && tour::trial("calm").is_empty());
}

/// Every effect shows at the places chosen for it, and only there.
#[test]
fn effects_play_where_they_are_wanted() {
    let effects = ["police", "low_health", "hit", "escaped", "dead", "cash", "shots", "blasts", "character", "sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning", "interior", "sound"];
    for effect in effects {
        for (name, only) in [("pc", 0), ("ceiling", 1), ("lamps", 2), ("floor", 3)] {
            let play = |on: bool| {
                let mut fx = Settings::default();
                for other in effects {
                    assert!(fx.set(other, "false"));
                }
                tour::trial_settings(if on { effect } else { "nothing" }, &mut fx);
                assert!(fx.set(&format!("{effect}_at"), name));
                let (scenes, mut show, mut seen) = (tour::trial(effect), Show::trial(), [false; 4]);
                for i in 0..260 {
                    let t = 1000.0 + f64::from(i) / 20.0;
                    let s = tour::again(&scenes, t - 1000.0).unwrap();
                    let levels = if s.music { Levels::synthetic(t) } else { Levels::default() };
                    let f = show.frame(t, Some(&s.game), &fx, &keyboard(), Some(&levels), None);
                    let l = f.looks.unwrap();
                    let now = [f.colors.iter().any(|c| c[3] > 0), l.sky.is_some(), l.left.is_some() && l.right.is_some(), l.floor.is_some()];
                    (0..4).for_each(|p| seen[p] |= now[p]);
                }
                seen
            };
            assert_eq!(play(true), std::array::from_fn(|p| p == only), "{effect} at {name}");
            assert_eq!(play(false), [false; 4], "{effect} off");
        }
    }
}

#[test]
fn a_hit_is_bright_at_once_and_the_room_is_told_to_hurry() {
    let mut show = Show::default();
    let fx = Settings::default();
    let night = Game { hour: 23, ..Game::NOON };
    show.frame(10.0, Some(&night), &fx, &keyboard(), None, None);
    let f = show.frame(10.05, Some(&Game { health: 70, ..night }), &fx, &keyboard(), None, None);
    assert!(f.colors.iter().all(|c| c[0] == 255 && c[3] == 255));
    assert!(f.looks.unwrap().left.unwrap().flash);
    let after = show.frame(10.9, Some(&Game { health: 70, ..night }), &fx, &keyboard(), None, None);
    let left = after.looks.unwrap().left.unwrap();
    assert!(!left.flash && left.seconds <= 0.4); // no slow fade that washes it out
}

#[test]
fn a_device_is_tested_by_itself() {
    let row = |device| (0..20).map(move |i| Led { x: f64::from(i) / 19.0, y: 0.5, device });
    let leds = Leds::new(row(0).chain(row(1)).collect());
    let brightest = |t| {
        let colors = leds.check(Some(1), t);
        assert!(colors[..20].iter().all(|c| *c == [0, 0, 0, 255]) && colors[20..].iter().all(|c| c[3] == 255));
        (0..20).max_by_key(|i| colors[20 + i][..3].iter().map(|v| u32::from(*v)).sum::<u32>()).unwrap()
    };
    assert!(leds.check(None, 1.0).iter().all(|c| *c == [0, 0, 0, 255]));
    assert!(brightest(0.3) < brightest(1.5) && brightest(1.5) < brightest(2.7)); // the white light runs along
}

/// Somebody shoots without a break, is hit and has explosions around: never three bright flashes in a second.
#[test]
fn a_shootout_does_not_strobe() {
    for wanted in [0, 5] {
        let (mut fx, mut show) = (Settings { police: false, ..Settings::default() }, Show::default());
        everywhere(&mut fx);
        let (mut starts, mut was) = (vec![], false);
        for i in 0..1200 {
            let t = f64::from(i) / 60.0;
            let game = Game { hour: 23, wanted, shots: i.into(), health: 100 - i64::from(i / 20 % 2) * 20, blast: i / 25 % 2 == 1, ..Game::NOON };
            let bright = show.frame(t, Some(&game), &fx, &keyboard(), None, None).looks.unwrap().left.unwrap().flash;
            if bright && !was {
                starts.push(t);
            }
            was = bright;
        }
        assert!(starts.len() > 10);
        assert!(starts.windows(3).all(|w| w[2] - w[0] > 0.6), "{starts:?}");
        assert!(starts.windows(4).all(|w| w[3] - w[0] > 1.0), "{starts:?}");
    }
}

/// How bright the PC (its light in the middle) and a lamp are, 60 times a second, when shots fall at these moments.
fn shoot(times: &[f64], seconds: f64, base: Game, fx: &Settings) -> Vec<(f64, f64)> {
    let mut show = Show::default();
    (0..(seconds * 60.0) as i32).map(|i| {
        let t = f64::from(i) / 60.0;
        let game = Game { shots: times.iter().filter(|x| **x <= t).count() as i64, ..base };
        let f = show.frame(t, Some(&game), fx, &keyboard(), None, None);
        let c = f.colors[24]; // the world is dark there
        (f64::from(c[1]) * f64::from(c[3]) / 255.0, f.looks.unwrap().left.map_or(0.0, |l| l.level))
    }).collect()
}

/// When the light goes up by a tenth of the full brightness or more, after it went down as much.
fn rises(light: &[f64]) -> Vec<f64> {
    let (mut out, mut low, mut high, mut up) = (vec![], light[0], light[0], false);
    for (i, &l) in light.iter().enumerate() {
        (low, high) = (low.min(l), high.max(l));
        if !up && l - low > 25.0 {
            (up, high) = (true, l);
            out.push(i as f64 / 60.0);
        } else if up && high - l > 25.0 {
            (up, low) = (false, l);
        }
    }
    out
}

fn only_shots() -> Settings {
    let mut fx = Settings { sound: false, normal_brightness: 5.0, ..Settings::default() };
    assert!(fx.set("shots_strength", "100"));
    fx
}

#[test]
fn single_shots_flash_each_and_rapid_fire_is_one_light() {
    let night = Game { hour: 23, ..Game::NOON };
    let single: Vec<f64> = (0..8).map(|i| 1.0 + f64::from(i) * 0.45).collect();
    let seen = shoot(&single, 5.0, night, &only_shots());
    for (times, place) in [(rises(&seen.iter().map(|s| s.0).collect::<Vec<_>>()), "PC"), (rises(&seen.iter().map(|s| s.1).collect::<Vec<_>>()), "room")] {
        assert_eq!(times.len(), 8, "{place}: {times:?}");
        assert!(times.iter().zip(&single).all(|(seen, shot)| (0.0..0.04).contains(&(seen - shot))), "{place}: {times:?}"); // at once
    }
    // With stars as well
    let seen = shoot(&single, 5.0, Game { wanted: 5, ..night }, &only_shots());
    assert_eq!(rises(&seen.iter().map(|s| s.0).collect::<Vec<_>>()).len(), 8);
    let rapid: Vec<f64> = (0..40).map(|i| 1.0 + f64::from(i) * 0.1).collect();
    let seen = shoot(&rapid, 7.0, night, &only_shots());
    for place in [seen.iter().map(|s| s.0).collect::<Vec<_>>(), seen.iter().map(|s| s.1).collect()] {
        assert!(rises(&place).len() <= 2, "{:?}", rises(&place));
        assert!(place[85..290].iter().all(|l| (l - place[100]).abs() < 2.0) && place[100] > 45.0, "{:?}", &place[70..80]); // steady
        assert!(place[360] < 30.0, "{}", place[360]); // and off soon after the last shot
    }
    // They cover the police: nothing red or blue on the PC and in the room while somebody shoots
    let mut fx = only_shots();
    assert!(fx.set("police_at", "pc, sky, lamps, floor"));
    let (mut show, mut seen) = (Show::default(), [0; 2]);
    for i in 0..400 {
        let t = f64::from(i) / 60.0;
        let game = Game { wanted: 5, health: 20, shots: rapid.iter().filter(|x| **x <= t).count() as i64, ..night };
        let f = show.frame(t, Some(&game), &fx, &keyboard(), None, None);
        let l = f.looks.unwrap();
        let police = |c: [u8; 3]| c == [255, 0, 0] || c == [0, 0, 255];
        let (pc, room) = (f.colors.iter().filter(|c| c[0].max(c[2]) > 20 && c[1] < c[0].max(c[2]) / 3).count(), [l.sky, l.left, l.right, l.floor].into_iter().flatten().filter(|l| police(l.color)).count());
        if (1.02..4.9).contains(&t) {
            assert_eq!((pc, room), (0, 0), "{t}");
        } else if !(1.0..5.5).contains(&t) {
            assert_eq!(room, 4, "{t}"); // and they are back
            seen[usize::from(t > 5.0)] += usize::from(pc > 5);
        }
    }
    assert!(seen.iter().all(|frames| *frames > 40), "{seen:?}");
}

/// Shots at any moments: never more than three flashes within a second.
#[test]
fn no_way_of_shooting_strobes() {
    let night = Game { hour: 23, ..Game::NOON };
    let mut seed = 7_u32;
    for round in 0..60_i64 {
        let mut t = 0.5;
        let times: Vec<f64> = std::iter::from_fn(|| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            t += [0.08, 0.2, 0.35, 0.39, 0.41, 0.6][if round < 12 { round as usize / 2 } else { (seed >> 16) as usize % 6 }];
            (t < 12.0).then_some(t)
        }).collect();
        let seen = shoot(&times, 13.0, Game { wanted: round % 2 * 5, ..night }, &only_shots());
        for place in [seen.iter().map(|s| s.0).collect::<Vec<_>>(), seen.iter().map(|s| s.1).collect()] {
            let rises = rises(&place);
            assert!(rises.windows(4).all(|w| w[3] - w[0] >= 1.0), "{round}: {rises:?}");
        }
    }
}

/// The strength counts for the PC and the room, and only for its own effect.
#[test]
fn shots_and_explosions_are_as_strong_as_chosen() {
    for (key, game) in [("shots_strength", Game { hour: 23, shots: 1, ..Game::NOON }), ("blasts_strength", Game { hour: 23, blast: true, ..Game::NOON })] {
        for gradient in [true, false] {
            let play = |key: &str, percent: &str| {
                let (mut fx, mut show) = (Settings { gradient, ..Settings::default() }, Show::default());
                everywhere(&mut fx);
                assert!(fx.set("shots_strength", "100") && fx.set(key, percent));
                show.frame(10.0, Some(&Game { shots: 0, blast: false, ..game }), &fx, &keyboard(), None, None);
                let f = show.frame(10.02, Some(&game), &fx, &keyboard(), None, None);
                (f.looks.unwrap().left.unwrap().level, f.colors.iter().map(|c| u32::from(c[0]) * u32::from(c[3])).sum::<u32>())
            };
            let (full, weak) = (play(key, "100"), play(key, "20"));
            assert!(weak.0 < full.0 * 0.5 && weak.1 < full.1, "{key} {gradient}: {weak:?} {full:?}");
            let other = if key == "shots_strength" { "blasts_strength" } else { "shots_strength" };
            assert_eq!(play(other, "20"), full, "{key} {gradient}");
        }
    }
}

#[test]
fn a_black_picture_puts_everything_out() {
    let (fx, mut show) = (Settings::default(), Show::default());
    let on = Game { wanted: 3, ..Game::NOON };
    let f = show.frame(1.0, Some(&Game { black: true, ..on }), &fx, &keyboard(), None, None);
    let l = f.looks.unwrap();
    assert!([l.sky, l.left, l.right, l.floor].into_iter().flatten().all(|l| l.level == 0.0 && !l.flash) && l.sky.is_some());
    assert!(f.colors.iter().all(|c| *c == [0, 0, 0, 255]));
    let f = show.frame(1.1, Some(&on), &fx, &keyboard(), None, None);
    assert!(f.looks.unwrap().left.unwrap().level > 100.0 && f.colors.iter().any(|c| c[0] > 0));
}

/// The other one has less health and more money: that is neither a hit nor a gain. Their colour waits for the picture.
#[test]
fn a_change_of_character_is_no_hit() {
    use vice_lights_core::game::{JASON, LUCIA};
    let (fx, mut show) = (Settings::default(), Show::default());
    let mut name = |t: f64, game: Game| show.frame(t, Some(&game), &fx, &keyboard(), None, None).name;
    let (jason, lucia) = (Game { character: JASON, ..Game::NOON }, Game { character: LUCIA, health: 60, cash: 900, ..Game::NOON });
    assert_eq!(name(1.0, jason), "normal");
    assert_eq!(name(2.0, Game { switching: true, ..jason }), "character");
    assert_eq!(name(4.0, Game { black: true, ..lucia }), "black");
    assert_eq!(name(6.0, Game { black: true, ..lucia }), "black");
    assert_eq!(name(8.0, lucia), "character");
    assert_eq!(name(11.0, lucia), "normal");
}

/// Damage and jumps show over the screen's colours, on the PC as well; flying is only seen where nothing else plays.
#[test]
fn what_happens_to_the_vehicle_shows() {
    let grid = vec![vec![[40, 200, 40]; 16]; 9];
    let drive = Game { vehicle: true, speed: 90, engine: 100, height: 0, ..Game::NOON };
    // the last picture of some seconds with the same values
    let after = |seconds: usize, game: Game, screen: Option<&Grid>| {
        let (fx, mut show) = (Settings { ambilight: screen.is_some(), ..Settings::default() }, Show::default());
        let f = (0..=seconds * 20).map(|i| show.frame(10.0 + i as f64 / 20.0, Some(&game), &fx, &keyboard(), None, screen)).last().unwrap();
        (f.looks.unwrap(), f.colors)
    };
    for screen in [None, Some(&grid)] {
        let quiet = after(2, drive, screen);
        assert_eq!(after(2, Game { engine: 60, ..drive }, screen), quiet);
        assert_eq!(after(2, Game { engine: 5, vehicle: false, ..drive }, screen).1, quiet.1);
        let (room, pc) = after(2, Game { engine: 5, ..drive }, screen);
        assert!(room.floor != quiet.0.floor && room.sky == quiet.0.sky && pc != quiet.1);
        let jump = after(2, Game { air: true, ..drive }, screen);
        assert!(jump.0 != quiet.0 && jump.1 != quiet.1);
        assert_eq!(after(8, Game { air: true, ..drive }, screen), after(8, drive, screen)); // a helicopter
        let flying = after(8, Game { air: true, height: 80, ..drive }, screen);
        assert_eq!(flying == after(8, drive, screen), screen.is_some());
        assert_eq!(after(8, Game { height: 80, ..drive }, screen), after(8, drive, screen)); // a boat over deep water
    }
}

/// The settings as they are, and the stars switched on.
fn starry() -> Settings {
    Settings { star_keys: true, ..Settings::default() }
}

#[test]
fn the_stars_on_f1_to_f6_follow_what_the_police_know() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    use vice_lights_core::show::Show;
    let leds = Leds::new((0..8).map(|i| Led { x: f64::from(i) / 7.0, y: 0.0, device: 0 }).collect()).with_star_keys((1..7).collect());
    let fx = starry();
    let mut show = Show::default();
    let mut at = |t: f64, wanted: i64, info: i64| {
        let game = Game { wanted, info, ..Game::NOON };
        show.frame(t, Some(&game), &fx, &leds, None, None).colors
    };
    let grey = |c: [u8; 4]| c == [90, 90, 90, 255];
    let (white, dim, empty) = ([255, 255, 255, 255], [6, 6, 6, 255], [0, 0, 0, 255]);
    let first = at(1.0, 2, 1);
    assert!(grey(first[1]) && first[1] == first[2]);
    assert_eq!((first[3], first[6]), (empty, empty));
    assert_eq!(at(1.1, 2, 0)[1], white);
    assert_eq!((at(2.0, 2, 1)[1], at(2.6, 2, 1)[1]), ([90, 90, 90, 255], dim)); // flashes after they saw the player
    assert_eq!(at(3.0, 6, 0)[6], white);
    assert_eq!(at(3.1, 6, -1)[1], white); // one failed reading changes nothing
    assert_eq!(at(5.0, 6, -1)[1], [255, 190, 0, 255]);
    assert_ne!(at(6.0, 0, -1)[3], empty);
    assert!(grey(at(7.0, 1, -1)[1])); // the stars were told first
    assert!((0..60).all(|i| grey(at(7.5 + f64::from(i) * 0.05, 1, 1)[1]))); // a new chase starts grey again, and still
}

#[test]
fn red_and_hollow_stars_need_what_the_police_know() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let mut fx = starry();
    let star = |fx: &Settings, game: Game| Show::default().frame(1.0, Some(&game), fx, &leds, None, None).colors;
    let (red, empty) = ([255, 0, 0, 255], [0, 0, 0, 255]);
    let heat = Game { heat: 3, known: 3, ..Game::NOON };
    let colors = star(&fx, heat);
    assert_eq!((colors[0], colors[2], colors[3]), (red, red, empty));
    let dark = star(&fx, Game { known: 0, ..heat })[0];
    assert!((12..=90).contains(&dark[0]) && dark[1..] == [0, 0, 255], "{dark:?}"); // and breathes
    assert_eq!(star(&fx, Game { known: -1, ..heat })[0], red);
    let chase = Game { wanted: 2, info: 1, ..Game::NOON };
    let c = star(&fx, Game { heat: 1, known: 0, ..chase })[0];
    assert!((8..=44).contains(&c[0]) && c[0] == c[2], "{c:?}"); // and breathes
    // where it cannot be read, and once they know something, it is grey
    for game in [chase, Game { heat: 1, known: -1, ..chase }, Game { heat: 1, known: 2, ..chase }] {
        assert_eq!(star(&fx, game)[0], [90, 90, 90, 255]);
    }
    assert_eq!(star(&fx, Game { heat: 6, info: 0, ..chase })[2], empty); // the stars count while there are some
    assert!(fx.set("star_heat", "false"));
    assert_eq!(star(&fx, heat), star(&fx, Game::NOON));
}

#[test]
fn every_test_shows_its_own_effect_only() {
    use vice_lights_core::effects::{CLEAR, Led, Leds, Rgba};
    // six star keys and another one
    let leds = Leds::new((0..7).map(|i| Led { x: f64::from(i) / 6.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let seen_on = |effect: &str, leds: &Leds| -> Vec<Vec<Rgba>> {
        let scenes = tour::trial(effect);
        let mut fx = Settings::default();
        tour::trial_settings(effect, &mut fx);
        let mut show = Show::trial();
        let total: f64 = scenes.iter().map(|s| s.seconds).sum();
        // twice round, for the second must look like the first
        (0..(total * 40.0) as i32).map(|i| f64::from(i) / 20.0).map(|t| show.frame(t, Some(&tour::again(&scenes, t).unwrap().game), &fx, leds, None, None).colors).collect()
    };
    let seen = |effect: &str| seen_on(effect, &leds);
    let (off, white, red) = ([0, 0, 0, 255], [255; 4], [255, 0, 0, 255]);
    let lit = |frame: &Vec<Rgba>, color: Rgba| (0..6).take_while(|&i| frame[i] == color).count();
    let stars = seen("star_keys");
    let (first, second) = stars.split_at(stars.len() / 2);
    for half in [first, second] {
        for count in 1..=6 {
            assert!(half.iter().any(|f| lit(f, white) == count && f[count..6].iter().all(|c| *c == off)), "{count} stars");
        }
        for state in [[8, 8, 8, 255], [44, 44, 44, 255], [90, 90, 90, 255], [6, 6, 6, 255]] {
            assert!(half.iter().any(|f| lit(f, state) == 6), "{state:?}");
        }
    }
    assert!(stars.iter().all(|f| f[6] == CLEAR), "nothing behind the stars");
    assert!(stars.iter().all(|f| f[0][0].abs_diff(f[0][2]) < 5), "no red among them");
    let heat = seen("star_heat");
    for count in 1..=6 {
        assert!(heat.iter().any(|f| lit(f, red) == count));
    }
    assert!(heat.iter().any(|f| f[5][0] >= 88 && f[5][0] <= 90) && heat.iter().any(|f| f[5] != off && f[5][0] == 12));
    assert!(heat.iter().all(|f| f[6] == CLEAR && f[..6].iter().all(|c| c[1] == 0 && c[2] == 0)));
    // the others go over F1 to F6 as over every key
    for effect in ["police", "escaped", "low_health"] {
        assert_eq!(seen(effect), seen_on(effect, &Leds::new((0..7).map(|i| Led { x: f64::from(i) / 6.0, y: 0.0, device: 0 }).collect())));
    }
}

#[test]
fn the_first_star_shows_before_the_game_counts_one() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let star = |game: Game| Show::default().frame(1.5, Some(&game), &starry(), &leds, None, None).colors;
    let off = [0, 0, 0, 255];
    // an officer watches and has not called it in: one star flashes, or is steady without flashes
    let fx = starry();
    let show_at = |fx: &Settings, game: Game, t: f64| Show::default().frame(t, Some(&game), fx, &leds, None, None).colors;
    let flashes: Vec<_> = (0..12).map(|i| show_at(&fx, Game { alert: 1, ..Game::NOON }, f64::from(i) / 6.0 + 0.01)).collect();
    assert!(flashes.iter().all(|c| c[1] == off && [[255; 4], [12, 12, 14, 255]].contains(&c[0])));
    assert!(flashes.iter().any(|c| c[0][0] == 255) && flashes.iter().any(|c| c[0][0] == 12));
    assert_eq!(show_at(&Settings { calm: true, ..fx.clone() }, Game { alert: 1, ..Game::NOON }, 1.0)[0], [150, 150, 165, 255]);
    // hollow and grey have as many as there are, and stars that are left without a chase show nothing
    assert_eq!(star(Game { alert: 3, known: 0, ..Game::NOON })[..3], [[44, 44, 44, 255], [44, 44, 44, 255], off]);
    let left = |alert: i64| show_at(&Settings { police: false, ..fx.clone() }, Game { wanted: 1, info: 0, alert, heat: 0, ..Game::NOON }, 1.5);
    assert_eq!((left(-1)[0], left(2)[0], left(-1)[1]), ([255; 4], [255; 4], off));
    assert_ne!(left(0)[1], off);
    assert_eq!(star(Game { wanted: 1, info: 0, alert: 0, heat: 2, known: 1, ..Game::NOON })[..3], [[255, 0, 0, 255], [255, 0, 0, 255], off]);
    let called = star(Game { alert: 2, ..Game::NOON });
    assert_eq!((called[0], called[1]), ([90, 90, 90, 255], off));
    assert_eq!(star(Game { alert: 2, known: 0, ..Game::NOON })[..2], [[44, 44, 44, 255], off]);
    // grey as long as they look for him, red only afterwards
    assert_eq!(star(Game { alert: 2, heat: 2, known: 1, ..Game::NOON })[..2], [[90, 90, 90, 255], off]);
    assert_eq!(star(Game { alert: 0, heat: 2, known: 1, ..Game::NOON })[..3], [[255, 0, 0, 255], [255, 0, 0, 255], off]);
    assert_eq!(star(Game { alert: 2, wanted: 3, info: 0, ..Game::NOON })[2], [255; 4]);
    assert_eq!(star(Game { alert: 0, heat: 0, ..Game::NOON }), star(Game::NOON));
}

#[test]
fn who_was_seen_flashes_and_is_never_hollow_again() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let (mut show, fx) = (Show::default(), starry());
    let mut star = |t: f64, info: i64| show.frame(t, Some(&Game { wanted: 2, info, heat: 2, known: 0, ..Game::NOON }), &fx, &leds, None, None).colors[0];
    assert_eq!((star(1.5, 1), star(1.6, 0)), ([44, 44, 44, 255], [255; 4]));
    assert_eq!((star(2.0, 1), star(2.6, 1)), ([90, 90, 90, 255], [6, 6, 6, 255]));
}

#[test]
fn the_stars_are_those_the_game_draws_where_it_says_so() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let fx = starry();
    let mut show = Show::default();
    let mut t = 0.0;
    // two seconds of it: every colour the first key had after the first moment, and how many keys were lit
    let mut star = |game: Game| {
        let (mut all, mut lit) = (vec![], 0);
        for i in 0..40 {
            t += 0.05;
            let colors = show.frame(t, Some(&game), &fx, &leds, None, None).colors;
            if i > 2 && !all.contains(&colors[0]) {
                all.push(colors[0]);
            }
            lit = colors.iter().filter(|c| c[..3] != [0, 0, 0]).count();
        }
        (all, lit)
    };
    let (white, grey, red) = ([255; 4], [90, 90, 90, 255], [255, 0, 0, 255]);
    let game = |screen: i64, count: i64| Game { screen, count, ..Game::NOON };
    let breathes = |(all, lit): (Vec<[u8; 4]>, usize), low: u8, high: u8| all.len() > 10 && all.iter().all(|c| (low..=high).contains(&c[0])) && lit == 2;
    // whatever the rest says, which comes later or is wrong, and in the order of a chase
    assert_eq!(star(Game { alert: 2, known: 2, ..game(1, 2) }), (vec![grey], 2));
    assert_eq!(star(Game { alert: 2, known: 0, ..game(1, 2) }), (vec![grey], 2)); // for an icon that is not read
    assert!(breathes(star(Game { alert: 2, wanted: 1, info: 1, known: 0, ..game(6, 2) }), 8, 44));
    assert_eq!(star(Game { wanted: 1, info: 1, alert: 2, ..game(2, 3) }), (vec![white], 3));
    assert_eq!(star(Game { wanted: 2, info: 0, known: 3, alert: 3, ..game(1, 2) }), (vec![grey], 2)); // out of sight
    let (mut away, _) = star(Game { wanted: 2, info: 1, known: 3, alert: 3, ..game(4, 2) });
    away.sort();
    assert_eq!(away, [[6, 6, 6, 255], grey]);
    assert_eq!(star(Game { wanted: 1, info: 0, alert: 0, heat: 3, known: 1, ..game(3, 2) }), (vec![red], 2));
    assert_eq!(star(Game { heat: 2, known: 2, ..game(5, 2) }), (vec![white], 2));
    assert!(breathes(star(Game { heat: 3, known: 0, ..game(3, 2) }), 12, 90));
    let nothing = star(Game { wanted: 1, info: 0, alert: 0, heat: 3, ..game(0, -1) }).0;
    assert!(!nothing.contains(&white) && !nothing.contains(&red));
    assert_eq!(star(Game { alert: 1, ..game(0, -1) }).0.len(), 2); // an officer watches
    // where it does not say how many, by the rest
    assert_eq!(star(Game { alert: 3, ..game(1, -1) }).1, 2);
    // shortly before the heat ends the red ones flash, full or hollow
    let mut full = star(Game { known: 2, blink: true, ..game(3, 1) }).0;
    let mut faint = star(Game { known: 0, blink: true, ..game(3, 1) }).0;
    full.sort();
    faint.sort();
    assert_eq!((full, faint), (vec![[14, 0, 0, 255], red], vec![[3, 0, 0, 255], [80, 0, 0, 255]]));
    // and so do white ones
    let mut full = star(Game { info: 0, blink: true, ..game(2, 2) }).0;
    let mut faint = star(Game { known: 0, blink: true, ..game(6, 2) }).0;
    full.sort();
    faint.sort();
    assert_eq!((full, faint), (vec![[12, 12, 14, 255], white], vec![[2, 2, 2, 255], [44, 44, 44, 255]]));
    // without flashes
    let calm = Settings { calm: true, ..starry() };
    let still = |game: Game| (0..20).map(|i| Show::default().frame(f64::from(i) / 10.0, Some(&game), &calm, &leds, None, None).colors[0]).all(|c| c == grey || c == red);
    assert!((0..20).all(|i| Show::default().frame(f64::from(i) / 10.0, Some(&Game { blink: true, ..game(2, 1) }), &calm, &leds, None, None).colors[0] == white));
    assert!(still(Game { known: 3, blink: true, ..game(3, 1) }) && still(Game { known: 3, ..game(4, 1) }) && still(Game { known: 3, ..game(5, 1) }));
}

/// The same with the arrest.
fn catching() -> Settings {
    Settings { busted: true, ..starry() }
}

#[test]
fn who_is_caught_sees_the_lights_freeze_the_bars_close_and_blue() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = || Leds::new((0..24).map(|i| Led { x: f64::from(i) / 23.0, y: 0.5, device: 0 }).collect()).with_star_keys((0..6).collect());
    let fx = catching();
    let chase = Game { health: 200, max_health: 200, screen: 2, count: 3, wanted: 3, info: 0, alert: 4, ..Game::NOON };
    let (hands, caught) = (Game { arrest: 1, ..chase }, Game { arrest: 2, ..chase });
    let free = Game { screen: 0, count: -1, wanted: 0, info: -1, alert: 0, ..chase };
    type Seen = Vec<(f64, String, Vec<[u8; 4]>)>;
    let play = |fx: &Settings, scenes: &[(f64, Game)]| -> Seen {
        let (mut show, mut t, mut all) = (Show::default(), 0.0, vec![]);
        for (seconds, game) in scenes {
            for _ in 0..(seconds * 20.0) as i32 {
                let f = show.frame(t, Some(game), fx, &leds(), None, None);
                all.push((t, f.name, f.colors));
                t += 0.05;
            }
        }
        all
    };
    let names = |seen: &Seen| {
        let mut all: Vec<String> = seen.iter().map(|s| s.1.clone()).collect();
        all.dedup();
        all
    };
    let seen = play(&fx, &[(5.0, chase), (4.0, hands), (9.0, caught), (8.0, free)]);
    assert_eq!(names(&seen), ["police x3", "arrest", "busted", "normal"]); // and no green wave
    let at = |since: f64| &seen[((9.0 + since) * 20.0).round() as usize].2;
    let is = |c: [u8; 4]| match c {
        [r, 0..=20, 0..=20, _] if r > 25 => 'r',
        [0..=20, 0..=60, b, _] if b > 15 => 'b',
        [200..=255, 200..=255, 200..=255, _] => 'w',
        [0..=5, 0..=5, 0..=5, _] => '-',
        _ => '?',
    };
    let line = |since: f64| at(since).iter().map(|c| is(*c)).collect::<String>();
    // as long as they arrest him: fast, six changes a second
    let (rb, br) = ("rrrrrrbbbbbbrrrrrrbbbbbb", "bbbbbbrrrrrrbbbbbbrrrrrr");
    for from in [0.0, 1.0, 3.0] {
        assert_eq!([0.05, 0.25, 0.4, 0.6].map(|since| line(from - 4.0 + since)), [rb, br, rb, br], "{from}");
    }
    // they have him: still at once, and then the bars
    assert_eq!([line(0.0), line(0.35), line(0.7)], [rb; 3]);
    let (half, all) = (line(1.5), line(2.6));
    assert!(half.starts_with("w") && half.contains("rr") && half.contains("bb"), "{half}");
    // red and blue stay behind them
    assert!(all.chars().filter(|c| *c == 'w').count() >= 8 && all.contains("wr") && all.contains("wb") && !all.contains('-'), "{all}");
    assert_eq!([line(6.0), line(8.9)], ["b".repeat(24), "b".repeat(24)]);
    let long = |seen: &Seen, name: &str| seen.iter().filter(|s| s.1 == name).count() as f64 / 20.0;
    // said for a moment only, all of it plays; also without the first part, and if the game never says that they have him
    for scenes in [vec![(5.0, chase), (2.0, hands), (0.3, caught), (20.0, free)], vec![(5.0, chase), (0.3, caught), (20.0, free)], vec![(5.0, chase), (2.0, hands), (20.0, free)]] {
        let short = play(&fx, &scenes);
        assert_eq!(names(&short).last().unwrap(), "normal");
        assert!(!names(&short).contains(&"escaped".to_string()));
        assert!((6.0..8.0).contains(&long(&short, "busted")), "{}", long(&short, "busted"));
    }
    // said for ever, it ends, and not again
    let ever = play(&fx, &[(5.0, chase), (90.0, Game { arrest: 2, ..free })]);
    assert_eq!(names(&ever), ["police x3", "arrest", "busted", "normal"]);
    assert!((2.0..2.1).contains(&long(&ever, "arrest"))); // the game says it only once they have him: the fast part plays all the same
    let ever = play(&fx, &[(5.0, chase), (90.0, Game { arrest: 1, ..free })]);
    assert_eq!(names(&ever), ["police x3", "arrest", "normal"]);
    // as in a real arrest: both at once, 7.5 seconds, and all of it plays before the picture goes black
    let real = play(&fx, &[(5.0, chase), (7.5, Game { arrest: 2, ..free }), (2.0, free)]);
    let line = |since: f64| real[((5.0 + since) * 20.0).round() as usize].2.iter().map(|c| is(*c)).collect::<String>();
    assert_eq!([0.05, 0.25, 0.4, 0.6, 0.75, 1.75].map(line), [rb, br, rb, br, rb, rb]);
    assert!(line(4.6).contains("wr") && line(7.1) == "b".repeat(24), "{} {}", line(4.6), line(7.1));
    // he runs: the chase is back at once, without bars, and getting away counts again
    let runs = play(&fx, &[(5.0, chase), (2.0, hands), (3.0, chase), (8.0, free)]);
    assert_eq!(names(&runs), ["police x3", "arrest", "police x3", "escaped", "normal"]);
    assert_eq!(long(&runs, "arrest"), 2.0);
    // a second arrest later on
    let twice = play(&fx, &[(5.0, chase), (2.0, hands), (2.0, chase), (2.0, hands), (8.0, caught), (4.0, free), (3.0, chase), (2.0, hands), (3.0, caught)]);
    assert_eq!(names(&twice), ["police x3", "arrest", "police x3", "arrest", "busted", "normal", "police x3", "arrest", "busted"]);
    // stars that are left for a while after it are no new chase, and the next one is not touched by it
    let left = Game { arrest: 0, ..chase };
    let stale = play(&fx, &[(5.0, chase), (2.0, hands), (7.0, caught), (0.4, free), (2.0, left), (10.0, free), (4.0, chase), (6.0, free)]);
    assert_eq!(names(&stale).iter().filter(|n| *n == "escaped").count(), 1, "{:?}", names(&stale));
    assert!(stale.iter().all(|s| s.1 != "escaped" || s.0 > 30.0));
    let next = play(&fx, &[(5.0, chase), (3.0, free), (8.0, Game { arrest: 2, ..free }), (4.0, free), (4.0, chase), (6.0, free)]);
    assert_eq!(names(&next).iter().filter(|n| *n == "escaped").count(), 2, "{:?}", names(&next)); // said too late: only the wave of that one plays
    // the wave began before the game said it
    let late = play(&fx, &[(5.0, chase), (1.5, free), (9.0, Game { arrest: 2, ..free })]);
    assert_eq!(names(&late), ["police x3", "escaped", "arrest", "busted"]);
    // switched off: neither, and dead is dead
    let off = Settings { busted: false, ..catching() };
    assert_eq!(names(&play(&off, &[(5.0, chase), (3.0, hands), (9.0, caught), (8.0, free)])), ["police x3", "normal"]);
    assert_eq!(names(&play(&fx, &[(5.0, chase), (2.0, hands), (9.0, Game { health: 0, ..hands })])), ["police x3", "arrest", "dead"]);
    // without flashes nothing changes sides
    let calm = play(&Settings { calm: true, ..catching() }, &[(2.0, hands), (0.7, caught)]);
    assert!(calm.iter().all(|s| is(s.2[0]) == 'r' && is(s.2[23]) == 'b'));
}

fn names_dead(show: &mut Show, leds: &vice_lights_core::effects::Leds, fx: &Settings) -> Vec<String> {
    use vice_lights_core::game::Game;
    let alive = Game { health: 200, max_health: 200, screen: 2, count: 2, wanted: 2, ..Game::NOON };
    let scenes = [alive, Game { health: 0, screen: 0, count: -1, ..alive }, Game { screen: 0, count: -1, wanted: 0, ..alive }];
    (0..180).map(|i| show.frame(f64::from(i) / 20.0, Some(&scenes[i as usize / 60]), fx, leds, None, None).name).collect()
}

#[test]
fn the_police_lights_end_with_the_chase() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..4).map(|i| Led { x: f64::from(i) / 3.0, y: 0.5, device: 0 }).collect());
    let fx = Settings::default();
    let mut show = Show::default();
    let mut names = |from: f64, to: f64, game: Game| {
        let game = Game { health: 200, max_health: 200, ..game };
        let mut all: Vec<String> = vec![];
        for i in (from * 20.0) as i32..(to * 20.0) as i32 {
            let name = show.frame(f64::from(i) / 20.0, Some(&game), &fx, &leds, None, None).name;
            if all.last() != Some(&name) {
                all.push(name);
            }
        }
        all
    };
    let left = Game { wanted: 1, info: 1, alert: 0, ..Game::NOON };
    assert_eq!(names(0.0, 5.0, Game { wanted: 1, info: 0, alert: 2, ..Game::NOON }), ["police x1"]);
    assert_eq!(names(5.0, 5.8, left), ["police x1"]); // a gap does not end it
    assert_eq!(names(5.8, 7.0, Game { alert: 2, ..left }), ["police x1"]);
    assert_eq!(names(7.0, 20.0, left), ["police x1", "escaped", "normal"]);
    assert_eq!(names(20.0, 25.0, Game::NOON), ["normal"]); // no second wave once the count is gone, too
    // where the chase is not read, all is as before
    assert_eq!(names(25.0, 40.0, Game { alert: -1, ..left }), ["police x1"]);
    assert_eq!(names(40.0, 45.0, Game::NOON), ["escaped", "normal"]);
    // what the game draws says it as well
    assert_eq!(names(45.0, 50.0, Game { alert: 2, screen: 1, ..left }), ["police x1"]);
    assert_eq!(names(50.0, 56.0, Game { alert: 2, screen: 3, heat: 1, ..left }), ["police x1", "escaped", "normal"]);
    // and it begins with them, before the game counts one
    let drawn = |screen: i64, count: i64| Game { screen, count, ..Game::NOON };
    assert_eq!(names(56.0, 60.0, drawn(2, 1)), ["police x1"]);
    assert_eq!(names(60.0, 64.0, Game { wanted: 1, info: 1, ..drawn(1, 2) }), ["police x2"]);
    assert_eq!(names(64.0, 68.0, Game { wanted: 2, info: 1, ..drawn(4, 2) }), ["police x2"]);
    assert_eq!(names(68.0, 68.5, Game { wanted: 2, ..drawn(0, -1) }), ["police x2"]); // a gap
    assert_eq!(names(68.5, 70.0, Game { wanted: 2, ..drawn(2, 2) }), ["police x2"]);
    assert_eq!(names(70.0, 80.0, Game { wanted: 2, ..drawn(0, -1) }), ["police x2", "escaped", "normal"]);
    assert_eq!(names(80.0, 84.0, Game { heat: 2, ..drawn(5, 2) }), ["normal"]); // not for the heat, also not while an officer looks
    assert_eq!(names(84.0, 86.0, Game { wanted: 2, ..drawn(3, 2) }), ["normal"]);
    assert_eq!(names(86.0, 88.0, drawn(1, 0)), ["police x1"]);
    assert_eq!(names(88.0, 90.0, drawn(6, 0)), ["police x1"]);
    // who dies did not get away
    assert!(!names_dead(&mut Show::default(), &leds, &fx).contains(&"escaped".to_string()));
}

/// Somebody saw something: the star flashes on F1 as on the screen, and nothing else is a chase yet, nor an escape after it.
#[test]
fn a_star_that_flashes_before_the_chase_shows_on_f1_only() {
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let mut fx = Settings { star_keys: true, ..Settings::default() };
    everywhere(&mut fx);
    let keys: Vec<usize> = leds.star_keys().to_vec();
    let mut show = Show::default();
    let mut seen = std::collections::BTreeSet::new();
    let quiet = Game { screen: 0, count: 0, alert: 0, heat: 0, known: 0, ..Game::NOON };
    for i in 0..200 {
        let now = 50.0 + i as f64 / 20.0;
        let flashes = (40..140).contains(&i);
        let game = if flashes { Game { screen: 7, blink: true, ..quiet } } else { quiet };
        let frame = show.frame(now, Some(&game), &fx, &leds, None, None);
        assert_eq!(frame.name, "normal", "{i}"); // no police lights, no green wave
        if flashes {
            seen.insert(frame.colors[keys[0]]);
            assert!(keys[1..6].iter().all(|k| frame.colors[*k] == [0, 0, 0, 255]));
        }
    }
    assert!(seen.len() == 2 && seen.contains(&[255, 255, 255, 255]), "{seen:?}");
    // then it becomes a real one
    let frame = show.frame(61.0, Some(&Game { wanted: 1, screen: 2, count: 1, alert: 2, info: 0, ..quiet }), &fx, &leds, None, None);
    assert!(frame.name.starts_with("police") && frame.colors[keys[0]] == [255, 255, 255, 255]);
}
