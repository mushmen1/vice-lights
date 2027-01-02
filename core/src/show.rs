//! One frame: what the game says, what is heard and seen, and out of it everything the lights show.
use crate::effects::{self, Alerts, CLEAR, Director, Grid, Leds, Looks, Rgba};
use crate::game::Game;
use crate::paint;
use crate::settings::{Places, Settings};
use crate::signature::Hall;
use crate::sound::Levels;

#[derive(Default)]
pub struct Show {
    /// The police have seen the player during this chase: from then on, unseen stars flash where the game does not say itself.
    seen: bool,
    /// What the police knew last in this chase, and when that was.
    info: Option<(i64, f64)>,
    alerts: Alerts,
    director: Director,
    /// What the effects of the clubs hear.
    hall: Hall,
}

impl Show {
    /// For trying out one effect: lightning strikes every few seconds.
    pub fn trial() -> Self {
        let mut show = Self::default();
        show.director.bolts = (1.5, 3.0);
        show
    }
}

pub struct Frame {
    /// What is going on, for the status line.
    pub name: String,
    /// None: the room is not ours and gets its own light back.
    pub looks: Option<Looks>,
    pub colors: Vec<Rgba>,
    /// Whether sound can matter at all right now. Nobody listens otherwise.
    pub listen: bool,
    /// Whether the picture on the screen can matter.
    pub watch: bool,
}

const WHITE: Rgba = [255; 4];
/// They know what he looks like, and do not see him.
const GREY: Rgba = [90, 90, 90, 255];

/// A star for somebody they do not know: only an outline in the game. A key has none: faint, and it breathes, as the red
/// one does. What is still is for somebody they know.
fn hollow(now: f64) -> Rgba {
    let v = breath(now, 8.0, 44.0);
    [v, v, v, 255]
}

/// White and nearly off in turn: an officer watches. No flashes wanted: a steady dim white.
fn flash(now: f64, fx: &Settings) -> Rgba {
    match (now * 3.0) as i64 % 2 {
        _ if fx.calm => [150, 150, 165, 255],
        0 => WHITE,
        _ => [12, 12, 14, 255],
    }
}

/// Grey and nearly off in turn, slower: he gets away. No flashes wanted: steady.
fn fading(now: f64, fx: &Settings) -> Rgba {
    if fx.calm || (now * 2.0) as i64 % 2 == 0 { GREY } else { [6, 6, 6, 255] }
}

/// A slow, soft swell between two strengths, once in three seconds.
fn breath(now: f64, low: f64, high: f64) -> u8 {
    ((low + high) / 2.0 - (high - low) / 2.0 * (now * std::f64::consts::TAU / 3.0).cos()).round() as u8
}

impl Show {
    /// `game` is None while there is none, or it loads. `now` counts seconds and never goes back.
    pub fn frame(&mut self, now: f64, game: Option<&Game>, fx: &Settings, leds: &Leds, levels: Option<&Levels>, screen: Option<&Grid>) -> Frame {
        let dark = |name: &str| Frame { name: name.into(), looks: None, colors: vec![CLEAR; leds.len()], listen: false, watch: false };
        let Some(game) = game else {
            return dark(if fx.enabled { "waiting" } else { "off" });
        };
        let name = self.alerts.update(game, now, fx);
        if !fx.enabled {
            return dark("off");
        }
        if game.paused {
            return self.resting(now, game, fx, leds);
        }
        let follow = effects::radio_wanted(game, fx);
        let listen = follow || effects::sound_wanted(game, fx);
        let heard = levels.filter(|l| follow && (l.pure || !fx.sound_music_only));
        let tune = fx.tunes.playing(game);
        let tuned = heard.map(|l| l.clone().tuned(&tune));
        let heard = tuned.as_ref();
        self.director.beat.hear(now, heard, fx.calm, tune.react / 100.0);
        self.director.song(now, game);
        self.director.stage.plays(now, game.left, game.length);
        self.director.stage.hear(now, heard, self.director.beat.live, &tune);
        let dancing = levels.filter(|l| effects::sound_on(game, fx, l, now));
        let shown = dancing.map(|l| effects::equalized(game, fx, l));
        let dancing = shown.as_ref();
        // an effect of a club has a part for each of the three, whatever the equalizer does
        let club = levels.filter(|_| dancing.is_some() && effects::signature_at(game, fx).is_some()).map(|l| l.evened().times(fx.sound_strength / 100.0));
        self.hall.hear(now, club.as_ref(), fx.calm);
        let wants = |at: Places| at.has(Places::PC.and(Places::ROOM).and(Places::MOUSE).and(Places::KEYBOARD));
        let watch = fx.ambilight && wants(fx.ambilight_at) && dancing.is_none();
        let screen = screen.filter(|_| watch);
        let (looks, mut colors) = self.lights(now, game, fx, leds, dancing, screen);
        // The same frame once more for the mouse and the keyboard, with what was chosen for each
        for (devices, own) in [(leds.mice(), Places::MOUSE), (leds.keyboards(), Places::KEYBOARD)] {
            if !devices.is_empty() {
                let (_, theirs) = self.lights(now, game, &fx.for_device(own), leds, dancing, screen);
                leds.lay(devices, &mut colors, &theirs);
            }
        }
        self.seen = match game.screen {
            2 => true,
            1 | 4 | 6 => self.seen,
            0 | 3 | 5 | 7 => false,
            _ => game.wanted > 0 && game.alert != 0 && (self.seen || game.info == 0),
        };
        self.info = match (game.wanted, game.info, self.info) {
            (..=0, ..) => None,
            // the number of stars can be there a moment before the rest: a chase starts grey
            (_, ..=-1, None) => Some((1, now)),
            (_, ..=-1, last) => last,
            (_, info, _) => Some((info, now)),
        };
        // The bars go over the stars as well
        let bars = self.alerts.is_busted() && fx.busted_at.has(Places::KEYBOARD);
        if fx.star_keys && !bars && let Some((count, lit)) = self.stars(now, game, fx) {
            for (star, &led) in leds.star_keys().iter().enumerate() {
                if let Some(color) = colors.get_mut(led) {
                    *color = if ((star % 6) as i64) < count { lit } else { [0, 0, 0, 255] };
                }
            }
        }
        if game.black {
            // The picture is black: so is everything else, but for what nothing was chosen for
            let colors = colors.iter().map(|c| if c[3] > 0 { [0, 0, 0, 255] } else { CLEAR }).collect();
            return Frame { name: "black".into(), looks: Some(looks.black()), colors, listen, watch };
        }
        let name = if dancing.is_some() && name == "normal" { "music".into() } else { name };
        Frame { name, looks: Some(looks), colors, listen, watch }
    }

    /// While the game is paused, its map is open as well: what always shows here while nothing happens, the sky or the lamps
    /// of the building and the weather. No music, no radio, no police, no flashes. Where nothing is chosen for that, the
    /// lights are their own.
    fn resting(&self, now: f64, game: &Game, fx: &Settings, leds: &Leds) -> Frame {
        let quiet = Game { hour: game.hour, minute: game.minute, rain: game.rain, snow: game.snow, interior: game.interior, ..Game::NOON };
        let calm = Settings { lightning: false, ambilight: false, sound: false, star_keys: false, ..fx.clone() };
        let frame = Self::default().frame(now, Some(&quiet), &calm, leds, None, None);
        Frame { name: "paused".into(), looks: frame.looks.filter(|looks| *looks != Looks::default()), listen: false, watch: false, ..frame }
    }

    /// The bass, the mids and the treble as the effects of the clubs have them, for the log.
    pub fn in_club(&self) -> [f64; 3] {
        [self.hall.bass, self.hall.mids, self.hall.treble]
    }

    /// How many stars there are, and the colour of a lit one.
    fn stars(&self, now: f64, game: &Game, fx: &Settings) -> Option<(i64, Rgba)> {
        // How many of them, however far the counting has come
        let count = [game.count, game.wanted, game.alert - 1].into_iter().find(|n| *n > 0).unwrap_or(1).min(6);
        let grey = || if game.known == 0 { hollow(now) } else { GREY };
        // shortly before they give up the area the red ones flash, as grey ones do
        let on = (now * 2.0) as i64 % 2 == 0;
        let red = || match game.known {
            known if game.blink && !fx.calm => [match (known, on) { (0, true) => 80, (0, false) => 3, (_, true) => 255, _ => 14 }, 0, 0, 255],
            0 => [breath(now, 12.0, 90.0), 0, 0, 255],
            _ => [255, 0, 0, 255],
        };
        match game {
            // The game says itself what it draws: that comes first, and at once
            Game { screen: 0, .. } => (game.alert == 1).then(|| (1, flash(now, fx))),
            // grey is for somebody they know something of, also if that is what is not read here: a weapon, the other one
            // of the two or a camera
            Game { screen: 1, .. } => Some((count, GREY)),
            // somebody saw something, or is about to call them: there is no chase yet, and there may never be one
            Game { screen: 7, .. } => Some((game.count.clamp(1, 6), flash(now, fx))),
            // whatever colour they have, they flash when the game says so
            Game { screen: 6, blink: true, .. } if !fx.calm => Some((count, if on { [44, 44, 44, 255] } else { [2, 2, 2, 255] })),
            Game { screen: 6, .. } => Some((count, hollow(now))),
            Game { screen: 2, blink: true, .. } if !fx.calm => Some((count, if on { WHITE } else { [12, 12, 14, 255] })),
            Game { screen: 2, .. } => Some((count, WHITE)),
            Game { screen: 4, .. } => Some((count, fading(now, fx))),
            // an officer looks at him in the area of the heat: the game itself changes between the two
            Game { screen: 5, .. } if !fx.calm => fx.star_heat.then_some((count, WHITE)),
            Game { screen: 3 | 5, .. } => fx.star_heat.then(|| (if game.count > 0 { count } else { game.heat.max(1) }, red())),
            // stars that are left once no chase runs are none in the game's own picture
            Game { wanted: 1.., alert: -1 | 1.., .. } => Some((game.wanted, self.star(now, game, fx))),
            // the first star shows a while before the game counts one, and as long as they look for the player nothing is red
            Game { alert: 2.., .. } => Some((game.alert - 1, grey())),
            // the search that goes on: a slow breath once they do not know the player any more
            Game { heat: 1.., .. } if fx.star_heat => Some((game.heat, red())),
            Game { alert: 1, .. } => Some((1, flash(now, fx))),
            _ => None,
        }
    }

    /// A lit star as the game draws it: grey until the police saw the player, white while they do, flashing
    /// once they lost sight. Gold when the game does not say.
    fn star(&self, now: f64, game: &Game, fx: &Settings) -> Rgba {
        match self.info.filter(|(_, at)| now - at < 1.5).map_or(-1, |(info, _)| info) {
            0 => WHITE,
            // where the game does not say what it draws, who was seen before gets away
            1 if self.seen => fading(now, fx),
            1 if game.known == 0 => hollow(now),
            1 => GREY,
            _ => [255, 190, 0, 255],
        }
    }

    /// The room's looks and the colour of every light of the PC.
    fn lights(&mut self, now: f64, game: &Game, fx: &Settings, leds: &Leds, dancing: Option<&Levels>, screen: Option<&Grid>) -> (Looks, Vec<Rgba>) {
        let pc = |at: Places| at.has(Places::PC);
        let base = match (dancing, screen) {
            (Some(levels), _) if pc(effects::equalizer_at(game, fx)) => Some(match effects::signature_at(game, fx) {
                Some(effect) => self.hall.lights(effect, leds),
                None => effects::pc_sound(levels, leds, game, now),
            }),
            (_, Some(screen)) if pc(fx.ambilight_at) => effects::pc_screen(screen, leds).map(|mut colors| {
                effects::dim(&mut colors, fx.ambilight_brightness);
                colors
            }),
            _ => None,
        };
        let (looks, base) = self.director.look(&self.alerts, game, now, fx, leds, dancing, screen, &self.hall, base);
        let mut colors = self.alerts.pc(now, leds, fx, base);
        effects::dim(&mut colors, fx.pc_brightness);
        if fx.gradient {
            paint::for_leds(&mut colors);
        }
        (looks, colors)
    }
}
