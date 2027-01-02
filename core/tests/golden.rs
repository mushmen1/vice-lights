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
    Look { color: [v[0] as u8, v[1] as u8, v[2] as u8], level: v[3], seconds: v[4], fire: v[5] == 1.0, flash: false, shades: None, lamps: None }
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
                assert_eq!(Some(Game { info: -1, ..s.game }), game(parts[3]), "{}", s.title);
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
                // it knew only the equalizer
                vice_lights_core::signature::VENUES.iter().for_each(|club| assert!(fx.set(club, "equalizer")));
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
                            let sound = k.starts_with("sound");
                            let at = if sound { &mut fx.sound_radio_at } else { &mut fx.ambilight_at };
                            let left = if k.ends_with("_pc") { "sky, lamps, floor" } else if at.has(Places::PC) { "pc" } else { "" };
                            let both = off && k.ends_with("_pc") && !at.has(Places::ROOM);
                            if off {
                                assert!(Settings::default().set("sound_radio_at", left));
                                *at = Value::read(if both { "" } else { left }).unwrap();
                                if sound {
                                    fx.sound_indoors_at = fx.sound_radio_at; // they were one
                                }
                            }
                        }
                        _ => assert!(fx.set(k, v), "{k}={v}"),
                    }
                }
            }
            "G" => {
                let v: Vec<&str> = rest.splitn(4, ' ').collect();
                let (game, screen) = (game(v[3]), grid(v[2].parse().unwrap()));
                // to that version every interior could be a club
                let game = game.map(|g| Game { interior_name: if g.interior > 0 { vice_lights_core::game::CLUBS[0] } else { 0 }, ..g });
                for _ in 0..v[0].parse::<usize>().unwrap() {
                    let now = 1000.0 + i as f64 / 20.0;
                    let levels = if v[1] == "1" { Levels::synthetic(now) } else { Levels::default() };
                    let f = show.frame(now, game.as_ref(), &fx, &leds, Some(&levels), screen.as_ref());
                    if let Some(want) = lines.next_if(|l| l.starts_with(&format!("O {i} "))) {
                        let w: Vec<&str> = want.split('|').collect();
                        let at = format!("{play}, frame {i}, {game:?}, {fx:?}");
                        if f.name == "paused" {
                            assert_eq!(w[1], "off", "{at}"); // it went out in a pause
                            i += 1;
                            continue;
                        }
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
    let effects = ["police", "low_health", "hit", "escaped", "dead", "busted", "cash", "shots", "blasts", "character", "sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning",
        "interior", "sound", "sound_radio", "sound_indoors"];
    for effect in effects {
        let scenes = tour::trial(effect);
        let play = |on: bool| {
            let mut fx = Settings::default();
            assert!(fx.set(effect, "false"));
            if effect == "radio" {
                fx.sound = false; // the equalizer would show in its place
            }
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
    let effects = ["police", "low_health", "hit", "escaped", "dead", "busted", "cash", "shots", "blasts", "character", "sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning", "interior", "sound_radio", "sound_indoors"];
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

#[test]
fn music_only_needs_a_beat_unless_the_sound_is_the_radio_itself() {
    use vice_lights_core::sound::{Levels, WINDOW};
    let game = vice_lights_core::game::Game { vehicle: true, radio: 305, ..vice_lights_core::game::Game::NOON };
    let mut fx = vice_lights_core::settings::Settings::default();
    assert!(fx.set("sound_music_only", "true"));
    let mut levels = Levels::default();
    let tone: Vec<f64> = (0..WINDOW).map(|i| (i as f64 * 0.1).sin() * 0.5).collect();
    for window in 0..100 {
        levels.feed(&tone, &tone, 48000.0, f64::from(window) * 0.0213, false);
    }
    assert!(!vice_lights_core::effects::sound_on(&game, &fx, &levels, 2.11));
    levels.pure = true;
    assert!(vice_lights_core::effects::sound_on(&game, &fx, &levels, 2.11));
}

/// A song in a club that turns quiet goes on. At home the same song, from the neighbour, is nothing.
#[test]
fn a_club_keeps_its_lights_through_the_quiet_parts() {
    use vice_lights_core::{effects::sound_on, game::Game, settings::Settings, sound::{Levels, WINDOW}};
    let known = Game { interior: 7, interior_name: vice_lights_core::game::CLUBS[0], ..Game::NOON };
    let other = Game { interior_name: 0x790a_c523_0ad6_f1f3, ..known }; // a flat
    let tau = std::f64::consts::TAU;
    let kick = |t: f64| 0.3 * (tau * 65.0 * t).sin() * (-(t % 0.5) * 18.0).exp();
    let hat = |t: f64| 0.02 * (tau * 4000.0 * t).sin() * (-((t + 0.25) % 0.5) * 30.0).exp();
    let hum = |t: f64| 0.01 * (tau * 300.0 * t).sin();
    for only in ["true", "false"] {
        let mut fx = Settings::default();
        assert!(fx.set("sound_music_only", only));
        let mut levels = Levels::default();
        let (mut plain, mut evened) = (0.0f64, 0.0f64);
        for window in 0..(60 * 48000 / WINDOW) {
            let at = |i: usize| (window * WINDOW + i) as f64 / 48000.0;
            let now = at(WINDOW);
            let side: Vec<f64> = (0..WINDOW).map(|i| if at(i) < 20.0 { kick(at(i)) + hat(at(i)) } else { hum(at(i)) }).collect();
            levels.feed(&side, &side, 48000.0, now, false);
            if (10.0..20.0).contains(&now) {
                (plain, evened) = (plain.max(levels.bands[6]), evened.max(levels.evened().bands[6]));
            }
            if now > 6.0 {
                assert!(sound_on(&known, &fx, &levels, now), "known, {now}");
                assert!(!sound_on(&other, &fx, &levels, now) && !sound_on(&Game { interior: 0, ..known }, &fx, &levels, now), "elsewhere, {now}");
            }
        }
        assert!(plain < 0.2 && evened > 0.9, "treble {plain} {evened}"); // above 0.9 the top row is lit
        assert!(levels.clone().times(2.0).bands.iter().zip(levels.bands).all(|(a, b)| *a == (b * 2.0).min(1.0)));
    }
}

#[test]
fn the_mouse_has_its_own_choice_of_effects() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::show::Show;
    let leds = Leds::new(vec![Led { x: 0.0, y: 0.5, device: 0 }, Led { x: 0.0, y: 0.5, device: 1 }]).with_mice(vec![1]);
    let game = vice_lights_core::game::Game { wanted: 2, ..vice_lights_core::game::Game::NOON };
    let colors = |police_at: &str| {
        let mut fx = vice_lights_core::settings::Settings::default();
        assert!(fx.set("police_at", police_at));
        Show::default().frame(1.0, Some(&game), &fx, &leds, None, None).colors
    };
    let (both, keyboard, mouse) = (colors("pc, mouse"), colors("pc"), colors("mouse"));
    assert_eq!(keyboard[0], both[0]);
    assert_ne!(keyboard[1], both[1]);
    assert_eq!(mouse[1], both[1]);
    assert_ne!(mouse[0], both[0]);
}

#[test]
fn the_keyboard_has_its_own_choice_of_effects() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::show::Show;
    let led = |device| Led { x: 0.0, y: 0.5, device };
    let leds = Leds::new(vec![led(0), led(1), led(2)]).with_keyboards(vec![1]).with_mice(vec![2]);
    let game = vice_lights_core::game::Game { wanted: 2, ..vice_lights_core::game::Game::NOON };
    let colors = |police_at: &str| {
        let mut fx = vice_lights_core::settings::Settings::default();
        assert!(fx.set("police_at", police_at));
        Show::default().frame(1.0, Some(&game), &fx, &leds, None, None).colors
    };
    let (all, only) = (colors("pc, keyboard, mouse"), colors("keyboard"));
    assert_eq!(only[1], all[1]);
    assert_ne!(only[0], all[0]);
    assert_ne!(only[2], all[2]);
}

#[test]
fn the_stars_on_f1_to_f6_follow_what_the_police_know() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    use vice_lights_core::show::Show;
    let leds = Leds::new((0..8).map(|i| Led { x: f64::from(i) / 7.0, y: 0.0, device: 0 }).collect()).with_star_keys((1..7).collect());
    let fx = vice_lights_core::settings::Settings::default();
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
fn a_keyboard_without_any_effect_is_left_alone() {
    use vice_lights_core::effects::{CLEAR, Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new(vec![Led { x: 0.0, y: 0.5, device: 0 }, Led { x: 0.0, y: 0.5, device: 1 }]).with_keyboards(vec![1]);
    let mut fx = Settings::default();
    for effect in ["police", "low_health", "hit", "escaped", "dead", "busted", "cash", "shots", "blasts", "character", "sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning", "interior", "sound_radio", "sound_indoors", "ambilight"] {
        assert!(fx.set(&format!("{effect}_at"), "pc, mouse"), "{effect}");
    }
    let night = Game { hour: 23, ..Game::NOON };
    for game in [night, Game { black: true, ..night }, Game { wanted: 3, ..night }, Game { health: 0, ..night }, Game { wanted: 3, black: true, ..night }] {
        let colors = Show::default().frame(1.0, Some(&game), &fx, &leds, None, None).colors;
        assert_eq!(colors[1], CLEAR, "{game:?}");
    }
}

#[test]
fn red_and_hollow_stars_need_what_the_police_know() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let mut fx = Settings::default();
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
    let seen = |effect: &str| -> Vec<Vec<Rgba>> {
        let scenes = tour::trial(effect);
        let mut fx = Settings::default();
        tour::trial_settings(effect, &mut fx);
        let mut show = Show::trial();
        let total: f64 = scenes.iter().map(|s| s.seconds).sum();
        // twice round, for the second must look like the first
        (0..(total * 40.0) as i32).map(|i| f64::from(i) / 20.0).map(|t| show.frame(t, Some(&tour::again(&scenes, t).unwrap().game), &fx, &leds, None, None).colors).collect()
    };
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
    // the others go over F1 to F6 as over every key, and so do the police without the stars
    let frames = |effect: &str, stars: bool, heat: bool, keys: bool| {
        let (mut fx, scenes) = (Settings::default(), tour::trial(effect));
        (fx.star_keys, fx.star_heat) = (stars, heat);
        tour::trial_settings(effect, &mut fx);
        let plain = Leds::new((0..7).map(|i| Led { x: f64::from(i) / 6.0, y: 0.0, device: 0 }).collect());
        let mut show = Show::trial();
        let total: f64 = scenes.iter().map(|s| s.seconds).sum();
        (0..(total * 40.0) as i32).map(|i| f64::from(i) / 20.0).map(|t| show.frame(t, Some(&tour::again(&scenes, t).unwrap().game), &fx, if keys { &leds } else { &plain }, None, None).colors).collect::<Vec<_>>()
    };
    assert_eq!(frames("escaped", true, true, true), frames("escaped", true, true, false));
    assert_eq!(frames("police", false, true, true), frames("police", true, true, false));
    // with them: the whole chase, twice the same
    let chase = frames("police", true, true, true);
    let (first, second) = chase.split_at(chase.len() / 2);
    for half in [first, second] {
        assert!((8..=44).contains(&half[10][0][0]) && half[10][0][0] == half[10][0][2]);
        assert!((65..115).all(|i| half[i][0] == [90, 90, 90, 255]), "grey");
        for count in 1..=6 {
            assert!(half.iter().any(|f| lit(f, white) == count && f[count..6].iter().all(|c| *c == off)), "{count} stars");
        }
        assert!(half.iter().any(|f| lit(f, [6, 6, 6, 255]) == 6) && half.iter().any(|f| lit(f, red) == 6));
        assert!(half[half.len() - 100..].iter().all(|f| (12..=90).contains(&f[5][0]) && f[5][1] == 0 && f[5][2] == 0));
    }
    let blue = |f: &Vec<Rgba>| f[6][2] > 100 && f[6][0] < 60;
    let reddish = |f: &Vec<Rgba>| f[6][0] > 100 && f[6][2] < 60;
    assert!(first[..380].iter().any(blue) && first[..380].iter().any(reddish), "the police behind them");
    // no red ones without their switch
    assert!(frames("police", true, false, true)[390..].iter().take(150).all(|f| f[5] == f[6] || lit(f, red) == 0));
    // the green wave once the police are lost, under the red stars, and only with its own switch
    let wave = |on: bool| {
        let (mut fx, scenes) = (Settings::default(), tour::trial("police"));
        fx.escaped = on;
        tour::trial_settings("police", &mut fx);
        let mut show = Show::trial();
        let frames: Vec<_> = (0..460).map(|i| f64::from(i) / 20.0).map(|t| show.frame(t, Some(&tour::again(&scenes, t).unwrap().game), &fx, &leds, None, None).colors).collect();
        assert!(frames[385..455].iter().all(|f| lit(f, red) == 6));
        frames.iter().any(|f| f[6][1] > 100 && f[6][0] < 60)
    };
    assert!(wave(true) && !wave(false));
}

#[test]
fn the_first_star_shows_before_the_game_counts_one() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let star = |game: Game| Show::default().frame(1.5, Some(&game), &Settings::default(), &leds, None, None).colors;
    let off = [0, 0, 0, 255];
    // an officer watches and has not called it in: one star flashes, or is steady without flashes
    let fx = Settings::default();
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
    let (mut show, fx) = (Show::default(), Settings::default());
    let mut star = |t: f64, info: i64| show.frame(t, Some(&Game { wanted: 2, info, heat: 2, known: 0, ..Game::NOON }), &fx, &leds, None, None).colors[0];
    assert_eq!((star(1.5, 1), star(1.6, 0)), ([44, 44, 44, 255], [255; 4]));
    assert_eq!((star(2.0, 1), star(2.6, 1)), ([90, 90, 90, 255], [6, 6, 6, 255]));
}

#[test]
fn the_stars_are_those_the_game_draws_where_it_says_so() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = Leds::new((0..6).map(|i| Led { x: f64::from(i) / 5.0, y: 0.0, device: 0 }).collect()).with_star_keys((0..6).collect());
    let fx = Settings::default();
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
    let calm = Settings { calm: true, ..Settings::default() };
    let still = |game: Game| (0..20).map(|i| Show::default().frame(f64::from(i) / 10.0, Some(&game), &calm, &leds, None, None).colors[0]).all(|c| c == grey || c == red);
    assert!((0..20).all(|i| Show::default().frame(f64::from(i) / 10.0, Some(&Game { blink: true, ..game(2, 1) }), &calm, &leds, None, None).colors[0] == white));
    assert!(still(Game { known: 3, blink: true, ..game(3, 1) }) && still(Game { known: 3, ..game(4, 1) }) && still(Game { known: 3, ..game(5, 1) }));
}

#[test]
fn who_is_caught_sees_the_lights_freeze_the_bars_close_and_blue() {
    use vice_lights_core::effects::{Led, Leds};
    use vice_lights_core::game::Game;
    let leds = || Leds::new((0..24).map(|i| Led { x: f64::from(i) / 23.0, y: 0.5, device: 0 }).collect()).with_star_keys((0..6).collect());
    let fx = Settings::default();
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
    let off = Settings { busted: false, ..Settings::default() };
    assert_eq!(names(&play(&off, &[(5.0, chase), (3.0, hands), (9.0, caught), (8.0, free)])), ["police x3", "normal"]);
    assert_eq!(names(&play(&fx, &[(5.0, chase), (2.0, hands), (9.0, Game { health: 0, ..hands })])), ["police x3", "arrest", "dead"]);
    // without flashes nothing changes sides
    let calm = play(&Settings { calm: true, ..Settings::default() }, &[(2.0, hands), (0.7, caught)]);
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
    let mut fx = Settings::default();
    fx.star_keys = false;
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

/// Every station that is known has its colours and moves, by the clock or with what it plays.
#[test]
fn a_club_is_listened_to_alone_if_only_music_is_wanted() {
    use vice_lights_core::effects::only_club;
    use vice_lights_core::game::{CLUBS, Music::{Mixes, Station}};
    let hearts = Game { interior: 7, interior_name: CLUBS[2], ..Game::NOON };
    let fx = Settings { sound_music_only: true, ..Settings::default() };
    // the numbers as they are in the game's own list of stations; those of the first two were heard and measured there
    let plays = |club: i64, up: i64| only_club(&Game { interior_name: club, at: Some([-7_700, 4_700, up]), ..hearts }, &fx);
    assert_eq!([plays(CLUBS[2], 36), plays(CLUBS[1], 44)], [Some(Station(0x231e_e310)), Some(Station(0xae41_bfee))]);
    assert_eq!([plays(CLUBS[0], 36), plays(CLUBS[3], 76), plays(CLUBS[4], 41), plays(CLUBS[5], 57)], [0x131e_8287, 0xca57_d81c, 0x12db_f847, 0xa897_e6a1].map(|n| Some(Station(n))));
    // the recording studio over the Jack of Hearts has its own song, and no other club has that studio
    for (room, song) in [(0xe491_e00e, true), (0xf846_1f73, true), (0x549f_8a76, true), (0x5c07_24b2, false), (0xf5e6_32ab, false), (0, false)] {
        assert_eq!(only_club(&Game { room, ..hearts }, &fx), Some(Station(if song { 0x5499_1618 } else { 0x231e_e310 })), "{room:#x}");
        assert_eq!(only_club(&Game { room, interior_name: CLUBS[3], ..hearts }, &fx), Some(Station(0xca57_d81c)));
    }
    // The Vault: the dance floor upstairs has its own booth, the stairs are between the two
    assert_eq!([28, 84, 85, 126].map(|up| plays(CLUBS[1], up)), [Some(Station(0xae41_bfee)), Some(Station(0xae41_bfee)), Some(Mixes), Some(Mixes)]);
    // and downstairs until it is known where the player is
    assert_eq!(only_club(&Game { interior_name: CLUBS[1], ..hearts }, &fx), Some(Station(0xae41_bfee)));
    // VYB is known by where it is as well, if its name should be another
    let hotel = Game { interior_name: 5, at: Some([20_000, 11_590, 57]), ..hearts };
    assert_eq!((only_club(&hotel, &fx), hotel.in_club()), (Some(Station(0xa897_e6a1)), true));
    assert!(!Game { interior: 0, ..hotel }.in_club() && !Game { at: Some([21_000, 11_590, 57]), ..hotel }.in_club());
    // the terrace of NINE1NINE is outdoors for the game: where somebody stood on it, and not the street below, the
    // pavement in front, a roof above, a helicopter, or while nobody knows where the player is
    let out = |at: Option<[i64; 3]>| Game { interior: 0, interior_name: 0, at, ..hearts };
    for (x, y) in [(-6_834, 4_659), (-6_800, 4_806), (-6_719, 4_647), (-6_844, 4_640), (-6_858, 4_840), (-6_769, 4_836), (-6_745, 4_779)] {
        assert_eq!((only_club(&out(Some([x, y, 76])), &fx), out(Some([x, y, 76])).in_club()), (Some(Station(0x131e_8287)), true));
        assert!([32, 36, 126].iter().all(|up| !out(Some([x, y, *up])).in_club()));
        assert!(!Game { vehicle: true, ..out(Some([x, y, 76])) }.in_club());
    }
    assert!([None, Some([-6_582, 4_798, 32]), Some([-6_458, 4_958, 76])].iter().all(|at| !out(*at).in_club()));
    assert_eq!(only_club(&out(Some([-6_800, 4_806, 76])), &Settings { sound_indoors: false, ..fx.clone() }), None);
    // all sounds are wanted, or none at all; a club the player has named, its music is not known; the street; headphones on
    let radio = vice_lights_core::station::hash("radio_wktt");
    assert_eq!(only_club(&hearts, &Settings::default()).or(only_club(&hearts, &Settings { sound_indoors: false, ..fx.clone() })), None);
    assert_eq!(only_club(&Game { interior_name: 5, own_club: true, ..hearts }, &fx).or(only_club(&Game { interior: 0, ..hearts }, &fx)), None);
    assert_eq!(only_club(&Game { headphones: true, radio, ..hearts }, &fx), None);
}

#[test]
fn stations_move_with_what_they_play() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::{Moves, STATIONS}};
    use vice_lights_core::effects::radio_wanted as effects_radio;
    let leds = Leds::new((0..60).map(|i| Led { x: f64::from(i % 20) / 19.0, y: f64::from(i / 20) / 2.0, device: 0 }).collect());
    let mut fx = Settings { sound: false, sound_music_only: true, sky: false, speed: false, neon: false, ..Settings::default() };
    assert!(fx.set("radio_at", "pc, lamps"));
    let play = |fx: &Settings, radio: i64, levels: &dyn Fn(f64) -> Levels| {
        let mut show = Show::default();
        (0..200).map(|i| {
            let t = f64::from(i) / 25.0;
            let f = show.frame(t, Some(&Game { vehicle: true, radio, ..Game::NOON }), fx, &leds, Some(&levels(t)), None);
            (f.colors, f.listen, f.looks.unwrap())
        }).collect::<Vec<_>>()
    };
    let (silent, music) = (|_: f64| Levels::default(), Levels::synthetic);
    let quiet = |t: f64| { let mut l = Levels::synthetic(t); l.bands = [0.0; 8]; (l.left, l.right) = (0.0, 0.0); l };
    let noise = |t: f64| { let mut l = Levels::synthetic(t); l.pure = false; l }; // all the PC plays
    let still = Settings { radio_live: false, ..fx.clone() };
    let mut seen = vec![];
    for s in &STATIONS {
        let (clock, live) = (play(&fx, s.hash(), &silent), play(&fx, s.hash(), &music));
        assert!(clock.iter().all(|f| f.1) && !clock.iter().all(|f| f.0 == clock[0].0), "{}", s.name);
        assert!(clock[60..].iter().zip(&live[60..]).any(|(a, b)| a.0 != b.0), "{}", s.name);
        // switched off, and where the radio itself is not to be had, nothing is followed
        let off = play(&still, s.hash(), &music);
        assert!(off.iter().all(|f| !f.1) && off.iter().zip(&clock).all(|(a, b)| a.0 == b.0), "{}", s.name);
        assert!(play(&fx, s.hash(), &noise).iter().zip(&clock).all(|(a, b)| a.0 == b.0), "{}", s.name);
        // to all the PC plays only if that is wanted
        assert!(play(&Settings { sound_music_only: false, ..fx.clone() }, s.hash(), &noise).iter().zip(&live).all(|(a, b)| a.0 == b.0), "{}", s.name);
        // the lamps keep their level by the clock, and with the music they go up and down between the same colours
        let level = |all: &[(Vec<[u8; 4]>, bool, vice_lights_core::effects::Looks)]| { let mut l: Vec<i64> = all[60..].iter().map(|f| f.2.left.unwrap().level as i64).collect(); l.sort(); l.dedup(); l };
        assert_eq!(level(&clock), [190], "{}", s.name);
        assert!((2..=6).contains(&level(&live).len()) && level(&live).iter().all(|l| (38..=190).contains(l)), "{} {:?}", s.name, level(&live));
        assert!(clock.iter().zip(&live).all(|(a, b)| a.2.left.unwrap().color == b.2.left.unwrap().color), "{}", s.name);
        // quiet music, little light
        let sum = |all: &[(Vec<[u8; 4]>, bool, vice_lights_core::effects::Looks)]| all.iter().flat_map(|f| &f.0).map(|c| c[..3].iter().map(|v| f64::from(*v)).sum::<f64>()).sum::<f64>();
        assert!(sum(&play(&fx, s.hash(), &quiet)[100..]) < sum(&live[100..]), "{}", s.name);
        // without flashes a slow wave for all: no light jumps
        let calm = play(&Settings { calm: true, ..fx.clone() }, s.hash(), &music);
        let jump = calm.windows(2).flat_map(|w| w[0].0.iter().zip(&w[1].0)).flat_map(|(a, b)| (0..3).map(|i| a[i].abs_diff(b[i]))).max().unwrap();
        assert!(jump < if s.moves == Moves::Rainbow { 40 } else { 25 }, "{} {jump}", s.name);
        assert!(!seen.contains(&clock[30].0), "{}", s.name);
        seen.push(clock[30].0.clone());
    }
    // on foot only with headphones
    for (headphones, on) in [(true, true), (false, false)] {
        let game = Game { headphones, radio: STATIONS[0].hash(), ..Game::NOON };
        assert_eq!((game.radio_on(), effects_radio(&game, &fx)), (on, on));
    }
    // who dances to all the PC plays still hears all of it; the radio alone is for the rest
    use vice_lights_core::effects::only_radio;
    let drive = Game { vehicle: true, radio: STATIONS[0].hash(), ..Game::NOON };
    let with = |sound: bool, music_only: bool, live: bool| only_radio(&drive, &Settings { sound, sound_music_only: music_only, radio_live: live, ..Settings::default() });
    assert_eq!([with(true, false, true), with(true, true, false), with(false, true, true), with(false, false, true), with(false, true, false)], [false, true, true, false, false]);
    assert!(!only_radio(&Game { radio: 0x077E_9145, ..drive }, &fx)); // off
}

/// Each picture of a station goes with the low, the middle and the high part of the music. One of people who talk goes
/// with their voices only. No key is dark, and it stays on the keyboard.
#[test]
fn the_pictures_of_the_stations_follow_all_of_the_music() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::STATIONS};
    let keys = (0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 });
    let strip = (0..20).map(|i| Led { x: f64::from(i) / 19.0, y: 0.5, device: 1 });
    let all: Vec<Led> = keys.chain(strip).collect();
    let (known, unknown) = (Leds::new(all.clone()).with_keyboards(vec![0]), Leds::new(all));
    let mut fx = Settings { sound: false, sound_music_only: true, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard, pc") && fx.set("sky_at", "keyboard, pc"));
    let play = |radio: i64, leds: &Leds, fx: &Settings, keep: std::ops::Range<usize>| {
        let mut show = Show::default();
        (0..240).map(|i| {
            let t = f64::from(i) / 30.0;
            let mut levels = Levels::synthetic(t);
            (0..8).filter(|b| !keep.contains(b)).for_each(|b| levels.bands[b] = 0.0);
            show.frame(t, Some(&Game { vehicle: true, radio, ..Game::NOON }), fx, leds, Some(&levels), None).colors
        }).skip(90).collect::<Vec<_>>()
    };
    let seen: Vec<_> = STATIONS.iter().filter(|s| s.scene.is_some()).collect();
    assert_eq!(seen.len(), 29); // all but WKTT, which is a flag
    for s in seen {
        let part = |keep| play(s.hash(), &known, &fx, keep);
        let (none, full) = (part(0..0), part(0..8));
        let far = |a: &[Vec<[u8; 4]>]| a.iter().zip(&none).flat_map(|(a, b)| a[..132].iter().zip(b)).map(|(a, b)| (0..3).map(|i| f64::from(a[i].abs_diff(b[i]))).fold(0.0, f64::max)).sum::<f64>() / (150.0 * 132.0);
        let parts = [far(&part(0..2)), far(&part(2..6)), far(&part(6..8))];
        if s.scene.unwrap().talks() {
            assert!(parts[0] < 0.01 && parts[1] > 5.0 && parts[2] < 0.01, "{} {parts:?}", s.name);
        } else {
            assert!(parts.iter().all(|p| *p > 3.0), "{} {parts:?}", s.name);
        }
        assert!(full.iter().chain(&none).all(|f| f[..132].iter().all(|c| c[..3].iter().max().unwrap() >= &15)), "{}", s.name);
        // other lights go on as they were, and so does a keyboard without flashes
        let plain = play(s.hash(), &unknown, &fx, 0..8);
        assert!(full.iter().zip(&plain).all(|(a, b)| a[132..] == b[132..]) && full[80][..132] != plain[80][..132], "{}", s.name);
        let calm = Settings { calm: true, ..fx.clone() };
        assert!(play(s.hash(), &known, &calm, 0..8) == play(s.hash(), &unknown, &calm, 0..8), "{}", s.name);
    }
}

/// WKTT is the flag of the USA: it stands, with a light wave, and only its stars go with the voice.
#[test]
fn the_flag_of_wktt_stands_and_its_stars_talk() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::STATIONS};
    let keys = (0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 });
    let mouse = (0..63).map(|i| Led { x: f64::from(i % 7) / 6.0, y: f64::from(i / 7) / 8.0, device: 1 });
    let strip = (0..20).map(|i| Led { x: f64::from(i) / 19.0, y: 0.5, device: 2 });
    let leds = Leds::new(keys.chain(mouse).chain(strip).collect()).with_keyboards(vec![0]).with_mice(vec![1]);
    let mut fx = Settings { sound: false, sound_music_only: true, sky: false, speed: false, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard, mouse, pc"));
    let game = |name: &str| Game { vehicle: true, radio: STATIONS.iter().find(|s| s.name == name).unwrap().hash(), ..Game::NOON };
    let play = |name: &str, fx: &Settings, voice: f64| {
        let mut show = Show::default();
        (0..250).map(|i| {
            let t = f64::from(i) / 25.0;
            let mut levels = Levels::synthetic(t);
            levels.bands = [0.0, 0.0, voice, voice, voice, voice, 0.0, 0.0];
            show.frame(t, Some(&game(name)), fx, &leds, Some(&levels), None).colors
        }).skip(100).collect::<Vec<_>>()
    };
    let (loud, low, quiet) = (play("WKTT", &fx, 1.0), play("WKTT", &fx, 0.4), play("WKTT", &fx, 0.0));
    let is_star = |i: usize| if i < 132 { i / 22 < 3 && i % 22 < 9 && (i / 22 + i % 22) % 2 == 1 } else { i < 195 && (2..=4).contains(&((i - 132) % 7)) };
    let sum = |all: &[Vec<[u8; 4]>], i: usize| all.iter().map(|f| f[i][..3].iter().map(|v| f64::from(*v)).sum::<f64>()).sum::<f64>();
    for i in 0..195 {
        let (a, b, c) = (sum(&loud, i), sum(&low, i), sum(&quiet, i));
        if is_star(i) { assert!(a > b * 1.1 && b > c * 1.1, "{i}: {a} {b} {c}") } else { assert!((a - c).abs() < 1.0, "{i}: {a} {c}") }
        // bright enough all the time, as it is sent
        assert!(loud.iter().chain(&quiet).all(|f| f[i][..3].iter().max().unwrap() >= &33), "{i} {:?}", quiet[0][i]);
    }
    // red, white, red ... and blue at the top left
    let at = |row: usize, column: usize| quiet[0][row * 22 + column];
    for row in 0..6 {
        let [r, _, b, _] = at(row, 15);
        assert_eq!(b > r / 2, row % 2 == 1, "{row}");
    }
    assert!((0..3).all(|row| (0..9).filter(|c| (row + c) % 2 == 0).all(|c| at(row, c)[2] > 60 && at(row, c)[0] < 5)));
    // without flashes nothing jumps, and other lights and stations are as they were
    let calm = play("WKTT", &Settings { calm: true, ..fx.clone() }, 1.0);
    let jump = calm.windows(2).flat_map(|w| w[0].iter().zip(&w[1]).take(195)).flat_map(|(a, b)| (0..3).map(|i| a[i].abs_diff(b[i]))).max().unwrap();
    assert!(jump < 25, "{jump}");
    let strip = |f: &Vec<[u8; 4]>| [f[195], f[195 + (f.len() - 195) / 2], *f.last().unwrap()].map(|c| (c[0] > 20, c[1] > 20, c[2] > 20));
    assert!(loud.iter().any(|f| strip(f) == [(true, false, false), (true, true, true), (false, false, true)]), "{:?}", strip(&loud[50])); // its three colours, no flag
    let wipe = play("The Wipe", &fx, 1.0);
    assert!((0..132).all(|i| wipe[50][i] != loud[50][i]));
}

/// With a station on, no key looks as if it were off: not between what moves, nor in the row of the speedometer.
#[test]
fn a_station_fills_the_keyboard() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::{PLAYER, STATIONS}};
    let leds = Leds::new((0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 }).collect()).with_keyboards(vec![0]);
    let mut fx = Settings { sound: false, sound_music_only: true, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard") && fx.set("sky_at", "keyboard"));
    let brightest = |c: &[u8; 4]| c[..3].iter().copied().max().unwrap();
    let least = |radio: i64, speed: i64, music: bool| {
        let (mut show, game) = (Show::default(), Game { vehicle: true, radio, speed, ..Game::NOON });
        (0..300).filter_map(|i| {
            let t = f64::from(i) / 25.0;
            let levels = if music { Levels::synthetic(t) } else { Levels::default() };
            let f = show.frame(t, Some(&game), &fx, &leds, Some(&levels), None);
            (i > 50).then(|| f.colors.iter().map(brightest).min().unwrap())
        }).min().unwrap()
    };
    for radio in STATIONS.iter().map(|s| s.hash()).chain([PLAYER]) {
        for (speed, music) in [(0, false), (0, true), (60, true), (400, true)] {
            let least = least(radio, speed, music);
            // as it is sent, so with less of it than the eye sees; most were at 0 to 4 before
            assert!(least >= 15, "{radio:#x} at {speed}, music {music}: {least}");
        }
    }
    // without a radio its row has the colour of the others as well
    assert!(least(-1, 0, false) > 0);
}

/// At night the light indoors goes over the neon, on the lights it was chosen for. Outside nothing changes.
#[test]
fn the_neon_of_the_street_stays_outside() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game};
    let leds = Leds::new((0..30).map(|i| Led { x: f64::from(i % 10) / 9.0, y: f64::from(i / 10) / 2.0, device: 0 }).chain([Led { x: 0.0, y: 0.5, device: 1 }]).collect()).with_keyboards(vec![0]).with_mice(vec![1]);
    let night = Game { hour: 23, ..Game::NOON };
    let home = Game { interior: 5, interior_name: 1, ..night };
    let frame = |neon: &str, interior: &str, game: &Game| {
        let mut fx = Settings::default();
        assert!(fx.set("neon_at", neon) && fx.set("interior_at", interior) && fx.set("sky_at", "keyboard, mouse, lamps"));
        Show::default().frame(3.0, Some(game), &fx, &leds, None, None)
    };
    let all = "keyboard, mouse, lamps";
    let (both, warm, neon) = (frame(all, all, &home), frame("", all, &home), frame(all, "", &home));
    assert_eq!((&both.colors, both.looks), (&warm.colors, warm.looks));
    assert_ne!(warm.colors, neon.colors);
    // the mouse without it keeps the neon
    let mixed = frame(all, "keyboard", &home);
    assert_eq!((&mixed.colors[..30], &mixed.colors[30..]), (&warm.colors[..30], &neon.colors[30..]));
    assert_eq!(frame(all, all, &night).colors, frame(all, "", &night).colors);
    assert_ne!(frame(all, all, &night).colors, frame("", all, &night).colors);
}

/// One light shows the station and another the equalizer, clubs have places of their own, and nothing gets in the way of
/// anything else.
#[test]
fn each_light_shows_what_was_chosen_for_it() {
    use vice_lights_core::{effects::{Led, Leds, equalizer_at}, game::Game, station::STATIONS};
    let leds = Leds::new((0..30).map(|i| Led { x: f64::from(i % 10) / 9.0, y: f64::from(i / 10) / 2.0, device: 0 }).chain([Led { x: 0.0, y: 0.5, device: 1 }, Led { x: 1.0, y: 0.5, device: 1 }]).collect()).with_keyboards(vec![0]).with_mice(vec![1]);
    let drive = Game { vehicle: true, radio: STATIONS[0].hash(), ..Game::NOON };
    let club = Game { interior: 5, interior_name: vice_lights_core::game::CLUBS[1], ..Game::NOON };
    let quiet = Settings { sky: false, interior: false, speed: false, neon: false, sound_music_only: true, ..Settings::default() };
    let with = |station: &str, equalizer: &str, clubs: &str| {
        let mut fx = quiet.clone();
        assert!(fx.set("radio_at", station) && fx.set("sound_radio_at", equalizer) && fx.set("sound_indoors_at", clubs));
        fx
    };
    let frame = |fx: &Settings, game: &Game| {
        let mut show = Show::default();
        (0..=150).map(|i| show.frame(f64::from(i) / 25.0, Some(game), fx, &leds, Some(&Levels::synthetic(f64::from(i) / 25.0)), None)).last().unwrap()
    };
    let (all_station, all_equalizer) = (frame(&with("keyboard, mouse, lamps", "", ""), &drive), frame(&with("", "keyboard, mouse, lamps", ""), &drive));
    let mixed = frame(&with("keyboard, floor", "mouse, lamps", ""), &drive);
    assert_eq!((&mixed.colors[..30], &mixed.colors[30..]), (&all_station.colors[..30], &all_equalizer.colors[30..]));
    let (a, b) = (mixed.looks.unwrap(), all_equalizer.looks.unwrap());
    assert!(a.left == b.left && a.floor.is_some() && b.floor.is_none());
    // a bar the player calls a club is one, and is none outside of it
    let own = Game { interior_name: 5, own_club: true, ..club };
    assert!(own.in_club() && !Game { own_club: false, ..own }.in_club() && !Game { interior: 0, ..own }.in_club());
    // in a club only what was chosen for clubs
    let clubs = frame(&with("keyboard", "", "mouse, sky"), &club);
    let looks = clubs.looks.unwrap();
    assert!(clubs.colors[..30].iter().all(|c| c[3] == 0) && clubs.colors[30..].iter().all(|c| c[3] > 0) && looks.sky.is_some() && looks.left.is_none());
    // and the words for it say what each of the lights shows
    let words = |fx: &Settings, game: &Game, dancing| vice_lights_core::effects::in_words("normal", game, fx, &leds, dancing);
    let inside = |fx: Settings| Settings { interior: true, interior_at: Places::KEYBOARD, ..fx };
    assert_eq!(words(&with("keyboard", "mouse", ""), &drive, true), format!("{} + music", STATIONS[0].name));
    assert_eq!(words(&with("keyboard", "sky", ""), &drive, true), STATIONS[0].name); // no light on the ceiling
    assert_eq!((words(&inside(with("", "", "keyboard")), &club, true), words(&inside(with("", "", "keyboard")), &club, false)), ("Vault door".into(), "indoors".into()));
    assert_eq!((words(&with("", "", ""), &drive, true), words(&with("", "", ""), &club, false)), ("normal".into(), "normal".into()));
    // the radio in headphones goes before the club
    let both = Game { headphones: true, radio: drive.radio, ..club };
    assert_eq!(frame(&with("keyboard", "", "mouse, keyboard"), &both).colors[..30], all_station.colors[..30]);
    assert_eq!(equalizer_at(&drive, &Settings { sound: false, ..Settings::default() }), Places::NONE);
}

#[test]
fn only_a_gain_of_ones_own_is_money() {
    use vice_lights_core::{effects::Alerts, game::Game, settings::Settings};
    let fx = Settings::default();
    let shows = |steps: &[(f64, Game)]| {
        let (mut alerts, mut t, mut seen) = (Alerts::default(), 0.0, false);
        for (seconds, game) in steps {
            let end = t + seconds;
            while t < end {
                seen |= alerts.update(game, t, &fx) == "money";
                t += 0.05;
            }
        }
        seen
    };
    let has = |character, cash| Game { character, cash, ..Game::NOON };
    const JASON: i64 = 0x072B_3FF4;
    const LUCIA: i64 = 0xD058_819F;
    // loaded: nothing at first, or not known, then what is in the wallet
    assert!(!shows(&[(3.0, has(JASON, 0)), (3.0, has(JASON, 3128))]));
    assert!(!shows(&[(3.0, has(JASON, -1)), (3.0, has(JASON, 3128))]));
    assert!(!shows(&[(20.0, Game { black: true, ..has(JASON, 0) }), (3.0, has(JASON, 3128))]));
    // Lucia's wallet comes late
    for late in [0.4, 2.0, 4.0] {
        assert!(!shows(&[(3.0, has(JASON, 500)), (late, has(LUCIA, 500)), (4.0, has(LUCIA, 9000))]));
        assert!(!shows(&[(3.0, has(JASON, 500)), (late, has(LUCIA, 0)), (4.0, has(LUCIA, 9000))]));
    }
    // gains: soon after the start, from nothing, after a switch, and when a mission ends in black
    assert!(shows(&[(1.0, has(JASON, 500)), (1.0, has(JASON, 510))]));
    assert!(shows(&[(6.0, has(JASON, 0)), (1.0, has(JASON, 10))]));
    assert!(shows(&[(3.0, has(JASON, 500)), (7.0, has(LUCIA, 9000)), (1.0, has(LUCIA, 9001))]));
    assert!(shows(&[(3.0, has(JASON, 500)), (2.0, Game { black: true, ..has(JASON, 500) }), (1.0, has(JASON, 900))]));
    assert!(!shows(&[(3.0, has(JASON, 500)), (3.0, has(JASON, 400))]));
}

/// The player of the phone: a microphone until the episode is known, then the picture of its show.
#[test]
fn every_podcast_has_a_picture_of_its_own() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::{PLAYER, STATIONS}};
    let leds = Leds::new((0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 }).collect()).with_keyboards(vec![0]);
    let mut fx = Settings { sound: false, sound_music_only: true, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard"));
    let play = |game: Game, seconds: i32, voice: f64| {
        let mut show = Show::default();
        (0..seconds * 25).map(|i| {
            let t = f64::from(i) / 25.0;
            let mut levels = Levels::synthetic(t);
            levels.bands = [0.0, 0.0, voice, voice, voice, voice, 0.0, 0.0];
            let g = Game { left: if game.left < 0 { -1 } else { (game.left - i64::from(i) / 25).max(0) }, ..game };
            show.frame(t, Some(&g), &fx, &leds, Some(&levels), None).colors
        }).last().unwrap()
    };
    let phone = |track: i64| Game { vehicle: true, radio: PLAYER, track, ..Game::NOON };
    let of = |name: &str| Game { vehicle: true, radio: STATIONS.iter().find(|s| s.name == name).unwrap().hash(), ..Game::NOON };
    let shows = [(0x0352_91C5, "Drunk Kings"), (0x97AD_8B4C, "F*ck, Marry, Murder"), (0x13EE_0A98, "Vice City True Stories"), (0x07A2_E422, "Final Act"), (0x3DE6_41DB, "The Safe Trap"), (0x1234, "The Sniper of La Perle")];
    let mut seen: Vec<_> = shows.iter().map(|(track, name)| {
        let picture = play(phone(*track), 5, 0.7);
        assert_eq!(picture, play(of(name), 5, 0.7), "{name}");
        picture
    }).collect();
    seen.push(play(phone(-1), 5, 0.7));
    assert_eq!(seen[6], play(phone(0), 5, 0.7));
    assert!((0..7).all(|i| (0..i).all(|k| seen[i] != seen[k])));

    // The doors of the shelter: wide open at the start, half way in the middle, shut and red at the end
    let green = |left: i64| play(Game { left, length: 1800, ..phone(0x3DE6_41DB) }, 3, 0.5).iter().filter(|c| c[1] > 90 && c[1] > c[0] && c[1] > c[2]).count();
    let [start, middle, end] = [green(1800), green(905), green(8)];
    assert!(start > 90 && (45..75).contains(&middle) && end == 0, "{start} {middle} {end}");
    let last = play(Game { left: 6, length: 1800, ..phone(0x3DE6_41DB) }, 3, 0.5);
    assert!(last.iter().all(|c| c[0] > c[1] && c[0] > 60), "{last:?}");

    // The crown stands still, and only its stones and what is near them go with the voice
    let (quiet, loud) = (play(phone(0x0352_91C5), 5, 0.0), play(phone(0x0352_91C5), 5, 1.0));
    let light = |c: &[u8; 4]| c[..3].iter().map(|v| i32::from(*v)).sum::<i32>();
    for column in [2, 3, 6, 7, 9, 10, 12, 13, 16, 17] {
        assert!(light(&loud[4 * 22 + column]) > light(&quiet[4 * 22 + column]) + 200, "{column}");
    }
    assert!((0..22).all(|i| quiet[3 * 22 + i][..3].iter().max().unwrap() > &60));
}

/// A new song sends one wave of light over the keyboard and the mouse, and nothing else does.
#[test]
fn a_new_song_sends_a_wave() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::STATIONS};
    let keys = (0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 });
    let mouse = (0..63).map(|i| Led { x: f64::from(i % 7) / 6.0, y: f64::from(i / 7) / 8.0, device: 1 });
    let strip = (0..20).map(|i| Led { x: f64::from(i) / 19.0, y: 0.5, device: 2 });
    let leds = Leds::new(keys.chain(mouse).chain(strip).collect()).with_keyboards(vec![0]).with_mice(vec![1]);
    let mut fx = Settings { sound: false, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard, mouse, pc"));
    let id = |name: &str| STATIONS.iter().find(|s| s.name == name).unwrap().hash();
    let song = |radio: i64, track: i64, length: i64| Game { vehicle: true, radio, track, length, ..Game::NOON };
    // the lights that differ from the same show with one song all the time, by the frame
    let differ = |from: Game, to: Game, fx: &Settings| {
        let (mut show, mut still) = (Show::default(), Show::default());
        (0..125).map(|i| {
            let t = f64::from(i) / 25.0;
            let now = if i < 50 { from } else { to };
            let frame = |show: &mut Show, g: Game| show.frame(t, Some(&g), fx, &leds, None, None).colors;
            let (a, b) = (frame(&mut show, now), frame(&mut still, Game { track: 1, length: 200, ..now }));
            (0..a.len()).filter(|n| a[*n] != b[*n]).collect::<Vec<_>>()
        }).collect::<Vec<_>>()
    };
    let flash = id("Flash FM");
    let wave = differ(song(flash, 1, 200), song(flash, 2, 200), &fx);
    assert!(wave[..50].iter().all(Vec::is_empty) && wave[98..].iter().all(Vec::is_empty));
    let touched: std::collections::HashSet<usize> = wave.concat().into_iter().collect();
    assert!((0..195).all(|n| touched.contains(&n)) && touched.iter().all(|n| *n < 195));
    // from the middle to both edges, as far to each
    assert!(wave[58].contains(&10) && wave[58].contains(&11) && !wave[58].contains(&0) && !wave[58].contains(&21));
    assert!(wave[85].contains(&0) && wave[85].contains(&21) && !wave[85].contains(&10) && !wave[85].contains(&11));
    let none = |from: Game, to: Game, fx: &Settings| differ(from, to, fx).iter().all(Vec::is_empty);
    assert!(none(song(flash, 1, 200), song(flash, 2, 25), &fx)); // an advertisement
    assert!(none(song(flash, 1, 200), song(flash, 0, -1), &fx) && none(song(flash, -1, -1), song(flash, 2, 200), &fx));
    assert!(none(song(flash, 1, 200), song(flash, 2, 200), &Settings { calm: true, ..fx.clone() }));
    // another station is no new song
    let mut show = Show::default();
    let mut both = |g: Game, t: f64| show.frame(t, Some(&g), &fx, &leds, None, None).colors;
    both(song(flash, 1, 200), 0.0);
    both(song(id("V-Rock"), 2, 200), 0.04);
    let after = both(song(id("V-Rock"), 2, 200), 0.5);
    let mut other = Show::default();
    [0.0, 0.04].iter().for_each(|t| _ = other.frame(*t, Some(&song(id("V-Rock"), 2, 200)), &fx, &leds, None, None));
    assert_eq!(after[132..195], other.frame(0.5, Some(&song(id("V-Rock"), 2, 200)), &fx, &leds, None, None).colors[132..195]);
}

/// The colours of a station alone: nothing moves, whatever plays, on every kind of light. Another station comes in
/// softly, and all that has a meaning of its own still shows.
#[test]
fn a_station_can_stand_still() {
    use vice_lights_core::{effects::{Led, Leds, Looks, radio_wanted}, game::Game, sound::Levels, station::{PLAYER, STATIONS}};
    let keys = (0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 });
    let mouse = (0..63).map(|i| Led { x: f64::from(i % 7) / 6.0, y: f64::from(i / 7) / 8.0, device: 1 });
    let strip = (0..61).map(|i| Led { x: f64::from(i) / 60.0, y: 0.5, device: 2 });
    let leds = Leds::new(keys.chain(mouse).chain(strip).collect()).with_keyboards(vec![0]).with_mice(vec![1]).with_song_keys((9..15).collect());
    let mut fx = Settings { sound: false, ..Settings::default() };
    let all = "keyboard, mouse, pc, sky, lamps, floor";
    assert!(fx.set("radio_at", all) && fx.set("radio_still_at", all));
    let game = |radio: i64, track: i64| Game { vehicle: true, radio, track, length: 200, left: 100, ..Game::NOON };
    let loud = |i: i32| { let mut l = Levels::default(); l.bands = [f64::from(i % 7) / 6.0; 8]; l };
    let steps = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).flat_map(|(a, b)| (0..3).map(|i| (i32::from(a[i]) - i32::from(b[i])).abs())).max().unwrap();
    let lamps = |l: Looks| [l.left, l.right, l.sky, l.floor].map(|l| l.map(|l| (l.color, l.level as i64)).unwrap());
    for radio in STATIONS.iter().map(|s| s.hash()).chain([PLAYER, 12_345]) {
        let mut show = Show::default();
        // a new song in the middle, and the sound all the time
        let frames: Vec<_> = (0..400).map(|i| show.frame(f64::from(i) / 10.0, Some(&game(radio, if i < 200 { 1 } else { 2 })), &fx, &leds, Some(&loud(i)), None)).collect();
        assert!(!radio_wanted(&game(radio, 1), &fx), "nothing is to be heard for it");
        for (i, f) in frames.iter().enumerate().skip(1) {
            let same = |range: std::ops::Range<usize>| f.colors[range.clone()] == frames[1].colors[range];
            assert!(same(0..9) && same(15..256) && lamps(f.looks.unwrap()) == lamps(frames[1].looks.unwrap()), "{radio:#x} {i}");
        }
        assert!(frames[1].colors[..9].iter().chain(&frames[1].colors[15..]).all(|c| c[..3].iter().any(|v| *v > 40)), "{radio:#x}: a light is off");
        // one station alone has colours of its own on each side of a strip
        assert!(radio == PLAYER || frames[1].colors[195] != frames[1].colors[255], "{radio:#x}");
    }
    let [flash, rock] = ["Flash FM", "V-Rock"].map(|name| STATIONS.iter().find(|s| s.name == name).unwrap().hash());
    let mut show = Show::default();
    let change: Vec<_> = (0..100).map(|i| show.frame(f64::from(i) / 25.0, Some(&game(if i < 50 { flash } else { rock }, 1)), &fx, &leds, None, None).colors).collect();
    assert!(steps(&change[49], &change[99]) > 100 && change.windows(2).skip(1).all(|w| steps(&w[0][15..], &w[1][15..]) < 40), "it comes in softly");
    // the police goes before it
    let chased = (0..30).map(|i| show.frame(4.0 + f64::from(i) / 25.0, Some(&Game { wanted: 3, ..game(rock, 1) }), &fx, &leds, None, None).colors).collect::<Vec<_>>();
    assert!(chased.windows(2).any(|w| steps(&w[0][195..], &w[1][195..]) > 100));
    // each light by itself: here only the keyboard stands still
    assert!(fx.set("radio_still_at", "keyboard") && radio_wanted(&game(flash, 1), &fx));
    let mut show = Show::default();
    let some: Vec<_> = (0..50).map(|i| show.frame(f64::from(i) / 10.0, Some(&game(flash, 1)), &fx, &leds, None, None).colors).collect();
    assert!(some.iter().skip(1).all(|f| f[15..132] == some[1][15..132]) && some.iter().any(|f| steps(&f[132..195], &some[1][132..195]) > 60) && some.iter().any(|f| steps(&f[195..], &some[1][195..]) > 60));
}

/// In a club every light has a brightness of its own, which changes nothing elsewhere and nothing of an alert; and the
/// lamps show the ambience where the music was not chosen for them.
#[test]
fn clubs_have_a_brightness_for_each_light_and_lamps_can_stay_out() {
    use vice_lights_core::{effects::{Led, Leds, Look}, game::Game, settings::Places, sound::Levels};
    let row = |n: i32, device: usize| (0..n).map(move |i| Led { x: f64::from(i) / f64::from(n - 1), y: 0.5, device });
    let keys = (0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 });
    let leds = Leds::new(keys.chain(row(20, 1)).chain(row(60, 2)).collect()).with_keyboards(vec![0]).with_mice(vec![1]);
    let parts = [0..132, 132..152, 152..212];
    // everything a light shows in ten seconds of music, added up: keyboard, mouse, PC, ceiling, sides, floor
    let sums = |g: Game, fx: &Settings| {
        let (mut show, mut levels, mut sums) = (Show::default(), Levels::synthetic(0.0), [0.0; 6]);
        for i in 0..250 {
            let t = f64::from(i) / 25.0;
            levels = if i == 0 { levels } else { Levels::synthetic(t) };
            let f = show.frame(t, Some(&g), fx, &leds, Some(&levels), None);
            for (sum, part) in sums.iter_mut().zip(&parts) {
                // as the eye has it: lights get it bent
                *sum += f.colors[part.clone()].iter().flat_map(|c| &c[..3]).map(|v| (f64::from(*v) / 255.0).powf(1.0 / 2.2)).sum::<f64>();
            }
            let l = f.looks.unwrap();
            let of = |l: Option<Look>| l.map_or(0.0, |l| l.level);
            [of(l.sky), of(l.left) + of(l.right), of(l.floor)].iter().zip(&mut sums[3..]).for_each(|(v, sum)| *sum += v);
        }
        sums
    };
    let names = ["keyboard", "mouse", "pc", "sky", "lamps", "floor"];
    let usual = Settings::default();
    for venue in 0..9 {
        let g = Game::in_venue(venue);
        for equalizer in [false, true] {
            let mut base = usual.clone();
            if equalizer {
                assert!(vice_lights_core::signature::VENUES.iter().all(|v| base.set(v, "equalizer")));
            }
            let all = sums(g, &base);
            for (n, name) in names.iter().enumerate() {
                let mut fx = base.clone();
                assert!(fx.set(&format!("club_bright_{name}"), "40"));
                let some = sums(g, &fx);
                for i in 0..6 {
                    let part = some[i] / all[i];
                    assert!(if i == n { (0.33..0.47).contains(&part) } else { part == 1.0 }, "{venue} {name} {equalizer}: {} has {part}", names[i]);
                }
            }
        }
    }
    let mut dark = usual.clone();
    names.iter().for_each(|n| assert!(dark.set(&format!("club_bright_{n}"), "5")));
    for g in [Game::NOON, Game { interior: 1, ..Game::NOON }, Game { vehicle: true, radio: 5, ..Game::NOON }] {
        assert_eq!(sums(g, &dark), sums(g, &usual), "only in clubs");
    }
    // the police is as bright as ever
    let chase = Game { wanted: 5, ..Game::in_venue(4) };
    let (a, b) = (sums(chase, &dark), sums(chase, &usual));
    assert!((0..6).all(|i| (a[i] / b[i] - 1.0).abs() < 0.02), "{a:?} {b:?}");
    // lamps that stay out show what they show in any other building; the PC dances on
    let mut out = usual.clone();
    assert!(out.set("sound_indoors_at", "keyboard, mouse, pc") && !out.sound_indoors_at.has(Places::ROOM));
    for venue in [0, 4, 7] {
        let (mut with, mut plain) = (Show::default(), Show::default());
        for i in 0..100 {
            let (t, g) = (f64::from(i) / 25.0, Game::in_venue(venue));
            let levels = Levels::synthetic(t);
            let f = with.frame(t, Some(&g), &out, &leds, Some(&levels), None);
            assert_eq!(f.looks, plain.frame(t, Some(&Game { interior_name: 7, ..g }), &out, &leds, None, None).looks, "{venue}");
            assert!(i < 30 || f.name == "music" && f.colors.iter().any(|c| c[3] > 0), "{venue}");
        }
    }
}

/// F7 to F12 fill up while a song plays, in the colours of its station. Without the game's times they stay as they were.
#[test]
fn f7_to_f12_show_how_far_the_song_is() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::{PLAYER, STATIONS}};
    let keys = || Leds::new((0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 }).collect()).with_keyboards(vec![0]);
    let (leds, plain) = (keys().with_song_keys((9..15).collect()), keys());
    let mut fx = Settings { sound: false, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard"));
    let radio = |name: &str| STATIONS.iter().find(|s| s.name == name).unwrap().hash();
    let play = |radio: i64, left: i64, length: i64, leds: &Leds, fx: &Settings| {
        let g = Game { vehicle: true, radio, track: 0x0352_91C5, left, length, ..Game::NOON };
        let mut show = Show::default();
        (0..10).map(|i| show.frame(f64::from(i) / 25.0, Some(&g), fx, leds, None, None).colors).last().unwrap()
    };
    let light = |c: &[u8; 4]| c[..3].iter().map(|v| i32::from(*v)).sum::<i32>();
    for name in ["Flash FM", "V-Rock", "Dirty South Classics", "WKTT", "Kaleidoscope FM"].map(radio).into_iter().chain([PLAYER]) {
        let [start, half, end] = [240, 120, 1].map(|left| play(name, left, 240, &leds, &fx));
        let without = play(name, 120, 240, &plain, &fx);
        assert!((0..132).all(|i| (9..15).contains(&i) || half[i] == without[i]), "{name:#x}"); // nothing else changes
        for key in 9..15 {
            assert!(light(&end[key]) > light(&start[key]) + 60, "{name:#x} {key}: {:?} {:?}", start[key], end[key]);
            assert!(if key < 12 { light(&half[key]) > light(&start[key]) + 60 } else { light(&half[key]) < light(&end[key]) - 60 }, "{name:#x} {key}");
        }
        assert_eq!(play(name, -1, -1, &leds, &fx), play(name, -1, -1, &plain, &fx));
        assert_eq!(play(name, 10, 25, &leds, &fx), play(name, 10, 25, &plain, &fx)); // an advertisement
        assert_ne!(play(name, 3600, 7231, &leds, &fx), play(name, 3600, 7231, &plain, &fx)); // a mix of two hours, as on Worldwide FM
    }
    // not without the station on the keyboard
    let off = Settings { radio: false, ..fx.clone() };
    assert_eq!(play(PLAYER, 120, 240, &leds, &off), play(PLAYER, 120, 240, &plain, &off));
}

/// What can be set for the stations: each part changes the picture where it means something, for a group or for one
/// station alone, and nothing else.
#[test]
fn every_station_can_be_tuned() {
    use vice_lights_core::{effects::{Led, Leds}, game::Game, station::{PLAYER, STATIONS}, tune::{PARTS, counts, talks}};
    let keys = (0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 });
    let mouse = (0..63).map(|i| Led { x: f64::from(i % 7) / 6.0, y: f64::from(i / 7) / 8.0, device: 1 });
    let leds = Leds::new(keys.chain(mouse).collect()).with_keyboards(vec![0]).with_mice(vec![1]);
    let mut fx = Settings { sound: false, sound_music_only: true, ..Settings::default() };
    assert!(fx.set("radio_at", "keyboard, mouse"));
    let play = |radio: i64, fx: &Settings| {
        let (mut show, game) = (Show::default(), Game { vehicle: true, radio, ..Game::NOON });
        (0..100).map(|i| {
            let t = f64::from(i) / 25.0;
            show.frame(t, Some(&game), fx, &leds, Some(&Levels::synthetic(t).times(0.5)), None).colors
        }).collect::<Vec<_>>()
    };
    let with = |of: &str, part: &str, value: f64| {
        let mut fx = fx.clone();
        assert!(fx.tunes.set(of, part, value));
        fx
    };
    for radio in STATIONS.iter().map(|s| s.hash()).chain([PLAYER]) {
        let name = STATIONS.iter().find(|s| s.hash() == radio).map_or("the phone", |s| s.name);
        let talk = name == "the phone" || talks(name);
        let (group, other) = if talk { ("talk", "music") } else { ("music", "talk") };
        let plain = play(radio, &fx);
        for (part, low, high, _) in PARTS {
            let far = if part == "bright" { 40.0 } else { high };
            let own = play(radio, &with(group, part, far));
            assert_eq!(own != plain, counts(part, talk), "{name} {part}");
            assert_eq!(play(radio, &with(other, part, far)), plain, "{name} {part}"); // not by the other group
            if name != "the phone" && ["voice", "bright"].contains(&part) {
                assert_eq!(play(radio, &with(name, part, far)), own, "{name} {part}"); // by itself as well
                let someone = if name == "V-Rock" { "Flash FM" } else { "V-Rock" };
                assert_eq!(play(radio, &with(someone, part, far)), plain, "{name} {part}");
            }
            // at its lowest nothing breaks, and no key goes out but by its brightness
            let least = play(radio, &with(group, part, low));
            assert!(part == "bright" || least[60..].iter().flatten().all(|c| c[..3].iter().max().unwrap() >= &10), "{name} {part}");
        }
    }
    // the wave can be off, and so can F7 to F12
    let song = |fx: &Settings, bar: bool| {
        let leds = Leds::new((0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 }).collect()).with_keyboards(vec![0]).with_song_keys((9..15).collect());
        let mut show = Show::default();
        (0..60).map(|i| {
            let g = Game { vehicle: true, radio: STATIONS[0].hash(), track: if i < 20 { 1 } else { 2 }, length: 200, left: if bar { 100 } else { -1 }, ..Game::NOON };
            show.frame(f64::from(i) / 25.0, Some(&g), fx, &leds, None, None).colors
        }).collect::<Vec<_>>()
    };
    let (no_wave, no_bar) = (Settings { radio_wave: 0.0, ..fx.clone() }, Settings { radio_bar: false, ..fx.clone() });
    assert!(song(&fx, false)[40] != song(&no_wave, false)[40] && song(&fx, false)[10] == song(&no_wave, false)[10]);
    assert!(song(&fx, true)[10] != song(&no_bar, true)[10] && song(&no_bar, true) == song(&no_bar, false));
}

/// A station has as many colours beside the keyboard as its picture, and all of them are seen: on a mouse, on a strip,
/// on two lamps as they take turns, and at once on many lamps at one place.
#[test]
fn every_colour_of_a_station_is_seen() {
    use vice_lights_core::{effects::{Led, Leds, Look}, game::Game, station::{Moves, STATIONS}};
    let strip = |n: i32, device: usize| (0..n).map(move |i| Led { x: f64::from(i) / f64::from(n - 1), y: 0.5, device });
    let leds = Leds::new(strip(11, 0).chain(strip(60, 1)).collect()).with_mice(vec![0]);
    let mut fx = Settings { sound: false, sky: false, speed: false, neon: false, ..Settings::default() };
    assert!(fx.set("radio_at", "mouse, pc, sky, lamps, floor"));
    // the same colour, however bright it is
    let alike = |a: [f64; 3], b: [u8; 3]| {
        let whole = |c: [f64; 3]| { let top = c.iter().copied().fold(1e-9, f64::max); c.map(|v| v / top) };
        let (a, b) = (whole(a), whole(b.map(|v| (f64::from(v) / 255.0).powf(2.2)))); // as it is sent
        (0..3).all(|i| (a[i] - b[i]).abs() < 0.12)
    };
    for s in STATIONS.iter().filter(|s| s.scene.is_some() || s.flag) {
        let (mut show, mut seen, mut lamps) = (Show::default(), vec![[false; 2]; s.colors.len()], vec![[false; 2]; s.colors.len()]);
        for i in 0..2400 {
            let f = show.frame(f64::from(i) / 20.0, Some(&Game { vehicle: true, radio: s.hash(), ..Game::NOON }), &fx, &leds, None, None);
            let looks = f.looks.unwrap();
            for (n, color) in s.colors.iter().enumerate() {
                for (part, range) in [0..11, 11..71].into_iter().enumerate() {
                    seen[n][part] |= f.colors[range].iter().any(|c| c[0].max(c[1]).max(c[2]) > 30 && alike([0, 1, 2].map(|i| f64::from(c[i])), *color));
                }
                for (side, look) in [looks.left, looks.right].into_iter().enumerate() {
                    lamps[n][side] |= look.unwrap().color == *color;
                }
            }
            // as many lamps at one place as there are colours: each has another one
            let many: Vec<Look> = (0..s.colors.len()).map(|n| looks.left.unwrap().lamp(n)).collect();
            assert!(many[0].color == looks.left.unwrap().color && (1..many.len()).all(|n| many[..n].iter().all(|o| o.color != many[n].color)), "{} {i}", s.name);
            assert!(s.colors.len() < 2 || looks.left.unwrap().color != looks.right.unwrap().color, "{} {i}", s.name);
        }
        // the flag moves on a mouse, and a rainbow has every colour there is
        assert!(s.flag || s.moves == Moves::Rainbow || seen.iter().all(|n| *n == [true; 2]), "{} {seen:?}", s.name);
        assert!(lamps.iter().all(|n| *n == [true; 2]), "{} {lamps:?}", s.name);
    }
}

/// The bass is far louder than all else in the music of a club: every light is to move all the same.
#[test]
fn the_equalizer_is_balanced_as_chosen_for_clubs_and_for_the_radio() {
    use vice_lights_core::effects::equalized;
    use vice_lights_core::game::CLUBS;
    use vice_lights_core::sound::{Levels, WINDOW};
    let tau = std::f64::consts::TAU;
    let song = |t: f64| 0.3 * (tau * 65.0 * t).sin() * (-(t % 0.5) * 18.0).exp() + 0.02 * (tau * 4000.0 * t).sin() * (-((t + 0.25) % 0.5) * 30.0).exp();
    let club = Game { interior: 7, interior_name: CLUBS[0], ..Game::NOON };
    let drive = Game { vehicle: true, radio: vice_lights_core::station::hash("radio_wktt"), ..Game::NOON };
    let (on, off) = (Settings { sound_music_only: true, ..Settings::default() }, Settings { sound_music_only: true, sound_balanced: false, ..Settings::default() });
    let bass = Settings { sound_music_only: true, sound_balanced_clubs: false, ..Settings::default() };
    let mut levels = Levels::default();
    let mut top = [[0.0f64; 2]; 6];
    for window in 0..(20 * 48000 / WINDOW) {
        let at = |i: usize| (window * WINDOW + i) as f64 / 48000.0;
        let side: Vec<f64> = (0..WINDOW).map(|i| song(at(i))).collect();
        levels.pure = true; // the game's own sound
        levels.feed(&side, &side, 48000.0, at(WINDOW), false);
        if at(0) > 10.0 {
            for (top, (g, fx)) in top.iter_mut().zip([(&club, &on), (&club, &off), (&drive, &on), (&drive, &bass), (&drive, &off), (&club, &bass)]) {
                let shown = equalized(g, fx, &levels);
                *top = [top[0].max(shown.bands[0].max(shown.bands[1])), top[1].max(shown.bands[6])];
            }
        }
    }
    assert!(top.iter().all(|t| t[0] > 0.9), "bass {top:?}");
    assert!(top[..4].iter().all(|t| t[1] > 0.9) && top[4..].iter().all(|t| t[1] < 0.2), "treble {top:?}"); // each by its own switch
}

/// Each club shows its own effect, on every light it was chosen for, and the equalizer where that was chosen.
#[test]
fn every_club_has_an_effect_of_its_own() {
    use vice_lights_core::effects::{Led, Leds, signature_at};
    use vice_lights_core::game::Game;
    use vice_lights_core::signature::{CHOICES, EFFECTS, VENUES};
    use vice_lights_core::sound::Levels;
    let leds = Leds::new((0..132).map(|i| Led { x: f64::from(i % 22) / 21.0, y: f64::from(i / 22) / 5.0, device: 0 }).chain((0..20).map(|i| Led { x: f64::from(i) / 19.0, y: 0.5, device: 1 })).collect()).with_keyboards(vec![0]);
    let usual = Settings::default();
    let named = |fx: &Settings, game: &Game| signature_at(game, fx).map(|n| EFFECTS[n].slug);
    let show = |fx: &Settings, game: &Game| {
        let mut show = Show::default();
        (0..100).map(|i| f64::from(i) * 0.05).map(|t| show.frame(t, Some(game), fx, &leds, Some(&Levels::synthetic(t)), None)).last().unwrap()
    };
    let chosen = ["spiral", "beams", "door", "jungle", "money", "tape", "pole", "sunset", "propeller"];
    for (venue, want) in chosen.into_iter().enumerate() {
        let game = Game::in_venue(venue);
        assert_eq!((game.venue(), game.in_club(), named(&usual, &game)), (Some(venue), true, Some(want)));
        let frame = show(&usual, &game);
        assert_eq!(frame.name, "music");
        // every lamp of the room shows the same, and that is bright
        let looks = frame.looks.unwrap();
        let lamps = [looks.left, looks.right, looks.sky, looks.floor].map(|l| l.map(|l| (l.color, l.level)));
        assert!(lamps.iter().all(|l| *l == lamps[0]) && lamps[0].is_some_and(|l| l.1 > 30.0), "{want} {lamps:?}");
        // the lamps as the equalizer has them, and the keyboard as the club has it
        let (mut old, mut all_old) = (usual.clone(), usual.clone());
        assert!(old.set("club_lamps", "equalizer") && all_old.set(VENUES[venue], "equalizer"));
        let (half, whole, new) = (show(&old, &game), show(&all_old, &game), show(&usual, &game));
        assert!(half.looks == whole.looks && half.looks != new.looks && half.colors == new.colors && half.colors != whole.colors, "{want}");
        // all five, and the equalizer, look different
        let mut seen: Vec<Vec<[u8; 4]>> = vec![];
        for (slug, _) in CHOICES[venue] {
            let mut fx = usual.clone();
            assert!(fx.set(VENUES[venue], slug));
            assert_eq!(named(&fx, &game), Some(slug).filter(|s| *s != "equalizer"));
            let colors = show(&fx, &game).colors;
            assert!(!seen.contains(&colors), "{slug}");
            seen.push(colors);
        }
        // nothing of it outside, with the radio on, or with the clubs switched off
        assert_eq!(named(&Settings { sound_indoors: false, ..usual.clone() }, &game), None);
        assert_eq!(named(&usual, &Game { headphones: true, radio: 130, ..game }), None);
    }
    assert_eq!((named(&usual, &Game::NOON), named(&usual, &Game { interior: 4, own_club: true, ..Game::NOON })), (None, None)); // one the player named: the equalizer
    assert!(!usual.clone().set("club_vyb", "nothing"));
    // where the keyboard was not chosen it keeps its own light
    let mut fx = usual.clone();
    assert!(fx.set("sound_indoors_at", "pc") && fx.set("interior_at", ""));
    let colors = show(&fx, &Game::in_venue(0)).colors;
    assert!(colors[..132].iter().all(|c| c[3] == 0) && colors[132..].iter().any(|c| c[..3].iter().any(|v| *v > 100)));
}

/// The game is paused, its map is open too: what shows while nothing happens, whatever happened a moment before.
#[test]
fn a_pause_shows_what_shows_when_nothing_happens() {
    let (mut fx, leds) = (Settings::default(), keyboard());
    everywhere(&mut fx);
    (fx.sky, fx.interior, fx.neon) = (true, true, false);
    let drive = Game { wanted: 4, health: 10, vehicle: true, speed: 90, siren: true, hour: 9, rain: 90, ..Game::NOON };
    let frame = |game: Game, fx: &Settings| Show::default().frame(50.0, Some(&game), fx, &leds, None, None);
    let calm = Settings { lightning: false, star_keys: false, ..fx.clone() };
    for (now, quiet) in [(drive, Game { hour: 9, rain: 90, ..Game::NOON }), (Game { interior: 4, ..drive }, Game { interior: 4, hour: 9, rain: 90, ..Game::NOON })] {
        let (paused, usual) = (frame(Game { paused: true, ..now }, &fx), frame(quiet, &calm));
        assert!(paused.colors == usual.colors && paused.looks == usual.looks && paused.looks.is_some() && !paused.listen);
        assert!(paused.colors.iter().any(|c| c[3] > 0) && paused.colors != frame(now, &fx).colors);
        assert_eq!(paused.name, "paused");
    }
    // Nothing chosen for that: all lights are their own. Nor when everything is switched off
    (fx.sky, fx.interior, fx.rain) = (false, false, false);
    for fx in [fx.clone(), Settings { enabled: false, sky: true, ..fx }] {
        let paused = frame(Game { paused: true, ..drive }, &fx);
        assert!(paused.looks.is_none() && paused.colors.iter().all(|c| c[3] == 0));
    }
}

/// From which condition of the engine on its light shows is chosen.
#[test]
fn the_damage_of_the_engine_starts_where_it_is_chosen() {
    let leds = keyboard();
    let lit = |engine: i64, percent: &str| {
        let mut fx = only_shots();
        everywhere(&mut fx);
        (fx.damage, fx.sky, fx.neon, fx.speed, fx.rain) = (true, false, false, false, false);
        assert!(fx.set("damage_percent", percent));
        let game = Game { vehicle: true, engine, ..Game::NOON };
        Show::default().frame(50.0, Some(&game), &fx, &leds, None, None).looks.unwrap().floor.is_some()
    };
    assert_eq!([39, 40, 41].map(|engine| lit(engine, "40")), [true, false, false]); // as before
    assert_eq!([79, 80].map(|engine| lit(engine, "80")), [true, false]);
    assert_eq!([0, 9, 10].map(|engine| lit(engine, "10")), [true, true, false]);
    assert_eq!([-1, 99, 100].map(|engine| lit(engine, "100")), [false, true, false]); // a whole one never does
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
