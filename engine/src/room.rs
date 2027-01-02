//! The lights of the room: what they are to show goes to them in good order, without flooding a bridge, and
//! what they were before comes back. How a light is reached is a `Bridge`'s business; only one is used at a time.
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use vice_lights_core::effects::{LAMPS, Look, Looks};

use crate::audio::Switch;
use crate::config::{PLACES, Store, texts};
use crate::ha::Account;
use crate::hue::Hue;
use crate::lock;

/// Light commands per second; a Hue bridge takes about 10.
const MAX_PER_SECOND: f64 = 9.0;
/// No news from the game for this long (loading screens): keep the last look.
pub const HOLD_SECONDS: f64 = 20.0;
/// The lamps fade back for two seconds: before this is over nobody can tell what they are like.
const FADED: f64 = 2.6;
/// How often a place that cannot be put back is tried again.
const TRIES: u32 = 5;
/// Which places were put back last, with their lights; its age says whether they still fade.
const BACK: &str = "room-back.json";
/// What the lamps were like, what was sent to put them back and what the bridge said to it.
const LOG: &str = "Lamps.log";

/// A way to the lights of a room.
pub trait Bridge: Send + Sync {
    /// What the names of its lights begin with.
    fn prefix(&self) -> &'static str;
    /// The file that says which places are not put back yet.
    fn marker(&self) -> &'static str;
    /// Whether it is set up.
    fn ready(&self) -> bool;
    /// Every light, the ones with colour first.
    fn lights(&self) -> Result<Vec<Value>, String>;
    /// Remembers what these lights are like, under the name of a place.
    fn remember(&self, place: &str, lights: &[String]) -> Result<(), String>;
    fn restore(&self, place: &str) -> Result<(), String>;
    /// Drops what is remembered: it cannot be put back any more, or is.
    fn drop_remembered(&self) {}
    /// Drops what is remembered under this name.
    fn forget(&self, _place: &str) {}
    /// How often places are put back once more when they have faded, see `settle`.
    fn rounds(&self) -> u32 {
        0
    }
    /// The same once more, and what only comes then: a lamp may have missed it, and the bridge does not tell. `round`: 0
    /// for the first time.
    fn settle(&self, _places: &[String], _round: u32) {}
    /// A level of 0 is off. `effect`: one the lamps play by themselves, instead of the colour. `stop`: they play one now.
    fn set(&self, lights: &[String], look: &Look, effect: Option<&str>, stop: bool) -> Result<(), String>;
    fn off(&self, light: &str) -> Result<bool, String>;

    /// Show which light this is: a colour for a moment, then as it was.
    fn blink(&self, light: &str) -> Result<(), String> {
        let lights = [light.to_string()];
        self.remember("test", &lights)?;
        self.set(&lights, &Look { color: [255, 60, 160], level: 255.0, seconds: 0.0, fire: false, flash: true, shades: None, lamps: None }, None, false)?;
        std::thread::sleep(Duration::from_millis(1200));
        let done = self.restore("test");
        self.forget("test");
        done
    }
}

/// The way the user chose: "ha" or "hue". Without a choice, the one that is set up.
pub fn source(data: &Value) -> &'static str {
    let set = |part: &str, keys: &[&str]| keys.iter().any(|k| data[part][*k].as_str().is_some_and(|v| !v.is_empty()));
    match data["room_source"].as_str() {
        Some("hue") => "hue",
        Some("ha") => "ha",
        _ if !set("ha", &["token", "refresh_token"]) && set("hue", &["key"]) => "hue",
        _ => "ha",
    }
}

pub fn chosen(store: &Arc<Store>, account: &Arc<Account>) -> Arc<dyn Bridge> {
    if source(&store.get()) == "hue" { Arc::new(Hue::new(store.clone())) } else { account.clone() }
}

/// Whether the eye would notice: small steps are saved for the moments that need the bridge.
fn differs(new: &Look, old: Option<&Look>) -> bool {
    let Some(old) = old.filter(|old| old.fire == new.fire) else { return true };
    if new.fire {
        return false; // the lamp plays it by itself
    }
    let apart = |color: [u8; 3], level: f64, was: ([u8; 3], f64)| color.iter().zip(was.0).any(|(a, b)| a.abs_diff(b) > 10) || (level - was.1).abs() > (was.1 * 0.08).max(5.0);
    if new.lamps.is_some() || old.lamps.is_some() {
        // each lamp by itself
        return (0..LAMPS).any(|n| {
            let (new, old) = (new.lamp(n), old.lamp(n));
            apart(new.color, new.level, (old.color, old.level))
        });
    }
    new.shades != old.shades && new.shades.is_some() || apart(new.color, new.level, (old.color, old.level))
}

fn place(looks: &Looks, name: &str) -> Option<Look> {
    match name {
        "sky" => looks.sky,
        "left" => looks.left,
        "right" => looks.right,
        _ => looks.floor,
    }
}

#[derive(Default)]
struct Shared {
    switch: Switch,
    want: Mutex<Option<Looks>>,
    /// The latest flash for each of `PLACES` that was not sent yet, and when it was wanted.
    flashes: Mutex<[Option<(Look, Instant)>; 4]>,
    status: Mutex<String>,
}

/// Sends looks on a thread of its own; a slow network never holds up the PC's lights. Before it touches a
/// place it has Home Assistant remember that place's lights, and puts them back when the place is no longer
/// wanted or this ends.
pub struct Room {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Room {
    /// `taken` is called once, before the first light is touched.
    pub fn start(bridge: Arc<dyn Bridge>, store: Arc<Store>, taken: Box<dyn FnOnce() + Send>) -> Self {
        let shared = Arc::new(Shared::default());
        let s = shared.clone();
        let thread = std::thread::spawn(move || {
            // The user may have chosen the other way since a run that ended badly
            for other in ways(&store).into_iter().filter(|b| b.marker() != bridge.marker()) {
                Hand::new(other, store.clone()).recover(&|| s.switch.stopped());
            }
            let mut hand = Hand::new(bridge, store);
            hand.taken = Some(taken);
            hand.run(&s);
        });
        Self { shared, thread: Some(thread) }
    }

    /// None: the room gets its own light back.
    pub fn want(&self, looks: Option<Looks>) {
        for (name, flash) in PLACES.iter().zip(lock(&self.shared.flashes).iter_mut()) {
            if let Some(look) = looks.and_then(|l| place(&l, name)).filter(|l| l.flash) {
                let since = flash.map_or(Instant::now(), |f| f.1);
                *flash = Some((look, since));
            }
        }
        *lock(&self.shared.want) = looks;
    }

    pub fn status(&self) -> String {
        lock(&self.shared.status).clone()
    }
}

impl Room {
    /// Has every light put back, without waiting for it.
    pub fn end(&self) {
        self.shared.switch.stop();
    }

    /// Puts every light back and waits until that is done.
    pub fn close(&mut self) {
        self.end();
        let _ = self.thread.take().map(JoinHandle::join);
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        self.close();
    }
}

/// Every way to the lights of a room.
fn ways(store: &Arc<Store>) -> [Arc<dyn Bridge>; 2] {
    [Arc::new(Account::new(store.clone())), Arc::new(Hue::new(store.clone()))]
}

/// Whether the last run ended without putting the room's lights back.
pub fn left_behind(store: &Store) -> bool {
    ["room-active", "room-active-hue"].iter().any(|m| store.folder.join(m).is_file())
}

/// Puts them back now, whichever way they were touched.
pub fn recover(store: Arc<Store>) {
    for bridge in ways(&store) {
        Hand::new(bridge, store.clone()).recover(&|| false);
    }
}

/// A line for the log of the lamps, which only the user reads.
pub fn log(store: &Store, text: &str) {
    if store.get()["logs"] == false {
        return;
    }
    let file = store.folder.join(LOG);
    let _ = std::fs::create_dir_all(&store.folder);
    let long = std::fs::metadata(&file).is_ok_and(|m| m.len() > 300_000);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).write(true).append(!long).truncate(long).open(file) {
        use std::io::Write;
        let _ = writeln!(file, "{}  {text}", crate::radio::clock());
    }
}

/// Notes that the lights of these places fade back from now on.
fn fades(store: &Store, places: &HashMap<String, Vec<String>>) {
    let _ = std::fs::create_dir_all(&store.folder);
    let _ = std::fs::write(store.folder.join(BACK), json!(places).to_string());
}

/// This light was shown to the user and fades back.
pub fn blinked(store: &Store, light: &str) {
    let mut places = if fading(store).is_some() { put_back(store) } else { HashMap::new() };
    places.insert("test".into(), vec![light.into()]);
    fades(store, &places);
}

/// For how much longer lamps fade back, whoever put them back: this run, or one that has just ended.
fn fading(store: &Store) -> Option<f64> {
    let since = std::fs::metadata(store.folder.join(BACK)).ok()?.modified().ok()?;
    let left = FADED - SystemTime::now().duration_since(since).unwrap_or_default().as_secs_f64();
    (left > 0.0).then_some(left)
}

/// The places that were put back and the lights there.
fn put_back(store: &Store) -> HashMap<String, Vec<String>> {
    std::fs::read(store.folder.join(BACK)).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
}

/// Whether `settle` has something to do.
pub fn unsettled(store: &Store) -> bool {
    store.folder.join(BACK).is_file()
}

/// After the end: waits until the lamps have faded back and has the bridge do it once more, as often as it wants to but
/// not more than `rounds`. `held`: somebody else has the lights now.
pub fn settle(store: &Arc<Store>, rounds: u32, held: &dyn Fn() -> bool) {
    let rest = |seconds: f64| {
        let until = Instant::now() + Duration::from_secs_f64(seconds);
        while Instant::now() < until && !held() {
            std::thread::sleep(Duration::from_millis(50));
        }
        held()
    };
    if rest(fading(store).unwrap_or(0.0)) {
        return;
    }
    let places: Vec<String> = put_back(store).into_keys().collect();
    let data = store.get();
    if let Some(bridge) = ways(store).into_iter().find(|b| b.rounds() > 0 && source(&data) == "hue" && b.ready()) {
        for round in 0..bridge.rounds().min(rounds) {
            if round > 0 && rest(FADED) {
                return; // whoever has them now does the rest
            }
            bridge.settle(&places, round);
        }
        bridge.drop_remembered();
    }
    let _ = std::fs::remove_file(store.folder.join(BACK));
}

/// Which places are not put back yet, should we end before they are.
fn note(store: &Store, bridge: &dyn Bridge, held: &BTreeSet<&'static str>) {
    let file = store.folder.join(bridge.marker());
    if held.is_empty() {
        let _ = std::fs::remove_file(file);
    } else {
        let _ = std::fs::create_dir_all(&store.folder);
        let _ = std::fs::write(file, held.iter().copied().collect::<Vec<_>>().join("\n"));
    }
}

struct Hand {
    bridge: Arc<dyn Bridge>,
    store: Arc<Store>,
    sent: HashMap<&'static str, Look>,
    /// When a place last got a look: nobody waits forever while music plays.
    sent_at: HashMap<&'static str, f64>,
    held: BTreeSet<&'static str>,
    /// Lights somebody switched off in the meantime stay off until the next game.
    away: BTreeSet<String>,
    /// Light to the name of its own fire effect, where it has one.
    fire: HashMap<String, String>,
    /// Until when a flash is left to be seen.
    glare: HashMap<&'static str, f64>,
    /// What is remembered, once for the whole time: a place that is taken again is still to become what it was before
    /// the first time. By place, the lights it was remembered for.
    known: HashMap<&'static str, Vec<String>>,
    /// Places that could not be put back, and how often that was tried.
    failed: HashMap<&'static str, u32>,
    /// Places put back a moment ago: since when, and how often once more.
    fading: HashMap<&'static str, (Instant, u32)>,
    taken: Option<Box<dyn FnOnce() + Send>>,
}

impl Hand {
    fn new(bridge: Arc<dyn Bridge>, store: Arc<Store>) -> Self {
        Self { bridge, store, sent: HashMap::new(), sent_at: HashMap::new(), held: BTreeSet::new(), away: BTreeSet::new(), fire: HashMap::new(), glare: HashMap::new(), known: HashMap::new(), failed: HashMap::new(), fading: HashMap::new(), taken: None }
    }

    fn all(&self, place: &str) -> Vec<String> {
        // Lights of the other way keep their place, but only one way is used
        texts(&self.store.get()["roles"][place]).filter(|l| l.starts_with(self.bridge.prefix())).map(str::to_owned).collect()
    }

    fn mark(&self) {
        note(&self.store, &*self.bridge, &self.held);
    }

    fn take(&mut self, place: &'static str) -> Result<(), String> {
        if let Some(taken) = self.taken.take() {
            taken();
        }
        let lights = self.all(place);
        if self.known.get(place) != Some(&lights) {
            self.bridge.remember(place, &lights)?;
            self.known.insert(place, lights);
        }
        self.failed.remove(place);
        self.fading.remove(place);
        self.held.insert(place);
        self.mark();
        Ok(())
    }

    fn release(&mut self, place: &'static str) -> Result<(), String> {
        let done = self.bridge.restore(place);
        self.sent.remove(place);
        if let Err(why) = &done {
            let tries = self.failed.entry(place).or_default();
            *tries += 1;
            log(&self.store, &format!("{place}: could not be put back, try {tries}: {why}"));
            if *tries < TRIES {
                return done; // still held: it is tried again
            }
        }
        self.failed.remove(place);
        self.held.remove(place);
        self.mark();
        self.fading.insert(place, (Instant::now(), 0));
        self.fades();
        done
    }

    /// Notes what was put back a moment ago.
    fn fades(&self) {
        let lights = |p: &&'static str| self.known.get(*p).cloned().unwrap_or_else(|| self.all(p));
        fades(&self.store, &self.fading.keys().map(|p| (p.to_string(), lights(p))).collect());
    }

    fn recover(&mut self, stopped: &dyn Fn() -> bool) {
        if !self.bridge.ready() {
            // Signed out since: nobody can put these back, and trying would only hold up everything after it
            self.bridge.drop_remembered();
            return self.mark();
        }
        let text = std::fs::read_to_string(self.store.folder.join(self.bridge.marker())).unwrap_or_default();
        self.held = PLACES.into_iter().filter(|p| text.split_whitespace().any(|t| t == *p)).collect();
        let failed: Vec<_> = self.held.clone().into_iter().filter(|p| stopped() || self.release(p).is_err()).collect();
        self.failed.clear();
        self.held.extend(failed); // the marker keeps them for the next start
        self.mark();
        self.held.clear();
    }

    /// Puts every place back at once: a game that ends leaves little time. Each is noted when it is done, so that
    /// nobody does it again, and the next start does what is left.
    fn let_go(&mut self) {
        let left = Mutex::new(self.held.clone());
        let (store, bridge, left) = (&*self.store, &*self.bridge, &left);
        std::thread::scope(|s| {
            for p in &self.held {
                s.spawn(move || {
                    if bridge.restore(p).is_ok() {
                        let mut left = lock(left);
                        left.remove(p);
                        note(store, bridge, &left);
                    }
                });
            }
        });
        self.fading.extend(std::mem::take(&mut self.held).into_iter().map(|p| (p, (Instant::now(), 0))));
        if !self.fading.is_empty() {
            self.fades();
        } else if fading(&self.store).is_none() && !left_behind(&self.store) {
            let _ = std::fs::remove_file(self.store.folder.join(BACK));
            self.bridge.drop_remembered();
        }
    }

    fn learn_effects(&mut self) {
        for light in self.bridge.lights().unwrap_or_default() {
            // A fire rather than a candle, whatever comes first in the lamp's list
            if let Some(fire) = ["fire", "fireplace", "candle"].iter().find_map(|f| texts(&light["effects"]).find(|e| e.eq_ignore_ascii_case(f))) {
                self.fire.insert(light["id"].as_str().unwrap_or_default().into(), fire.into());
            }
        }
    }

    /// One thing per call, the quickest first. The seconds to wait before the next.
    fn step(&mut self, want: Option<Looks>, flashes: &Mutex<[Option<(Look, Instant)>; 4]>, now: f64, status: &Mutex<String>) -> Result<f64, String> {
        // Those that could not be put back come last
        let mut held: Vec<_> = self.held.iter().copied().collect();
        held.sort_by_key(|p| self.failed.get(p).copied().unwrap_or(0));
        for p in held {
            // Other lights there than were remembered: the old ones go back first
            if want.is_none_or(|w| place(&w, p).is_none()) || self.known.get(p).is_some_and(|lights| *lights != self.all(p)) {
                self.release(p)?;
                return Ok(0.2);
            }
        }
        let rounds = self.bridge.rounds();
        if let Some((p, round)) = self.fading.iter().find(|(_, (since, round))| since.elapsed().as_secs_f64() > FADED * f64::from(round + 1)).map(|(p, (_, round))| (*p, *round)) {
            // Those that are at the same point together: one moving scene may go over all of them
            let due: Vec<String> = self.fading.iter().filter(|(_, (since, n))| *n == round && since.elapsed().as_secs_f64() > FADED * f64::from(n + 1)).map(|(p, _)| p.to_string()).collect();
            debug_assert!(due.iter().any(|d| d == p));
            if round < rounds {
                self.bridge.settle(&due, round);
            }
            self.fading.iter_mut().filter(|(p, _)| due.iter().any(|d| d == *p)).for_each(|(_, f)| f.1 += 1);
            self.fading.retain(|_, (_, round)| *round < rounds);
            if self.fading.is_empty() {
                let _ = std::fs::remove_file(self.store.folder.join(BACK));
            }
            return Ok(0.2);
        }
        let Some(want) = want else {
            *lock(status) = "idle".into();
            return Ok(0.0);
        };
        // A flash is over before a busy bridge gets to it: it goes first, and is sent even a moment late.
        let mut hurry = [None; 4];
        for (i, flash) in lock(flashes).iter_mut().enumerate() {
            if let Some((look, since)) = *flash {
                let fresh = since.elapsed() < Duration::from_millis(900);
                if fresh && self.sent.get(PLACES[i]).is_none_or(|s| !s.flash) {
                    hurry[i] = Some(look);
                } else {
                    *flash = None;
                }
            }
        }
        let rushing = hurry.iter().any(Option::is_some);
        let due = PLACES.into_iter().zip(hurry).filter_map(|(p, flash)| {
            if flash.is_none() && (rushing || self.glare.get(p).is_some_and(|until| now < *until)) {
                return None;
            }
            let look = flash.or(place(&want, p))?;
            let lights: Vec<String> = self.all(p).into_iter().filter(|l| !self.away.contains(l)).collect();
            (!lights.is_empty() && differs(&look, self.sent.get(p))).then_some((p, look, lights))
        });
        // What is quick goes first; among equals the place that has waited longest.
        let waited = |p: &str| self.sent_at.get(p).copied().unwrap_or(0.0);
        let next = due.min_by(|a, b| a.1.seconds.total_cmp(&b.1.seconds).then(waited(a.0).total_cmp(&waited(b.0))));
        let Some((p, look, lights)) = next else { return Ok(0.0) };
        if !self.held.contains(p) {
            // What fades back now would be remembered half way
            if self.known.get(p) != Some(&self.all(p))
                && let Some(left) = fading(&self.store)
                && put_back(&self.store).values().flatten().any(|l| lights.contains(l))
            {
                return Ok(left);
            }
            self.take(p)?;
        }
        let fire = if look.fire { lights.iter().map(|l| self.fire.get(l)).collect::<Option<Vec<_>>>().map(|f| f[0].clone()) } else { None };
        let bright = self.store.get()["effects"]["room_brightness"].as_f64().unwrap_or(100.0) / 100.0;
        let stop = fire.is_none() && self.sent.get(p).is_some_and(|s| s.fire);
        // Those with the same colour go together
        let mut groups: Vec<(Look, Vec<String>)> = vec![];
        for (n, light) in lights.iter().enumerate() {
            let own = look.lamp(n);
            let own = Look { level: own.level * bright, ..own };
            match groups.iter_mut().find(|g| (g.0.color, g.0.level) == (own.color, own.level)) {
                Some(group) => group.1.push(light.clone()),
                None => groups.push((own, vec![light.clone()])),
            }
        }
        for (own, lights) in &groups {
            self.bridge.set(lights, own, fire.as_deref(), stop)?;
        }
        self.sent.insert(p, Look { fire: fire.is_some(), ..look });
        self.sent_at.insert(p, now);
        if look.flash {
            self.glare.insert(p, now + 0.3);
            lock(flashes)[PLACES.iter().position(|x| *x == p).unwrap_or(0)] = None;
        }
        *lock(status) = "on".into();
        Ok(lights.len() as f64 / MAX_PER_SECOND)
    }

    fn look_around(&mut self) -> Result<(), String> {
        // Those we switched off ourselves, for a black picture, were not switched off by somebody
        let lit = |p: &&&'static str| self.sent.get(**p).is_none_or(|look| look.level > 0.0);
        for light in self.held.iter().filter(lit).flat_map(|p| self.all(p)).collect::<BTreeSet<_>>() {
            if !self.away.contains(&light) && self.bridge.off(&light)? {
                self.away.insert(light);
            }
        }
        Ok(())
    }

    fn run(&mut self, s: &Shared) {
        let start = Instant::now();
        self.recover(&|| s.switch.stopped());
        self.fading.clear();
        if unsettled(&self.store) {
            settle(&self.store, 1, &|| s.switch.stopped());
        }
        if self.bridge.ready() && !s.switch.stopped() {
            self.learn_effects();
        }
        let (mut free_at, mut next_check) = (0.0, 10.0);
        while !s.switch.stopped() {
            s.switch.rest(Duration::from_millis(20));
            let now = start.elapsed().as_secs_f64();
            if now < free_at {
                continue;
            }
            if !self.bridge.ready() {
                *lock(&s.status) = "signed out".into();
                free_at = now + 1.0;
                continue;
            }
            let want = *lock(&s.want);
            let done = self.step(want, &s.flashes, now, &s.status).and_then(|pause| {
                if pause == 0.0 && !self.held.is_empty() && now > next_check {
                    next_check = now + 10.0;
                    self.look_around()?;
                }
                Ok(pause)
            });
            if self.held.is_empty() {
                self.away.clear();
            }
            match done {
                Ok(pause) => free_at = now + pause,
                Err(why) => {
                    *lock(&s.status) = why;
                    free_at = now + 3.0;
                }
            }
        }
        self.let_go();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_eye_notices_is_sent() {
        let look = Look { color: [100, 100, 100], level: 100.0, seconds: 1.0, fire: false, flash: false, shades: None, lamps: None };
        assert!(differs(&look, None));
        assert!(!differs(&Look { level: 107.0, color: [110, 100, 100], ..look }, Some(&look)));
        assert!(differs(&Look { level: 109.0, ..look }, Some(&look)) && differs(&Look { color: [111, 100, 100], ..look }, Some(&look)));
        let fire = Look { fire: true, ..look };
        assert!(differs(&fire, Some(&look)) && !differs(&Look { level: 0.0, ..fire }, Some(&fire)));
    }

    /// A room without lamps, that writes down what it is told.
    #[derive(Default)]
    struct Paper(Mutex<Vec<(Vec<String>, [u8; 3])>>);
    impl Bridge for Paper {
        fn prefix(&self) -> &'static str {
            "light."
        }
        fn marker(&self) -> &'static str {
            "room-active"
        }
        fn ready(&self) -> bool {
            true
        }
        fn lights(&self) -> Result<Vec<Value>, String> {
            Ok(vec![])
        }
        fn remember(&self, _: &str, _: &[String]) -> Result<(), String> {
            Ok(())
        }
        fn restore(&self, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn set(&self, lights: &[String], look: &Look, _: Option<&str>, _: bool) -> Result<(), String> {
            lock(&self.0).push((lights.to_vec(), look.color));
            Ok(())
        }
        fn off(&self, _: &str) -> Result<bool, String> {
            Ok(false)
        }
    }

    /// Many lamps at one place: each has a colour of the station, those with the same go together. Anything else is one
    /// colour for all of them, as before.
    #[test]
    fn many_lamps_share_the_colours_of_a_station() {
        const COLORS: [[u8; 3]; 3] = [[255, 0, 0], [0, 255, 0], [0, 0, 255]];
        let folder = std::env::temp_dir().join(format!("vice-lights-lamps-{}", std::process::id()));
        let store = Arc::new(Store::open(folder.clone(), vec![]));
        store.update(&serde_json::json!({"lights": ["light.a", "light.b", "light.c", "light.d"], "roles": {"left": ["light.a", "light.b", "light.c", "light.d"]}})).unwrap();
        let paper = Arc::new(Paper::default());
        let mut hand = Hand::new(paper.clone(), store);
        let (flashes, status) = (Mutex::default(), Mutex::default());
        let mut sent = |look: Look| {
            let pause = hand.step(Some(Looks { left: Some(look), ..Looks::default() }), &flashes, 1.0, &status).unwrap();
            (std::mem::take(&mut *lock(&paper.0)), pause)
        };
        let plain = Look { color: COLORS[1], level: 200.0, seconds: 1.0, fire: false, flash: false, shades: None, lamps: None };
        let names = |all: &[&str]| all.iter().map(|n| format!("light.{n}")).collect::<Vec<_>>();
        let (told, pause) = sent(Look { shades: Some((&COLORS, 1.0)), ..plain });
        assert_eq!(told, [(names(&["a", "d"]), COLORS[1]), (names(&["b"]), COLORS[2]), (names(&["c"]), COLORS[0])]);
        assert!((pause - 4.0 / MAX_PER_SECOND).abs() < 1e-9); // no more than a bridge takes
        assert!(sent(Look { shades: Some((&COLORS, 1.0)), ..plain }).0.is_empty()); // nothing new
        assert_eq!(sent(Look { shades: Some((&COLORS, 2.0)), color: COLORS[2], ..plain }).0.len(), 3);
        assert_eq!(sent(plain).0, [(names(&["a", "b", "c", "d"]), COLORS[1])]);
        // a colour and a level for each in turn: in the clubs. One that changes is enough to send
        let turns = |level: f64| Look { lamps: Some(std::array::from_fn(|n| (COLORS[n % 2], if n % 2 == 1 { level } else { 200.0 }))), color: COLORS[0], ..plain };
        assert_eq!(sent(turns(200.0)).0, [(names(&["a", "c"]), COLORS[0]), (names(&["b", "d"]), COLORS[1])]);
        assert!(sent(turns(204.0)).0.is_empty());
        assert_eq!((sent(turns(60.0)).0.len(), sent(plain).0.len(), sent(plain).0.len()), (2, 1, 0));
        let _ = std::fs::remove_dir_all(folder);
    }
}
