//! What the tour plays without the game.
use crate::game::{Game, JASON, LUCIA};
use crate::signature::VENUES;
use crate::station::STATIONS;
use crate::settings::{Places, Settings};

pub struct Scene {
    pub seconds: f64,
    pub title: &'static str,
    pub game: Game,
    pub music: bool,
}

const fn scene(seconds: f64, title: &'static str, game: Game) -> Scene {
    Scene { seconds, title, game, music: false }
}

const NIGHT: Game = Game { hour: 23, ..Game::NOON };
const DRIVE: Game = Game { vehicle: true, radio: 305, ..NIGHT };
/// After the scene with the money.
const RICH: Game = Game { hour: 14, cash: 5100, ..Game::NOON };
const LATER: Game = Game { hour: 15, ..RICH };

pub const TOUR: [Scene; 22] = [
    scene(5.0, "Midday", Game::NOON),
    scene(5.0, "Sunset in Vice City", Game { hour: 19, minute: 45, ..Game::NOON }),
    scene(7.0, "Neon night", NIGHT),
    scene(4.0, "Driving, radio on", Game { speed: 40, ..DRIVE }),
    scene(4.0, "Faster", Game { speed: 120, ..DRIVE }),
    Scene { seconds: 8.0, title: "Sound mode: the lights dance to the radio", game: Game { speed: 80, ..DRIVE }, music: true },
    scene(4.0, "Top speed, another station", Game { speed: 200, radio: 130, ..DRIVE }),
    scene(5.0, "One star", Game { vehicle: true, speed: 150, wanted: 1, info: 1, ..NIGHT }),
    scene(5.0, "Three stars: the ceiling joins in", Game { wanted: 3, info: 0, ..NIGHT }),
    scene(5.0, "Five stars: the whole room", Game { wanted: 5, info: 1, ..NIGHT }),
    scene(4.0, "Cops lost: green wave", NIGHT),
    scene(3.0, "Taking a hit", Game { health: 70, ..NIGHT }),
    scene(6.0, "Low health: heartbeat", Game { health: 20, ..NIGHT }),
    scene(3.0, "Better again", Game { hour: 10, ..Game::NOON }),
    scene(3.0, "Money", Game { hour: 10, ..RICH }),
    scene(7.0, "Swimming", Game { swim: true, ..RICH }),
    scene(6.0, "Under water", Game { swim: true, under: true, ..RICH }),
    scene(4.0, "Focus", Game { focus: true, ..RICH }),
    scene(6.0, "On fire", Game { fire: true, ..RICH }),
    scene(6.0, "Rain", Game { rain: 100, ..LATER }),
    scene(4.0, "Indoors", Game { interior: 1, ..LATER }),
    scene(6.0, "WASTED", Game { health: 0, ..LATER }),
];

/// The scene at this moment of the tour, None when it is over.
pub fn at(mut elapsed: f64) -> Option<&'static Scene> {
    TOUR.iter().find(|s| {
        let now = elapsed < s.seconds;
        elapsed -= s.seconds;
        now
    })
}

/// What shows one effect by itself, over and over. Empty for a name that is not an effect with scenes.
pub fn trial(effect: &str) -> Vec<Scene> {
    const DAY: Game = Game::NOON;
    let play = |scenes: &[(f64, Game)]| scenes.iter().map(|&(seconds, game)| scene(seconds, "", game)).collect::<Vec<_>>();
    let music = |game| vec![Scene { seconds: 600.0, title: "", game, music: true }];
    let hour = |hour| (1.6, Game { hour, ..DAY });
    match effect {
        // a whole chase: nobody knows who it was, they are on their way, they see the player and it gets worse star by
        // star, they lose sight, and the area is watched until they do not know the player any more
        "police" => {
            let mut scenes = vec![(3.0, Game { wanted: 1, info: 1, heat: 1, known: 0, ..NIGHT }), (3.0, Game { wanted: 1, info: 1, ..NIGHT })];
            scenes.extend((1..=6).map(|wanted| (1.5, Game { wanted, info: 0, ..NIGHT })));
            scenes.extend([(4.0, Game { wanted: 6, info: 1, ..NIGHT }), (4.0, Game { heat: 6, known: 1, ..NIGHT }), (6.0, Game { heat: 6, known: 0, ..NIGHT })]);
            play(&scenes)
        }
        // one star after the other, a moment without any, and then all six through what the police know: nobody knows
        // who it was, the same as it flashes, they are on their way, they see the player, they lost sight
        "star_keys" => {
            let all = Game { wanted: 6, ..NIGHT };
            let mut scenes: Vec<_> = (1..=6).map(|wanted| (0.75, Game { wanted, info: 0, ..NIGHT })).collect();
            scenes.extend([(0.5, NIGHT), (3.0, Game { info: 1, heat: 1, known: 0, ..all }), (2.0, Game { info: 1, screen: 6, count: 6, blink: true, ..all }), (6.0, Game { info: 1, ..all }), (2.5, Game { info: 0, ..all }), (4.0, Game { info: 1, ..all }), (0.5, NIGHT)]);
            play(&scenes)
        }
        // the search dies down star by star, then all six as they are once the police do not know the
        // player any more, and as they flash shortly before the end
        "star_heat" => {
            let mut scenes: Vec<_> = (1..=6).rev().map(|heat| (0.75, Game { heat, known: 1, ..NIGHT })).collect();
            scenes.extend([(0.5, NIGHT), (6.0, Game { heat: 6, known: 0, ..NIGHT }), (3.0, Game { heat: 6, known: 1, blink: true, ..NIGHT }), (0.5, NIGHT)]);
            play(&scenes)
        }
        "low_health" => play(&[(60.0, Game { health: 20, ..NIGHT })]),
        "hit" => play(&[(1.5, NIGHT), (1.0, Game { health: 80, ..NIGHT })]),
        "shots" => play(&[(1.0, NIGHT), (1.0, Game { shots: 1, ..NIGHT }), (1.0, Game { shots: 2, ..NIGHT })]),
        "blasts" => play(&[(1.0, NIGHT), (3.0, Game { blast: true, ..NIGHT })]),
        "escaped" => play(&[(1.5, Game { wanted: 2, ..NIGHT }), (4.0, NIGHT)]),
        "dead" => play(&[(5.0, Game { health: 0, ..NIGHT }), (1.5, NIGHT)]),
        // a chase, and then they have him: long enough for all of it
        "busted" => play(&[(1.5, Game { wanted: 3, info: 0, ..NIGHT }), (3.0, Game { arrest: 1, ..NIGHT }), (8.0, Game { arrest: 2, ..NIGHT }), (2.0, NIGHT)]),
        "cash" => play(&[(1.0, DAY), (2.5, RICH)]),
        "character" => {
            let (jason, lucia) = (Game { character: JASON, ..NIGHT }, Game { character: LUCIA, ..NIGHT });
            play(&[(3.0, Game { switching: true, ..jason }), (4.0, lucia), (3.0, Game { switching: true, ..lucia }), (4.0, jason)])
        }
        "sky" => play(&[5, 7, 9, 12, 16, 18, 19, 20, 21, 23].map(hour)),
        "neon" => play(&[(60.0, NIGHT)]),
        // one station for each way to move
        "radio" => ["Flash FM", "Honey FM", "V-Rock", "Cocoteo FM", "Leonida Jazz Radio", "WKTT", "Kaleidoscope FM"].iter().filter_map(|name| STATIONS.iter().find(|s| s.name == *name)).map(|s| Scene { seconds: 4.0, title: "", game: Game { vehicle: true, radio: s.hash(), ..DAY }, music: true }).collect(),
        "speed" => play(&[0, 50, 100, 150, 200, 100].map(|speed| (1.5, Game { vehicle: true, speed, ..NIGHT }))),
        "damage" => play(&[100, 35, 20, 4].map(|engine| (3.0, Game { vehicle: true, speed: 60, engine, ..NIGHT }))),
        "flying" => play(&[(6.0, Game { chute: true, ..DAY }), (4.0, Game { chute: true, ..NIGHT }), (2.0, DAY)]),
        "jump" => play(&[(1.0, Game { vehicle: true, speed: 120, ..NIGHT }), (2.5, Game { vehicle: true, speed: 120, air: true, ..NIGHT }), (1.0, Game { vehicle: true, speed: 90, ..NIGHT })]),
        "water" => play(&[(6.0, Game { swim: true, ..DAY }), (6.0, Game { swim: true, under: true, ..DAY })]),
        "focus" => play(&[(4.0, Game { focus: true, ..DAY }), (2.0, DAY)]),
        "fire" => play(&[(5.0, Game { fire: true, ..DAY }), (1.0, DAY)]),
        "rain" => play(&[(4.0, Game { rain: 100, ..DAY }), (4.0, Game { rain: 100, wind: 15, ..DAY }), (4.0, Game { snow: 100, ..DAY }), (3.0, DAY)]),
        "lightning" => play(&[(60.0, Game { rain: 100, ..NIGHT })]),
        "interior" => play(&[(4.0, Game { interior: 1, ..DAY }), (4.0, DAY)]),
        "sound" | "sound_radio" => music(DRIVE),
        // one club after the other
        "sound_indoors" => (0..VENUES.len()).map(|venue| Scene { seconds: 6.0, title: "", game: Game::in_venue(venue), music: true }).collect(),
        _ if VENUES.contains(&effect) => music(Game::in_venue(VENUES.iter().position(|v| *v == effect).unwrap_or(0))),
        _ => vec![],
    }
}

/// The scene at this moment of scenes that repeat.
pub fn again(scenes: &[Scene], elapsed: f64) -> Option<&Scene> {
    let mut left = elapsed % scenes.iter().map(|s| s.seconds).sum::<f64>();
    scenes.iter().find(|s| {
        left -= s.seconds;
        left < 0.0
    })
}

/// The settings for trying out one effect: it is on, whatever its switch says, where the user wants it. "No
/// flashes" stays as the user has it.
pub fn trial_settings(effect: &str, fx: &mut Settings) {
    fx.enabled = true;
    fx.room = true;
    let radio = fx.radio;
    fx.set(effect, "true");
    // Every test shows its own effect: the stars by themselves, and none over the others. Only the police are a
    // whole chase, as in the game: with the stars and the green wave at its end, each if it is switched on
    let stars = effect.starts_with("star_");
    if effect != "police" {
        (fx.star_keys, fx.star_heat) = (stars, stars);
    }
    if stars {
        fx.room = false;
        for other in ["police", "low_health", "hit", "shots", "blasts", "escaped", "dead", "busted", "cash", "character", "sky", "neon", "radio", "speed", "damage", "flying", "jump", "water", "focus", "fire", "rain", "lightning", "interior"] {
            fx.set(other, "false");
        }
    }
    // The radio shows what was chosen for each light, the equalizer or the station; and the station, if neither was
    let equalizer = fx.sound && fx.sound_radio && fx.sound_radio_at != Places::NONE;
    match effect {
        "radio" => fx.radio = radio || !equalizer,
        "sound_indoors" => fx.sound = true,
        _ if VENUES.contains(&effect) => (fx.sound, fx.sound_indoors) = (true, true),
        "sound" | "sound_radio" => {
            (fx.sound, fx.sound_radio) = (true, true);
            if fx.sound_radio_at == Places::NONE {
                fx.sound_radio_at = Places::ALL;
            }
        }
        _ => fx.sound = false,
    }
    fx.ambilight = effect == "ambilight";
}
