//! One frame: what the game says, what is heard and seen, and out of it everything the lights show.
use crate::effects::{self, Alerts, CLEAR, Director, Grid, Leds, Looks, Rgba};
use crate::game::Game;
use crate::paint;
use crate::settings::{Places, Settings};
use crate::signature::Hall;
use crate::sound::Levels;

#[derive(Default)]
pub struct Show {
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

impl Show {
    /// `game` is None while there is none, or it loads. `now` counts seconds and never goes back.
    pub fn frame(&mut self, now: f64, game: Option<&Game>, fx: &Settings, leds: &Leds, levels: Option<&Levels>, screen: Option<&Grid>) -> Frame {
        let dark = |name: &str| Frame { name: name.into(), looks: None, colors: vec![CLEAR; leds.len()], listen: false, watch: false };
        let Some(game) = game else {
            return dark(if fx.enabled { "waiting" } else { "off" });
        };
        let name = self.alerts.update(game, now, fx);
        if !fx.enabled || game.paused {
            return dark("off");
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
        let watch = fx.ambilight && fx.ambilight_at != Places::NONE && dancing.is_none();
        let screen = screen.filter(|_| watch);
        let (looks, mut colors) = self.lights(now, game, fx, leds, dancing, screen);
        // The same frame once more for the mouse and the keyboard, with what was chosen for each
        for (devices, own) in [(leds.mice(), Places::MOUSE), (leds.keyboards(), Places::KEYBOARD)] {
            if !devices.is_empty() {
                let (_, theirs) = self.lights(now, game, &fx.for_device(own), leds, dancing, screen);
                leds.lay(devices, &mut colors, &theirs);
            }
        }
        if game.black {
            // The picture is black: so is everything else
            return Frame { name: "black".into(), looks: Some(looks.black()), colors: vec![[0, 0, 0, 255]; leds.len()], listen, watch };
        }
        let name = if dancing.is_some() && name == "normal" { "music".into() } else { name };
        Frame { name, looks: Some(looks), colors, listen, watch }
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
