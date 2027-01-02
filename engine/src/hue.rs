//! Philips Hue without Home Assistant: straight to the bridge in the home, over its API v2.
//!
//! The bridge has no way to remember a light, so what a light was like is kept in a file of ours until it is
//! put back. That file also helps after a crash.
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use ureq::tls::{TlsConfig, TlsProvider};
use vice_lights_core::effects::{Look, Rgb};

use crate::config::Store;
use crate::lock;
use crate::room::{Bridge, log};

pub const PREFIX: &str = "hue:";
/// What each place was like before.
const BEFORE: &str = "hue-before.json";

/// Its own certificate is not one Windows knows, so it cannot be checked: the bridge is only spoken to at an
/// address in the user's own network.
fn agent(seconds: u64) -> ureq::Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).disable_verification(true).build();
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(seconds))).http_status_as_error(false).proxy(None).tls_config(tls).build().new_agent()
}

/// Whether an address can be a bridge: a private one, never somewhere on the internet.
fn at_home(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_link_local() || ip.is_loopback(),
        IpAddr::V6(_) => false,
    }
}

/// "192.168.1.2" as the user types it; a port only for tests.
fn base(address: &str) -> Result<String, String> {
    let bad = || "That is not the address of a Hue bridge. Example: 192.168.1.20".to_string();
    let address = address.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');
    let (host, port) = address.split_once(':').map_or((address, None), |(h, p)| (h, Some(p)));
    let ip: IpAddr = host.parse().map_err(|_| bad())?;
    if !at_home(ip) || port.is_some_and(|p| p.parse::<u16>().is_err()) {
        return Err(bad());
    }
    // A bridge speaks https; the stand-in of the tests does not
    Ok(if port.is_some() && ip.is_loopback() { format!("http://{address}") } else { format!("https://{host}") })
}

fn answer(sent: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Value, String> {
    let away = |e: ureq::Error| format!("The Hue bridge cannot be reached ({e}).");
    let mut got = sent.map_err(away)?;
    let (code, text) = (got.status().as_u16(), got.body_mut().with_config().limit(16 << 20).read_to_string().map_err(away)?);
    let value: Value = serde_json::from_str(&text).unwrap_or_default();
    match code {
        200..=299 => Ok(value),
        401 | 403 => Err("The Hue bridge does not know this program any more. Connect it again.".into()),
        429 | 503 => Err("The Hue bridge is busy.".into()),
        code => Err(value["errors"][0]["description"].as_str().map_or(format!("The Hue bridge answered with error {code}."), |d| format!("The Hue bridge says: {d}."))),
    }
}

/// Asks who is there: name, id and address of a bridge.
fn look(address: &str) -> Option<Value> {
    let v = answer(agent(3).get(format!("{}/api/0/config", base(address).ok()?)).call()).ok()?;
    let id = v["bridgeid"].as_str()?;
    Some(json!({"ip": address, "id": id.to_lowercase(), "name": v["name"].as_str().unwrap_or("Hue Bridge"), "model": v["modelid"]}))
}

/// The addresses that answer "a Hue bridge is here" in the local network.
fn listen() -> Vec<Ipv4Addr> {
    // One question by multicast DNS: PTR _hue._tcp.local, with an answer straight to us wanted
    let mut ask = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for part in ["_hue", "_tcp", "local"] {
        ask.push(part.len() as u8);
        ask.extend(part.as_bytes());
    }
    ask.extend([0, 0, 12, 0x80, 1]);
    let mut found = vec![];
    // From every network this computer is in
    let sockets: Vec<UdpSocket> = crate::win::addresses().into_iter().filter_map(|ip| UdpSocket::bind((ip, 0)).ok()).collect();
    for _ in 0..2 {
        for s in &sockets {
            let _ = s.set_nonblocking(true);
            let _ = s.send_to(&ask, ("224.0.0.251", 5353));
        }
        let until = Instant::now() + Duration::from_millis(900);
        while Instant::now() < until {
            let mut data = [0; 2048];
            for s in &sockets {
                if let Ok((n, from)) = s.recv_from(&mut data)
                    && data[..n].windows(4).any(|w| w == b"_hue")
                    && let IpAddr::V4(ip) = from.ip()
                    && !found.contains(&ip)
                {
                    found.push(ip);
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    found
}

/// Every bridge in the user's network.
pub fn discover() -> Vec<Value> {
    let asked: Vec<_> = listen().into_iter().map(|ip| std::thread::spawn(move || look(&ip.to_string()))).collect();
    asked.into_iter().filter_map(|t| t.join().ok().flatten()).collect()
}

/// Asks the bridge for a key. Ok(false): its button was not pressed yet.
pub fn pair(store: &Store, address: &str) -> Result<bool, String> {
    let bridge = look(address).ok_or("No Hue bridge answers at this address.")?;
    let name = format!("vice_lights#{}", std::env::var("COMPUTERNAME").unwrap_or("pc".into()).chars().take(19).collect::<String>());
    let got = answer(agent(5).post(format!("{}/api", base(address)?)).header("Content-Type", "application/json").send(json!({"devicetype": name}).to_string()))?;
    if got[0]["error"]["type"] == 101 {
        return Ok(false);
    }
    let key = got[0]["success"]["username"].as_str().ok_or_else(|| got[0]["error"]["description"].as_str().map_or("The Hue bridge gave no key.".to_string(), |d| format!("The Hue bridge says: {d}.")))?;
    store.update(&json!({"room_source": "hue", "hue": {"ip": bridge["ip"], "id": bridge["id"], "name": bridge["name"], "key": key}}))?;
    Ok(true)
}

/// A colour as the bridge wants it: a point in the CIE diagram.
fn xy(color: Rgb) -> (f64, f64) {
    let [r, g, b] = color.map(|v| {
        let v = f64::from(v) / 255.0;
        if v > 0.04045 { ((v + 0.055) / 1.055).powf(2.4) } else { v / 12.92 }
    });
    let x = 0.4124 * r + 0.3576 * g + 0.1805 * b;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = 0.0193 * r + 0.1192 * g + 0.9505 * b;
    let sum = x + y + z;
    if sum <= 0.0 { (0.3127, 0.329) } else { (x / sum, y / sum) }
}

/// What a light is like, as what to send to make it so again. An effect is one with its colour and speed.
fn state(light: &Value) -> Value {
    let mut out = Map::new();
    out.insert("on".into(), json!({"on": light["on"]["on"] == true}));
    if let Some(level) = light["dimming"]["brightness"].as_f64() {
        out.insert("dimming".into(), json!({"brightness": level}));
    }
    let some = |e: &&str| !["no_effect", "unknown"].contains(e);
    let colour = |from: &Value| {
        let (ct, xy) = (&from["color_temperature"], &from["color"]["xy"]);
        // older bridges do not say whether it is valid
        if ct["mirek"].is_u64() && ct["mirek_valid"] != false { Some(("color_temperature", json!({"mirek": ct["mirek"]}))) } else { xy.is_object().then(|| ("color", json!({"xy": xy}))) }
    };
    let points = light["gradient"]["points"].as_array().filter(|p| p.len() > 1);
    let new = &light["effects_v2"]["status"];
    if let Some(effect) = new["effect"].as_str().filter(some) {
        let mut parameters: Map<String, Value> = colour(&new["parameters"]).into_iter().map(|(k, v)| (k.into(), v)).collect();
        if new["parameters"]["speed"].is_number() {
            parameters.insert("speed".into(), new["parameters"]["speed"].clone());
        }
        out.insert("effects_v2".into(), json!({"action": {"effect": effect, "parameters": parameters}}));
    } else if let Some(effect) = light["effects"]["status"].as_str().filter(some) {
        out.insert("effects".into(), json!({"effect": effect}));
    } else if let Some(points) = points {
        let points: Vec<Value> = points.iter().map(|p| json!({"color": {"xy": p["color"]["xy"]}})).collect();
        let mut gradient = json!({"points": points});
        if light["gradient"]["mode"].is_string() {
            gradient["mode"] = light["gradient"]["mode"].clone();
        }
        out.insert("gradient".into(), gradient);
    } else if let Some((kind, value)) = colour(light) {
        out.insert(kind.into(), value);
    }
    out.into()
}

/// What to send first: one that was off only goes off. With a brightness beside it a bridge may leave it on.
fn first(state: &Value) -> Value {
    let mut body = if state["on"]["on"] == false { json!({"on": {"on": false}}) } else { state.clone() };
    if let Some(body) = body.as_object_mut() {
        body.retain(|k, _| !NOTES.contains(&k.as_str()));
    }
    if body.get("effects").is_none() && body.get("effects_v2").is_none() {
        body["dynamics"] = json!({"duration": 2000});
    }
    body
}

/// The same for a lamp of another maker, all at once and without fading, as the effects are sent: those it follows. While it
/// fades it may take nothing else, and a brightness by itself turns some white; the bridge says all the same that it went well.
fn at_once(state: &Value) -> Value {
    let mut body = first(state);
    if body.get("dynamics").is_some() {
        body["dynamics"] = json!({"duration": 0});
    }
    body
}

/// Beside what a light is like: the moving scene it was part of.
const SCENE: &str = "scene";
/// And that it is not one of Hue's own: see `at_once`.
const PLAIN: &str = "plain";
/// And when a scene was last chosen for it, as the bridge tells the time.
const CHOSEN: &str = "chosen";
/// What is noted beside the state and not sent.
const NOTES: [&str; 3] = [SCENE, PLAIN, CHOSEN];
/// The colours that we played last: a lamp may keep to one of them for its own.
const PLAYED: &str = "played";
/// So many of them are kept.
const MANY: usize = 20;
/// What was sent last to lamps of other makers: see `Hue::by_scene`.
const SENT: &str = "lamps-sent.json";
/// So often lamps of other makers are told again, while Hue's own are told once more: they miss some of it after an effect
/// that changes quickly.
const ROUNDS: u32 = 4;

pub struct Hue {
    store: Arc<Store>,
    agent: ureq::Agent,
    /// What each place was like before, by light.
    before: Mutex<HashMap<String, Value>>,
    /// The colours that each light was given last.
    played: Mutex<HashMap<String, Vec<(f64, f64)>>>,
}

impl Hue {
    pub fn new(store: Arc<Store>) -> Self {
        let hue = Self { store, agent: agent(5), before: Mutex::default(), played: Mutex::default() };
        let text = std::fs::read_to_string(hue.file()).unwrap_or_default();
        *lock(&hue.before) = serde_json::from_str(&text).unwrap_or_default();
        hue
    }

    fn file(&self) -> PathBuf {
        self.store.folder.join(BEFORE)
    }

    fn keep(&self, before: &HashMap<String, Value>) {
        if before.is_empty() {
            let _ = std::fs::remove_file(self.file());
        } else {
            let _ = std::fs::create_dir_all(&self.store.folder);
            let _ = std::fs::write(self.file(), json!(before).to_string());
        }
    }

    fn access(&self) -> Result<(String, String), String> {
        let data = self.store.get();
        let text = |k: &str| data["hue"][k].as_str().unwrap_or_default().to_string();
        let (ip, key) = (text("ip"), text("key"));
        if ip.is_empty() || key.is_empty() {
            return Err("Not connected to a Hue bridge.".into());
        }
        Ok((base(&ip)?, key))
    }

    fn get(&self, what: &str) -> Result<Vec<Value>, String> {
        let (base, key) = self.access()?;
        let v = answer(self.agent.get(format!("{base}/clip/v2/resource/{what}")).header("hue-application-key", &key).call())?;
        Ok(v["data"].as_array().cloned().unwrap_or_default())
    }

    fn put(&self, light: &str, body: &Value) -> Result<(), String> {
        self.send(&format!("light/{}", light.trim_start_matches(PREFIX)), body).map(drop)
    }

    /// What the bridge remarks: it may take something and still say that it has no effect.
    fn send(&self, what: &str, body: &Value) -> Result<String, String> {
        let (base, key) = self.access()?;
        let request = self.agent.put(format!("{base}/clip/v2/resource/{what}")).header("hue-application-key", &key).header("Content-Type", "application/json");
        let said = answer(request.send(body.to_string()))?;
        Ok(said["errors"].as_array().into_iter().flatten().filter_map(|e| e["description"].as_str()).collect::<Vec<_>>().join("; "))
    }

    /// The same, with a line in the log.
    fn tell(&self, what: &str, body: &Value) -> Result<(), String> {
        let done = self.send(what, body);
        let said = match &done {
            Ok(said) if said.is_empty() => "ok",
            Ok(said) | Err(said) => said,
        };
        log(&self.store, &format!("{what}: sent {body}, the bridge says: {said}"));
        done.map(drop)
    }

    /// Who made this light and what it is, as far as the bridge knows; and whether it is Hue's own.
    fn maker(&self, light: &Value) -> (String, bool) {
        let device = light["owner"]["rid"].as_str().and_then(|id| self.get(&format!("device/{id}")).ok()?.into_iter().next()).unwrap_or_default();
        let about = |k: &str| device["product_data"][k].as_str().unwrap_or("?");
        let maker = about("manufacturer_name");
        (format!("{maker}, {}, {}", about("model_id"), about("product_name")), ["Signify", "Philips"].iter().any(|m| maker.contains(m)))
    }

    /// What a lamp of another maker shows. Some tell their bridge a colour they do not have: still the last one before a scene,
    /// or the last one that we played, after they went back to white. Then it is what the scene wants that is on, or what we
    /// put back last, when nobody has chosen anything since. `state`: what the bridge says, which does know how bright it is.
    fn really(&self, light: &Value, state: &Value) -> (Option<Value>, Value) {
        let all = self.get("scene").unwrap_or_default();
        let wants = |scene: &Value| scene["actions"].as_array()?.iter().find(|a| a["target"]["rid"] == light["id"]).map(|a| a["action"].clone());
        let mut mine: Vec<(&Value, Value)> = all.iter().filter_map(|s| Some((s, wants(s)?))).collect();
        // ISO 8601: the order of the text is that of the time
        let when = |scene: &Value| scene["status"]["last_recall"].as_str().unwrap_or_default().to_owned();
        mine.sort_by_key(|(scene, _)| std::cmp::Reverse(when(scene)));
        for (scene, wants) in mine.iter().take(3) {
            log(&self.store, &format!("  scene {}: {}, last {}, wants {wants}", scene["metadata"]["name"], scene["status"]["active"], scene["status"]["last_recall"]));
        }
        let chosen = mine.first().map(|(scene, _)| when(scene)).unwrap_or_default();
        let on = mine.iter().find(|(scene, _)| scene["status"]["active"] == "static").map(|(_, wants)| wants.clone());
        let really = on.or_else(|| {
            let sent: Value = serde_json::from_str(&std::fs::read_to_string(self.store.folder.join(SENT)).unwrap_or_default()).unwrap_or_default();
            let sent = &sent[light["id"].as_str()?];
            let last = || mine.first().filter(|(_, wants)| !chosen.is_empty() && wants["on"]["on"] == true).map(|(_, wants)| wants.clone());
            if sent.is_null() {
                return last();
            }
            let same = ["color", "color_temperature"].iter().all(|k| sent[*k] == state[*k]);
            let point = |v: &Value| Some((v["x"].as_f64()?, v["y"].as_f64()?));
            let ours = point(&state["color"]["xy"]).is_some_and(|(x, y)| match sent[PLAYED].as_array() {
                Some(played) => played.iter().any(|p| (p[0].as_f64().unwrap_or(9.0) - x).abs() < 0.006 && (p[1].as_f64().unwrap_or(9.0) - y).abs() < 0.006),
                None => sent["color_temperature"].is_object(), // not known any more: it went back to white, and tells a colour
            });
            if !same && !ours {
                return None; // the user has taken this one
            }
            if chosen.as_str() > sent[CHOSEN].as_str().unwrap_or_default() { last() } else { None }.or_else(|| Some(sent.clone()))
        });
        let really = really.and_then(|wants| {
            let mut out = wants.as_object()?.clone();
            out.retain(|k, _| ["on", "dimming", "color", "color_temperature", "gradient", "effects", "effects_v2"].contains(&k.as_str()));
            if state["dimming"].is_object() {
                out.insert("dimming".into(), state["dimming"].clone());
            }
            (out.get("on")?["on"] == true).then(|| out.into()) // it is on, whatever the scene says
        });
        (really, chosen.into())
    }

    /// Notes what lamps of other makers are given back, and what they had from us: see `really`.
    fn keep_sent(&self, lights: &[(&String, &Value)]) {
        let file = self.store.folder.join(SENT);
        let mut all: Map<String, Value> = std::fs::read(&file).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default();
        let played = lock(&self.played);
        for (light, state) in lights.iter().filter(|(_, state)| state[PLAIN] == true) {
            let mut state = (*state).clone();
            if let Some(played) = played.get(*light) {
                state[PLAYED] = json!(played);
            }
            all.insert(light.trim_start_matches(PREFIX).into(), state);
        }
        if !all.is_empty() {
            let _ = std::fs::write(file, json!(all).to_string());
        }
    }

    /// The moving scene that plays on this light: "scene/..." or "smart_scene/...", which goes by the time of day.
    fn moving(&self, light: &Value) -> Option<String> {
        let plays = |scene: &&Value| scene["actions"].as_array().is_some_and(|all| all.iter().any(|a| a["target"]["rid"] == light["id"]));
        if light["dynamics"]["status"] == "dynamic_palette"
            && let Some(scene) = self.get("scene").ok()?.iter().filter(|s| s["status"]["active"] == "dynamic_palette").find(plays)
        {
            return Some(format!("scene/{}", scene["id"].as_str()?));
        }
        let smart: Vec<Value> = self.get("smart_scene").ok()?.into_iter().filter(|s| s["state"] == "active").collect();
        let scene = smart.iter().find(|s| {
            let group = &s["group"];
            let (Some(kind), Some(id)) = (group["rtype"].as_str(), group["rid"].as_str()) else { return false };
            let group = self.get(&format!("{kind}/{id}")).unwrap_or_default();
            group.iter().flat_map(|g| g["children"].as_array().into_iter().flatten()).any(|c| c["rid"] == light["id"] || c["rid"] == light["owner"]["rid"])
        })?;
        Some(format!("smart_scene/{}", scene["id"].as_str()?))
    }

    fn one(&self, light: &str) -> Result<Value, String> {
        self.get(&format!("light/{}", light.trim_start_matches(PREFIX)))?.into_iter().next().ok_or("The Hue bridge does not know this light any more.".into())
    }
}

/// Lets go of the bridge. Its own list of programs keeps the entry until the user removes it in the Hue app.
pub fn forget(store: &Store) -> Result<(), String> {
    let _ = std::fs::remove_file(store.folder.join(BEFORE));
    store.update(&json!({"hue": {"ip": "", "id": "", "name": "", "key": ""}}))
}

impl Bridge for Hue {
    fn prefix(&self) -> &'static str {
        PREFIX
    }

    fn marker(&self) -> &'static str {
        "room-active-hue"
    }

    fn ready(&self) -> bool {
        self.access().is_ok()
    }

    fn lights(&self) -> Result<Vec<Value>, String> {
        let lights = self.get("light")?;
        // the rooms, so that the list is easier to read
        let mut rooms: HashMap<String, String> = HashMap::new();
        for room in self.get("room").unwrap_or_default() {
            for child in room["children"].as_array().into_iter().flatten() {
                rooms.insert(child["rid"].as_str().unwrap_or_default().into(), room["metadata"]["name"].as_str().unwrap_or_default().into());
            }
        }
        let mut out: Vec<Value> = lights.iter().filter_map(|l| {
            let id = l["id"].as_str()?;
            Some(json!({
                "id": format!("{PREFIX}{id}"),
                "name": l["metadata"]["name"].as_str().unwrap_or(id),
                "area": rooms.get(l["owner"]["rid"].as_str().unwrap_or_default()).map_or("", String::as_str),
                "color": l["color"].is_object(),
                "effects": l["effects"]["effect_values"].as_array().cloned().unwrap_or_default(),
                "on": l["on"]["on"] == true,
                "group": false,
            }))
        }).collect();
        out.sort_by_key(|l| (l["color"] == false, l["area"].to_string(), l["name"].to_string().to_lowercase()));
        Ok(out)
    }

    fn remember(&self, place: &str, lights: &[String]) -> Result<(), String> {
        let mut states = Map::new();
        for light in lights {
            let now = self.one(light)?;
            let mut state = state(&now);
            if let Some(scene) = Some(()).filter(|()| state["on"]["on"] == true).and_then(|()| self.moving(&now)) {
                state[SCENE] = scene.into();
            }
            let (maker, own) = self.maker(&now);
            if !own {
                if state["on"]["on"] == true && state.get(SCENE).is_none() {
                    let (better, chosen) = self.really(&now, &state);
                    if let Some(better) = better.filter(|better| *better != state) {
                        log(&self.store, &format!("{light}: the bridge says {state}, but it is {better}"));
                        state = better;
                    }
                    state[CHOSEN] = chosen;
                }
                state[PLAIN] = true.into();
            }
            log(&self.store, &format!("{place}: {light} ({}; {maker}; mode {}) was {state}", now["metadata"]["name"].as_str().unwrap_or_default(), now["mode"]));
            states.insert(light.clone(), state);
        }
        let mut before = lock(&self.before);
        before.insert(place.into(), states.into());
        self.keep(&before);
        Ok(())
    }

    fn restore(&self, place: &str) -> Result<(), String> {
        let states = lock(&self.before).get(place).cloned().unwrap_or_default();
        self.keep_sent(&states.as_object().into_iter().flatten().collect::<Vec<_>>());
        let mut done = Ok(());
        for (light, state) in states.as_object().into_iter().flatten() {
            let what = format!("light/{}", light.trim_start_matches(PREFIX));
            let body = if state[PLAIN] == true { at_once(state) } else { first(state) };
            // Ours may still play. An effect takes no time to change, so it goes first.
            if body.get("effects").is_none() && body.get("effects_v2").is_none() && self.one(light).is_ok_and(|l| l["effects"]["status"].as_str().is_some_and(|e| e != "no_effect")) {
                let _ = self.tell(&what, &json!({"effects": {"effect": "no_effect"}}));
            }
            done = self.tell(&what, &body).and(done);
        }
        done
    }

    fn forget(&self, place: &str) {
        let mut before = lock(&self.before);
        before.remove(place);
        self.keep(&before);
    }

    fn rounds(&self) -> u32 {
        ROUNDS
    }

    fn settle(&self, places: &[String], round: u32) {
        let before = lock(&self.before).clone();
        let states: Vec<_> = places.iter().filter_map(|p| before.get(p)?.as_object()).flatten().filter(|(_, state)| round == 0 || state[PLAIN] == true).collect();
        let mut scenes: Vec<&str> = vec![];
        let (moving, still): (Vec<_>, Vec<_>) = states.iter().copied().partition(|(_, state)| state[SCENE].is_string());
        for scene in moving.iter().filter_map(|(_, state)| state[SCENE].as_str()) {
            if !scenes.contains(&scene) {
                scenes.push(scene);
            }
        }
        for (light, state) in &still {
            let mut body = at_once(state);
            if state[PLAIN] != true && body.get("dynamics").is_some() {
                body["dynamics"] = json!({"duration": 400});
            }
            let _ = self.tell(&format!("light/{}", light.trim_start_matches(PREFIX)), &body);
        }
        for (light, state) in still.iter().filter(|(_, state)| state["on"]["on"] == false) {
            // For the next time it is switched on. Not before it is off: that could keep it on
            let mut later = (*state).clone();
            if let Some(later) = later.as_object_mut() {
                later.retain(|k, _| k != "on" && !NOTES.contains(&k.as_str()));
            }
            let _ = self.tell(&format!("light/{}", light.trim_start_matches(PREFIX)), &later);
        }
        for scene in scenes {
            let _ = self.tell(scene, &json!({"recall": {"action": if scene.starts_with("smart") { "activate" } else { "dynamic_palette" }}}));
        }
        if round > 0 && round + 1 < ROUNDS || states.is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(600));
        for (light, _) in &states {
            let now = self.one(light).map_or_else(|why| why, |l| state(&l).to_string());
            log(&self.store, &format!("{light} is now {now}"));
        }
    }

    fn drop_remembered(&self) {
        let mut before = lock(&self.before);
        before.clear();
        self.keep(&before);
    }

    fn set(&self, lights: &[String], look: &Look, effect: Option<&str>, stop: bool) -> Result<(), String> {
        let (x, y) = xy(look.color);
        let level = (look.level / 255.0 * 100.0).clamp(1.0, 100.0);
        if effect.is_none() && look.level > 0.0 {
            let mut all = lock(&self.played);
            for light in lights {
                let played = all.entry(light.clone()).or_default();
                played.retain(|p| *p != (x, y));
                played.push((x, y));
                if played.len() > MANY {
                    played.remove(0);
                }
            }
        }
        for light in lights {
            if stop {
                self.put(light, &json!({"effects": {"effect": "no_effect"}}))?;
            }
            self.put(light, &match effect {
                None if look.level <= 0.0 => json!({"on": {"on": false}, "dynamics": {"duration": (look.seconds * 1000.0).round() as u32}}),
                Some(effect) => json!({"on": {"on": true}, "effects": {"effect": effect}}),
                None => json!({
                    "on": {"on": true}, "dimming": {"brightness": (level * 10.0).round() / 10.0}, "color": {"xy": {"x": (x * 1e4).round() / 1e4, "y": (y * 1e4).round() / 1e4}},
                    "dynamics": {"duration": (look.seconds * 1000.0).round() as u32},
                }),
            })?;
        }
        Ok(())
    }

    fn off(&self, light: &str) -> Result<bool, String> {
        Ok(self.one(light)?["on"]["on"] == false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_address_at_home_can_be_a_bridge() {
        assert_eq!(base(" 192.168.2.40/ ").unwrap(), "https://192.168.2.40");
        assert_eq!(base("http://10.0.0.9").unwrap(), "https://10.0.0.9");
        for bad in ["", "8.8.8.8", "hue.example", "192.168.2.40.evil.example", "192.168.2.40:x", "https://user@192.168.2.40"] {
            assert!(base(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn colours_become_points_and_states_can_be_sent_back() {
        let near = |(x, y): (f64, f64), (a, b): (f64, f64)| (x - a).abs() < 0.002 && (y - b).abs() < 0.002;
        assert!(near(xy([255, 0, 0]), (0.64, 0.33)) && near(xy([0, 0, 255]), (0.15, 0.06)) && near(xy([255; 3]), (0.3127, 0.329)) && near(xy([0; 3]), (0.3127, 0.329)));
        let light = json!({"id": "x", "on": {"on": false}, "dimming": {"brightness": 40.5, "min_dim_level": 1}, "color": {"xy": {"x": 0.3, "y": 0.2}, "gamut_type": "C"},
            "color_temperature": {"mirek": 300, "mirek_valid": true}, "effects": {"status": "no_effect"}});
        assert_eq!(state(&light), json!({"on": {"on": false}, "dimming": {"brightness": 40.5}, "color_temperature": {"mirek": 300}}));
        let mut light = light;
        light["color_temperature"]["mirek_valid"] = json!(false);
        assert_eq!(state(&light)["color"], json!({"xy": {"x": 0.3, "y": 0.2}}));
        light["effects"]["status"] = json!("candle");
        assert_eq!((&state(&light)["effects"], state(&light).get("color")), (&json!({"effect": "candle"}), None));
        // Newer bridges know its colour and speed, and effects the old list does not have
        light["effects_v2"] = json!({"status": {"effect": "cosmos", "parameters": {"color": {"xy": {"x": 0.2, "y": 0.1}}, "color_temperature": {"mirek": null, "mirek_valid": false}, "speed": 0.5}}});
        assert_eq!(state(&light)["effects_v2"], json!({"action": {"effect": "cosmos", "parameters": {"color": {"xy": {"x": 0.2, "y": 0.1}}, "speed": 0.5}}}));
        light["effects_v2"]["status"]["effect"] = json!("no_effect");
        light["effects"]["status"] = json!("no_effect");
        light["gradient"] = json!({"points": [{"color": {"xy": {"x": 0.1, "y": 0.1}}}, {"color": {"xy": {"x": 0.3, "y": 0.3}}}], "mode": "interpolated_palette", "points_capable": 5});
        assert_eq!((state(&light)["gradient"]["points"].as_array().unwrap().len(), &state(&light)["gradient"]["mode"], state(&light).get("color")), (2, &json!("interpolated_palette"), None));
        // A lamp of another maker: all at once, nothing fades and nothing of ours goes along
        let lit = json!({"on": {"on": true}, "dimming": {"brightness": 7.5}, "color": {"xy": {"x": 0.3, "y": 0.3}}, "plain": true});
        assert_eq!(at_once(&lit), json!({"on": {"on": true}, "dimming": {"brightness": 7.5}, "color": {"xy": {"x": 0.3, "y": 0.3}}, "dynamics": {"duration": 0}}));
        // One that was off only goes off at first
        assert_eq!(first(&state(&light)), json!({"on": {"on": false}, "dynamics": {"duration": 2000}}));
    }
}
