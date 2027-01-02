//! The effects OpenRGB plays by itself, those of its Effects Plugin, rest while we have the lights: both at once
//! flicker. OpenRGB has no order to stop them all, so they are stopped one by one. By its name only the first of
//! several alike can be reached; then a profile without effects is loaded, which ends every one, and after it the
//! profile they came from. Nothing of the user's is changed for that.
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::openrgb::{Reader, here};
use crate::{lock, win};

const VERSION: u32 = 40;
const CLIENT_NAME: u32 = 50;
const CLIENT_FLAGS: u32 = 52;
/// "Another window of OpenRGB on this computer": since 1.0 only such a one may save a profile.
const LOCAL: u32 = 1 << 16;
const ACK: u32 = 10;
// its profiles, since 1.0
const LOAD: u32 = 152;
const DELETE: u32 = 153;
const UPLOAD: u32 = 154;
const DOWNLOAD: u32 = 155;
const ACTIVE: u32 = 156;
const PLUGINS: u32 = 200;
const PLUGIN: u32 = 201;
// what the Effects Plugin itself understands
const LIST: u32 = 0;
const START: u32 = 20;
const STOP: u32 = 21;
const PROFILES: u32 = 22;
const LOAD_PROFILE: u32 = 23;

/// A profile with nothing in it, for OpenRGB 1.0 and later. It is there for a moment only.
const EMPTY: &str = "Vice Lights pause";
const TIME: Duration = Duration::from_millis(1500);
/// A profile may take longer: other programs are asked before it is loaded.
const LONG: Duration = Duration::from_secs(6);
/// OpenRGB may be starting just now, and its effects seconds after it.
const LOOKS: [u64; 10] = [0, 1, 2, 4, 7, 11, 16, 25, 40, 60];
/// For the game's screen.
pub const SHORT: &str = "OpenRGB's own effects still run: stop them there";
pub const STILL_RUN: &str = "Effects of OpenRGB still run, so the lights may flicker. Right-click OpenRGB's icon next to the clock and choose \"Stop All Effects\".";

#[derive(Clone, Debug, PartialEq)]
struct Effect {
    name: String,
    runs: bool,
}

struct Link {
    sock: TcpStream,
    version: u32,
    /// The Effects Plugin: its number and its name.
    plugin: (u32, String),
}

fn bad(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

fn text(name: &str) -> Vec<u8> {
    [&(name.len() as u16 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat()
}

impl Link {
    /// None where there is nothing to do: no OpenRGB, one from before 0.9, or one without the Effects Plugin.
    fn open(host: &str, port: u16) -> Option<Self> {
        let sock = (host, port).to_socket_addrs().ok()?.find_map(|a| TcpStream::connect_timeout(&a, TIME).ok())?;
        sock.set_read_timeout(Some(TIME)).ok()?;
        sock.set_write_timeout(Some(TIME)).ok()?;
        let mut link = Self { sock, version: 0, plugin: (0, String::new()) };
        link.send(0, VERSION, &6u32.to_le_bytes()).ok()?;
        link.version = u32::from_le_bytes(*link.receive(VERSION).ok()?.first_chunk()?).min(6);
        link.send(0, CLIENT_NAME, b"Vice Lights\0").ok()?;
        if link.version < 4 {
            return None;
        }
        link.send(0, PLUGINS, &[]).ok()?;
        let data = link.receive(PLUGINS).ok()?;
        let mut r = Reader(data.get(4..)?);
        for _ in 0..r.short()? {
            let (name, _, _, id, _) = (r.text()?, r.text()?, r.text()?, r.long()?, r.long()?);
            if name.contains("Effects Plugin") {
                link.plugin = (id as u32, name);
                return Some(link);
            }
        }
        None
    }

    fn send(&mut self, device: u32, packet: u32, data: &[u8]) -> io::Result<()> {
        let head = [device, packet, data.len() as u32].map(u32::to_le_bytes).concat();
        self.sock.write_all(&[b"ORGB", &head[..], data].concat())
    }

    /// The next packet that `wanted` takes; whatever else the server says is skipped.
    fn next<T>(&mut self, mut wanted: impl FnMut(u32, Vec<u8>) -> Option<T>) -> io::Result<T> {
        let until = Instant::now() + LONG;
        while Instant::now() < until {
            let mut head = [0; 16];
            self.sock.read_exact(&mut head)?;
            let number = |i: usize| u32::from_le_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
            if &head[..4] != b"ORGB" || number(12) > 32 << 20 {
                return Err(bad("not an OpenRGB answer"));
            }
            let mut data = vec![0; number(12) as usize];
            self.sock.read_exact(&mut data)?;
            if let Some(found) = wanted(number(8), data) {
                return Ok(found);
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }

    fn receive(&mut self, packet: u32) -> io::Result<Vec<u8>> {
        self.next(|p, data| (p == packet).then_some(data))
    }

    fn tell(&mut self, order: u32, data: &[u8]) -> io::Result<()> {
        let plugin = self.plugin.0;
        self.send(plugin, PLUGIN, &[&order.to_le_bytes(), data].concat())
    }

    fn ask(&mut self, order: u32) -> io::Result<Vec<u8>> {
        self.tell(order, &[])?;
        self.next(|p, data| (p == PLUGIN && data.get(..4) == Some(&order.to_le_bytes())).then(|| data[4..].to_vec()))
    }

    /// The effects in the order of their tabs, whether they run or not.
    fn effects(&mut self) -> io::Result<Vec<Effect>> {
        let data = self.ask(LIST)?;
        effects(&data).ok_or_else(|| bad("a list of effects this mod does not understand"))
    }

    fn profiles(&mut self) -> io::Result<Vec<String>> {
        let data = self.ask(PROFILES)?;
        let mut r = Reader(&data);
        let all = r.short().and_then(|n| (0..n).map(|_| r.text()).collect());
        all.ok_or_else(|| bad("a list of profiles this mod does not understand"))
    }

    /// An order of OpenRGB 1.0 that it confirms.
    fn order(&mut self, packet: u32, data: &[u8]) -> io::Result<()> {
        self.sock.set_read_timeout(Some(LONG))?;
        self.send(0, packet, data)?;
        let status = self.next(|p, data| {
            let [of, status] = [data.get(..4)?, data.get(4..8)?].map(|n| u32::from_le_bytes(n.try_into().unwrap_or_default()));
            (p == ACK && of == packet).then_some(status)
        })?;
        if status == 0 { Ok(()) } else { Err(bad("OpenRGB refused it")) }
    }

    /// Waits until the effects are as wanted. They follow a little later than the order.
    fn until(&mut self, done: impl Fn(&[Effect]) -> bool) -> io::Result<bool> {
        for _ in 0..15 {
            if done(&self.effects()?) {
                return Ok(true);
            }
            thread::sleep(Duration::from_millis(100));
        }
        Ok(false)
    }
}

/// A list of the plugin. Its first releases forgot the size before it, yet counted it.
fn effects(data: &[u8]) -> Option<Vec<Effect>> {
    let read = |data: &[u8]| {
        let mut r = Reader(data);
        let all = (0..r.short()?).map(|_| {
            let (name, _, runs) = (r.text()?, r.text()?, r.take(1)?[0]);
            (runs < 2).then_some(Effect { name, runs: runs == 1 })
        }).collect::<Option<Vec<_>>>()?;
        Some((all, r.0.len()))
    };
    let sized = data.first_chunk().is_some_and(|n| u32::from_le_bytes(*n) as usize == data.len());
    let whole = if sized { read(&data[4..]).filter(|(_, rest)| *rest == 0) } else { None };
    whole.or_else(|| read(data).filter(|(_, rest)| *rest <= 4)).map(|(all, _)| all)
}

/// Whether a profile holds just these effects, each running or not as now. What they are called in there is
/// another name, so this goes by how many are alike and which of them run.
fn same(effects: &[Effect], profile: &Value) -> bool {
    fn groups(all: impl Iterator<Item = (String, bool)>) -> Vec<Vec<bool>> {
        let mut found: Vec<(String, Vec<bool>)> = vec![];
        for (name, runs) in all {
            match found.iter_mut().find(|g| g.0 == name) {
                Some(group) => group.1.push(runs),
                None => found.push((name, vec![runs])),
            }
        }
        let mut groups: Vec<_> = found.into_iter().map(|(_, mut runs)| { runs.sort_unstable(); runs }).collect();
        groups.sort();
        groups
    }
    let Some(saved) = profile["Effects"].as_array() else { return false };
    let saved = saved.iter().map(|e| (e["EffectClassName"].as_str().unwrap_or_default().to_owned(), e["AutoStart"] == true));
    !effects.is_empty() && groups(saved) == groups(effects.iter().map(|e| (e.name.clone(), e.runs)))
}

/// Where the Effects Plugin before 1.0 keeps its profiles.
fn folder_of_the_plugin() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("OpenRGB").join("plugins").join("settings")
}

fn read_json(file: &Path) -> Value {
    std::fs::read(file).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
}

/// The profile the effects came from, if it holds all of them as they are now.
fn origin(link: &mut Link, host: &str, effects: &[Effect], settings: &Path) -> io::Result<Option<String>> {
    if link.version >= 6 {
        link.send(0, ACTIVE, &[])?;
        let active = String::from_utf8_lossy(link.receive(ACTIVE)?.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
        if active.is_empty() || active == EMPTY {
            return Ok(None);
        }
        link.send(0, DOWNLOAD, &[active.as_bytes(), &[0]].concat())?;
        let data = link.receive(DOWNLOAD)?;
        let profile: Value = serde_json::from_slice(data.strip_suffix(&[0]).unwrap_or(&data)).unwrap_or_default();
        return Ok(same(effects, &profile["plugins"][&link.plugin.1]).then_some(active));
    }
    if !here(host) {
        return Ok(None); // its files are on another computer
    }
    let name = read_json(&settings.join("EffectSettings.json"))["startup_profile"].as_str().unwrap_or_default().to_owned();
    let plain = !name.is_empty() && !name.contains(['/', '\\']);
    let known = plain && link.profiles()?.contains(&name);
    Ok((known && same(effects, &read_json(&settings.join("effect-profiles").join(&name)))).then_some(name))
}

/// Ends every effect, also those alike.
fn clear(link: &mut Link) -> io::Result<()> {
    if link.version < 6 {
        return link.tell(LOAD_PROFILE, &text("")); // no name: the plugin ends its effects and loads none
    }
    link.send(0, CLIENT_FLAGS, &LOCAL.to_le_bytes())?;
    let profile = json!({"profile_version": 6, "profile_name": EMPTY}).to_string();
    link.order(UPLOAD, &[profile.as_bytes(), &[0]].concat())?;
    let name = [EMPTY.as_bytes(), &[0]].concat();
    let loaded = link.order(LOAD, &name);
    link.order(DELETE, &name).and(loaded)
}

/// What is to be started again, and by which OpenRGB it was played: one started later has its effects running.
fn note(folder: &Path) -> PathBuf {
    folder.join("paused.json")
}

fn program(host: &str) -> u32 {
    if !here(host) {
        return 0;
    }
    win::processes().into_iter().find(|p| p.name.eq_ignore_ascii_case("OpenRGB.exe")).map_or(0, |p| p.id)
}

/// Whether effects wait to be started again.
pub fn waiting(folder: &Path) -> bool {
    note(folder).is_file()
}

fn write(folder: &Path, host: &str, port: u16, names: &[String], profile: Option<&str>) -> io::Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(note(folder), json!({"program": program(host), "host": host, "port": port, "names": names, "profile": profile}).to_string())
}

/// Stops the effects that run; `before` is called before the first. What was done, for the log; the error is for
/// the user.
fn stop(host: &str, port: u16, folder: &Path, settings: &Path, before: &dyn Fn()) -> Result<Option<String>, String> {
    let old = Some(read_json(&note(folder))).filter(|n| n["program"] == program(host) && n["host"] == host && n["port"] == port);
    let Some(mut link) = Link::open(host, port) else { return Ok(None) };
    let fail = |_: io::Error| STILL_RUN.to_string();
    let Ok(all) = link.effects() else { return Ok(None) }; // none can be seen: nothing is claimed about them
    let first = |n: usize| !all[..n].iter().any(|e| e.name == all[n].name);
    let (reached, hidden): (Vec<_>, Vec<_>) = (0..all.len()).filter(|n| all[*n].runs).partition(|n| first(*n));
    if reached.is_empty() && hidden.is_empty() {
        return Ok(None); // also when another copy of us stopped them: its note stays
    }
    before();
    let was: Vec<String> = old.iter().flat_map(|old| old["names"].as_array()).flatten().filter_map(|n| n.as_str()).map(str::to_owned).collect();
    let mut names: Vec<String> = reached.iter().map(|n| all[*n].name.clone()).collect();
    if hidden.is_empty() {
        // together with those of before: OpenRGB may have been starting them one after the other
        let all_names: Vec<_> = was.iter().filter(|n| !names.contains(n)).chain(&names).cloned().collect();
        write(folder, host, port, &all_names, old.as_ref().and_then(|old| old["profile"].as_str())).map_err(fail)?;
        for n in &reached {
            link.tell(STOP, &text(&all[*n].name)).map_err(fail)?;
        }
    } else {
        let whole: Vec<_> = (0..all.len()).map(|n| Effect { runs: all[n].runs || first(n) && was.contains(&all[n].name), ..all[n].clone() }).collect();
        let profile = origin(&mut link, host, &whole, settings).map_err(fail)?.ok_or(STILL_RUN)?;
        write(folder, host, port, &[], Some(&profile)).map_err(fail)?;
        let _ = clear(&mut link); // whether it worked is seen by the effects
        if !link.until(|all| !all.iter().any(|e| e.runs)).map_err(fail)? {
            let _ = match &old {
                Some(old) => std::fs::write(note(folder), old.to_string()),
                None => std::fs::remove_file(note(folder)),
            };
            return Err(STILL_RUN.into());
        }
        names = vec![format!("all of the profile \"{profile}\"")];
    }
    if link.until(|all| !all.iter().any(|e| e.runs)).map_err(fail)? { Ok(Some(names.join(", "))) } else { Err(STILL_RUN.into()) }
}

/// Starts again what `stop` stopped. Does nothing when OpenRGB was closed meanwhile.
pub fn resume(folder: &Path) -> Option<String> {
    let old = read_json(&note(folder));
    if !waiting(folder) {
        return None;
    }
    let (host, port) = (old["host"].as_str().unwrap_or_default(), old["port"].as_u64().unwrap_or_default() as u16);
    let done = (old["program"] == program(host)).then(|| again(host, port, &old)).flatten();
    let _ = std::fs::remove_file(note(folder));
    done
}

fn again(host: &str, port: u16, old: &Value) -> Option<String> {
    let mut link = Link::open(host, port)?;
    let mut done = vec![];
    if let Some(profile) = old["profile"].as_str() {
        if link.version >= 6 {
            link.order(LOAD, &[profile.as_bytes(), &[0]].concat()).ok()?;
            // still there if we ended the moment after it was loaded
            let _ = link.send(0, CLIENT_FLAGS, &LOCAL.to_le_bytes()).and_then(|()| link.order(DELETE, &[EMPTY.as_bytes(), &[0]].concat()));
        } else {
            link.tell(LOAD_PROFILE, &text(profile)).ok()?;
        }
        done.push(format!("the profile \"{profile}\""));
    }
    let names: Vec<&str> = old["names"].as_array().into_iter().flatten().filter_map(|n| n.as_str()).collect();
    if !names.is_empty() {
        let now = link.effects().ok()?;
        for name in names {
            // the first of that name is the one that was stopped; it may be gone, or run again
            if now.iter().find(|e| e.name == name).is_some_and(|e| !e.runs) {
                link.tell(START, &text(name)).ok()?;
                done.push(name.into());
            }
        }
    }
    // An answer says that all of it was read: closing too early could cut it off
    let _ = link.effects();
    (!done.is_empty()).then(|| done.join(", "))
}

/// Keeps the effects of OpenRGB stopped for as long as it lives. `resume` is for whoever ends it: the game may
/// only take over from the settings program.
pub struct Pause {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    problem: Arc<Mutex<Option<String>>>,
}

impl Pause {
    pub fn start(host: String, port: u16, folder: PathBuf, before: impl Fn() + Send + 'static, say: impl Fn(String) + Send + 'static) -> Self {
        let (stop, problem) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        let (ends, trouble) = (stop.clone(), problem.clone());
        let thread = thread::spawn(move || {
            let since = Instant::now();
            for at in LOOKS {
                while since.elapsed() < Duration::from_secs(at) {
                    if ends.load(Ordering::SeqCst) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                let done = self::stop(&host, port, &folder, &folder_of_the_plugin(), &before);
                if let Ok(Some(what)) = &done {
                    say(format!("OpenRGB: its own effects rest meanwhile: {what}"));
                }
                let new = done.err();
                let mut old = lock(&trouble);
                if new.is_some() && *old != new {
                    say("OpenRGB: effects of its own still run, they could not be stopped".into());
                }
                *old = new;
            }
        });
        Self { stop, thread: Some(thread), problem }
    }

    /// What the user has to do himself.
    pub fn problem(&self) -> Option<String> {
        lock(&self.problem).clone()
    }
}

impl Drop for Pause {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.thread.take().map(JoinHandle::join);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// An OpenRGB with its Effects Plugin, as their sources have it. Every effect: name, class, on.
    struct Stand {
        version: u32,
        tabs: Vec<(&'static str, bool)>,
        saved: Vec<(&'static str, bool)>,
        profiles: Vec<String>,
        active: String,
        /// The first releases do not send the size of a list.
        sized: bool,
        orders: Vec<String>,
    }

    fn json_of(tabs: &[(&str, bool)]) -> Value {
        json!({"version": 2, "Effects": tabs.iter().map(|(n, on)| json!({"EffectClassName": n.replace(' ', ""), "AutoStart": on})).collect::<Vec<_>>()})
    }

    impl Stand {
        fn answer(&mut self, packet: u32, data: &[u8], v: &mut u32, local: &mut bool) -> Vec<(u32, Vec<u8>)> {
            let word = |d: &[u8]| u32::from_le_bytes(*d.first_chunk().unwrap());
            let name = |d: &[u8]| String::from_utf8(d.split(|b| *b == 0).next().unwrap().to_vec()).unwrap();
            let ack = |status: u32| vec![(ACK, [packet, status].map(u32::to_le_bytes).concat())];
            match packet {
                VERSION => {
                    *v = word(data).min(self.version);
                    vec![(VERSION, self.version.to_le_bytes().to_vec()), (51, b"OpenRGB\0".to_vec())]
                }
                CLIENT_FLAGS => { *local = word(data) & LOCAL != 0; vec![(53, vec![0; 4])] }
                PLUGINS => {
                    let one = |n: &str, id: u32| [text(n), text("about"), text("1"), id.to_le_bytes().to_vec(), 2u32.to_le_bytes().to_vec()].concat();
                    let all = [2u16.to_le_bytes().to_vec(), one("Visual Map", 0), one("OpenRGB Effects Plugin", 1)].concat();
                    vec![(100, vec![]), (PLUGINS, [(all.len() as u32 + 4).to_le_bytes().to_vec(), all].concat())]
                }
                PLUGIN => {
                    let (order, data) = (word(data), &data[4..]);
                    let answer = |d: Vec<u8>| vec![(PLUGIN, [order.to_le_bytes().to_vec(), d].concat())];
                    match order {
                        LIST => {
                            let all = [(self.tabs.len() as u16).to_le_bytes().to_vec(), self.tabs.iter().flat_map(|(n, on)| [text(n), text("nice"), vec![u8::from(*on)]].concat()).collect()].concat();
                            answer(if self.sized { [(all.len() as u32 + 4).to_le_bytes().to_vec(), all].concat() } else { [all, vec![9; 4]].concat() })
                        }
                        START | STOP => {
                            let n = name(&data[2..]);
                            self.orders.push(format!("{} {n}", if order == START { "start" } else { "stop" }));
                            if let Some(tab) = self.tabs.iter_mut().find(|t| t.0 == n) {
                                tab.1 = order == START;
                            }
                            vec![]
                        }
                        PROFILES if self.version < 6 => answer([(self.profiles.len() as u16).to_le_bytes().to_vec(), self.profiles.iter().flat_map(|p| text(p)).collect(), vec![9; 4]].concat()),
                        LOAD_PROFILE if self.version < 6 => {
                            let n = name(&data[2..]);
                            self.orders.push(format!("load {n:?}"));
                            self.tabs = if n.is_empty() { vec![] } else { self.saved.clone() };
                            vec![]
                        }
                        _ => vec![],
                    }
                }
                ACTIVE if *v == 6 => [(ACTIVE, [self.active.as_bytes(), &[0]].concat())].into_iter().chain(ack(0)).collect(),
                DOWNLOAD if *v == 6 => [(DOWNLOAD, [json!({"plugins": {"OpenRGB Effects Plugin": json_of(&self.saved)}}).to_string().as_bytes(), &[0]].concat())].into_iter().chain(ack(0)).collect(),
                UPLOAD | DELETE if !*local => ack(3),
                UPLOAD => {
                    let p: Value = serde_json::from_slice(data.strip_suffix(&[0]).unwrap()).unwrap();
                    assert!(p["plugins"].is_null() && p["controllers"].is_null());
                    self.profiles.push(p["profile_name"].as_str().unwrap().into());
                    ack(0)
                }
                DELETE => { self.profiles.retain(|p| *p != name(data)); ack(0) }
                LOAD => {
                    let n = name(data);
                    if !self.profiles.contains(&n) {
                        return ack(5); // since 1.1 nothing happens then
                    }
                    self.orders.push(format!("load {n:?}"));
                    self.tabs = if n == EMPTY { vec![] } else { self.saved.clone() };
                    self.active = n;
                    ack(0)
                }
                _ => vec![],
            }
        }

        fn serve(self) -> (u16, Arc<Mutex<Self>>) {
            let (stand, listener) = (Arc::new(Mutex::new(self)), TcpListener::bind("127.0.0.1:0").unwrap());
            let (port, shared) = (listener.local_addr().unwrap().port(), stand.clone());
            thread::spawn(move || for c in listener.incoming() {
                let (mut c, stand) = (c.unwrap(), shared.clone());
                thread::spawn(move || {
                    let (mut h, mut v, mut local) = ([0; 16], 0, false);
                    while c.read_exact(&mut h).is_ok() {
                        let n = |i: usize| u32::from_le_bytes(h[i..i + 4].try_into().unwrap());
                        let mut data = vec![0; n(12) as usize];
                        c.read_exact(&mut data).unwrap();
                        assert!(n(8) != PLUGIN || n(4) == 1, "the other plugin was told something");
                        let answers = lock(&stand).answer(n(8), &data, &mut v, &mut local);
                        for (packet, body) in answers {
                            let _ = c.write_all(&[b"ORGB".to_vec(), [0, packet, body.len() as u32].map(u32::to_le_bytes).concat(), body].concat());
                        }
                    }
                });
            });
            (port, stand)
        }
    }

    const TWINS: [(&str, bool); 4] = [("Rainbow Wave", true), ("Lightning", false), ("Rainbow Wave", true), ("Rain", true)];

    fn stand(version: u32, tabs: &[(&'static str, bool)], saved: &[(&'static str, bool)]) -> Stand {
        Stand { version, tabs: tabs.to_vec(), saved: saved.to_vec(), profiles: vec!["my-profile".into()], active: "my-profile".into(), sized: version > 4, orders: vec![] }
    }

    /// A folder for our note, and one as the Effects Plugin has it.
    fn folders(name: &str, saved: &[(&str, bool)]) -> (PathBuf, PathBuf) {
        let home = std::env::temp_dir().join(format!("vice-lights-pause-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let settings = home.join("settings");
        std::fs::create_dir_all(settings.join("effect-profiles")).unwrap();
        std::fs::write(settings.join("EffectSettings.json"), json!({"startup_profile": "my-profile"}).to_string()).unwrap();
        std::fs::write(settings.join("effect-profiles").join("my-profile"), json_of(saved).to_string()).unwrap();
        (home.join("ours"), settings)
    }

    fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut all: Vec<_> = std::fs::read_dir(folder).unwrap().flatten().map(|e| e.path()).flat_map(|p| if p.is_dir() { files(&p) } else { vec![(p.clone(), std::fs::read(&p).unwrap())] }).collect();
        all.sort();
        all
    }

    #[test]
    fn different_effects_stop_one_by_one_and_play_again() {
        for version in [4, 5, 6] {
            let tabs = [("Rainbow Wave", true), ("Lightning", false), ("Rain", true)];
            let (port, stand) = stand(version, &tabs, &tabs).serve();
            let (ours, settings) = folders(&format!("one-{version}"), &tabs);
            let go = || stop("127.0.0.1", port, &ours, &settings, &|| {});
            assert_eq!(go(), Ok(Some("Rainbow Wave, Rain".into())));
            assert!(lock(&stand).tabs.iter().all(|t| !t.1) && waiting(&ours));
            assert_eq!(go(), Ok(None), "nothing runs");
            assert!(waiting(&ours), "what rests is still known");
            // one that started later is added to those
            lock(&stand).tabs[1].1 = true;
            assert_eq!(go(), Ok(Some("Lightning".into())));
            assert_eq!(resume(&ours).as_deref(), Some("Rainbow Wave, Rain, Lightning"));
            let stand = lock(&stand);
            assert!(stand.tabs.iter().all(|t| t.1) && !waiting(&ours));
            assert!(!stand.orders.iter().any(|o| o.starts_with("load")), "no profile is needed for that");
        }
    }

    #[test]
    fn two_alike_need_an_empty_profile_and_come_back_from_their_own() {
        for version in [5, 6] {
            let (port, stand) = stand(version, &TWINS, &TWINS).serve();
            let (ours, settings) = folders(&format!("two-{version}"), &TWINS);
            let before = files(&settings);
            assert!(stop("127.0.0.1", port, &ours, &settings, &|| {}).unwrap().is_some());
            {
                let mut stand = lock(&stand);
                assert!(stand.tabs.is_empty() && stand.profiles == ["my-profile"], "ours is gone again");
                if version == 6 {
                    stand.profiles.push(EMPTY.into()); // as if we had ended just before that
                }
            }
            assert!(resume(&ours).is_some());
            let stand = lock(&stand);
            assert_eq!(stand.tabs, TWINS);
            assert_eq!(stand.orders, [if version == 6 { "load \"Vice Lights pause\"" } else { "load \"\"" }, "load \"my-profile\""]);
            assert_eq!(stand.profiles, ["my-profile"], "what was left of ours as well");
            assert_eq!(files(&settings), before, "nothing of the user's is changed");
        }
    }

    /// What is not in the profile would be lost: it is left alone, and the user is told.
    #[test]
    fn effects_that_are_not_saved_are_left_alone() {
        for (version, saved) in [(5, &TWINS[..3]), (6, &TWINS[..3]), (6, &[][..]), (4, &[("Rainbow Wave", true), ("Lightning", false), ("Rainbow Wave", false), ("Rain", true)][..])] {
            let (port, stand) = stand(version, &TWINS, saved).serve();
            let (ours, settings) = folders(&format!("left-{version}-{}", saved.len()), saved);
            assert_eq!(stop("127.0.0.1", port, &ours, &settings, &|| {}), Err(STILL_RUN.into()));
            let stand = lock(&stand);
            assert_eq!((stand.tabs.as_slice(), stand.orders.len(), waiting(&ours)), (&TWINS[..], 0, false));
        }
    }

    #[test]
    fn nothing_happens_without_effects_or_without_openrgb() {
        let (ours, settings) = folders("none", &[]);
        let (port, stand) = stand(5, &[], &[]).serve();
        assert_eq!(stop("127.0.0.1", port, &ours, &settings, &|| panic!("there is nothing to wait for")), Ok(None));
        assert_eq!((lock(&stand).orders.len(), waiting(&ours)), (0, false));
        let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(stop("127.0.0.1", closed, &ours, &settings, &|| {}), Ok(None));
        // OpenRGB was started anew meanwhile: its effects run already, and the note means nothing
        std::fs::create_dir_all(&ours).unwrap();
        std::fs::write(note(&ours), json!({"program": 4_000_000_000u32, "host": "127.0.0.1", "port": port, "names": ["Rain"], "profile": null}).to_string()).unwrap();
        assert_eq!((resume(&ours), waiting(&ours), lock(&stand).orders.len()), (None, false, 0));
    }

    /// OpenRGB starts its effects a few seconds after itself.
    #[test]
    fn an_effect_that_starts_late_is_found_too() {
        let (port, stand) = stand(5, &[("Rain", false)], &[]).serve();
        let (ours, _) = folders("late", &[]);
        let told = Arc::new(Mutex::new(vec![]));
        let t = told.clone();
        let pause = Pause::start("127.0.0.1".into(), port, ours.clone(), || {}, move |what| lock(&t).push(what));
        thread::sleep(Duration::from_millis(1300));
        assert!(!waiting(&ours));
        lock(&stand).tabs[0].1 = true;
        thread::sleep(Duration::from_millis(1500));
        assert!(!lock(&stand).tabs[0].1 && waiting(&ours) && pause.problem().is_none());
        let since = Instant::now();
        drop(pause);
        assert!(since.elapsed() < Duration::from_millis(500), "the end of a game leaves little time");
        assert!(waiting(&ours), "whoever ended it decides");
        assert_eq!(resume(&ours).as_deref(), Some("Rain"));
        assert_eq!(lock(&told).len(), 1);
    }
}
