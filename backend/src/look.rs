//! The look: what an avatar is made of, as data. Checked on every way in, so that a stored look
//! always draws, and an agent that misspells a part is told the names there are.

use crate::scene::{hex, parts};
use rp_applet_guest::MethodError;
use serde_json::{json, Map, Value};

const MAX_OBJECTS: usize = 24;

type Checked = Result<Value, MethodError>;

fn names(section: &str) -> String {
    parts()[section].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default()
}

fn pick(v: &Value, what: &str, section: &str, default: &str) -> Checked {
    match v {
        Value::Null => Ok(json!(default)),
        Value::String(s) if parts()[section].get(s).is_some() => Ok(v.clone()),
        _ => Err(MethodError::invalid(format!("{what} is one of: {}", names(section)))),
    }
}

fn color(v: &Value, what: &str, default: &str) -> Checked {
    match v {
        Value::Null => Ok(json!(default)),
        Value::String(s) => {
            let c = hex(s.trim()).ok_or_else(|| MethodError::invalid(format!("{what} is a colour such as #8fd3ff")))?;
            let [r, g, b] = c.map(|x| (x * 255.0).round() as u8);
            Ok(json!(format!("#{r:02x}{g:02x}{b:02x}")))
        }
        _ => Err(MethodError::invalid(format!("{what} is a colour such as #8fd3ff"))),
    }
}

/// An object's colour may also be the body's own.
fn part_color(v: &Value, what: &str, default: &str) -> Checked {
    if v == "body" || (v.is_null() && default == "body") { Ok(json!("body")) } else { color(v, what, default) }
}

fn number(v: &Value, what: &str, default: f64, low: f64, high: f64) -> Checked {
    match v {
        Value::Null => Ok(json!(default)),
        Value::Number(n) => Ok(json!((n.as_f64().unwrap_or(default).clamp(low, high) * 1000.0).round() / 1000.0)),
        _ => Err(MethodError::invalid(format!("{what} is a number from {low} to {high}"))),
    }
}

/// Turns wrap around instead of stopping.
fn turn(v: &Value, what: &str) -> Checked {
    match v {
        Value::Null => Ok(json!(0.0)),
        Value::Number(n) => Ok(json!((((n.as_f64().unwrap_or(0.0) + 180.0).rem_euclid(360.0) - 180.0) * 10.0).round() / 10.0)),
        _ => Err(MethodError::invalid(format!("{what} is a number of degrees"))),
    }
}

/// Every field present and inside its limits.
pub fn checked(v: &Value) -> Checked {
    let (body, eyes, mouth, cheeks, view, ground) = (&v["body"], &v["eyes"], &v["mouth"], &v["cheeks"], &v["view"], &v["background"]);
    let mut objects = Vec::new();
    let given = v["objects"].as_array().cloned().unwrap_or_default();
    if given.len() > MAX_OBJECTS {
        return Err(MethodError::invalid(format!("An avatar wears at most {MAX_OBJECTS} objects")));
    }
    for (i, o) in given.iter().enumerate() {
        let part = pick(&o["part"], "part", "objects", "")?;
        let name = part.as_str().unwrap_or_default();
        let kit = &parts()["objects"][name];
        let own = |k: usize| kit["colors"][k].as_str().unwrap_or("#888888");
        let rest = kit["at"].as_array().map(|a| (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(90.0))).unwrap_or((0.0, 90.0));
        let id = o["id"].as_str().filter(|s| !s.is_empty() && s.len() <= 24 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).map(str::to_owned);
        let taken = |id: &str| objects.iter().any(|x: &Value| x["id"] == id);
        let id = id.filter(|id| !taken(id)).unwrap_or_else(|| (i + 1..).map(|n| format!("o{n}")).find(|id| !taken(id)).unwrap_or_default());
        objects.push(json!({
            "id": id,
            "part": part,
            "color": part_color(&o["color"], "color", own(0))?,
            "color2": part_color(&o["color2"], "color2", own(1))?,
            "size": number(&o["size"], "size", 1.0, 0.3, 2.5)?,
            "spin": turn(&o["spin"], "spin")?,
            "at": [
                if o["at"].is_array() { turn(&o["at"][0], "at[0]")? } else { json!(rest.0) },
                if o["at"].is_array() { number(&o["at"][1], "at[1]", rest.1, -90.0, 90.0)? } else { json!(rest.1) },
            ],
        }));
    }
    Ok(json!({
        "body": {
            "shape": pick(&body["shape"], "body.shape", "bodies", "mochi")?,
            "color": color(&body["color"], "body.color", "#8fd3ff")?,
            "color2": color(&body["color2"], "body.color2", "#ffffff")?,
            "pattern": pick(&body["pattern"], "body.pattern", "patterns", "plain")?,
            "finish": pick(&body["finish"], "body.finish", "finishes", "clay")?,
            "width": number(&body["width"], "body.width", 1.0, 0.7, 1.4)?,
            "height": number(&body["height"], "body.height", 1.0, 0.7, 1.4)?,
        },
        "eyes": {
            "style": pick(&eyes["style"], "eyes.style", "eyes", "bead")?,
            "color": color(&eyes["color"], "eyes.color", "#23202f")?,
            "color2": color(&eyes["color2"], "eyes.color2", "#3bb4f2")?,
            "size": number(&eyes["size"], "eyes.size", 1.0, 0.5, 1.8)?,
            "gap": number(&eyes["gap"], "eyes.gap", 1.0, 0.5, 1.7)?,
            "height": number(&eyes["height"], "eyes.height", 0.0, -1.0, 1.0)?,
        },
        "mouth": {
            "style": pick(&mouth["style"], "mouth.style", "mouths", "smile")?,
            "color": color(&mouth["color"], "mouth.color", "#3a2230")?,
            "size": number(&mouth["size"], "mouth.size", 1.0, 0.5, 2.0)?,
        },
        "cheeks": {
            "style": pick(&cheeks["style"], "cheeks.style", "cheeks", "blush")?,
            "color": color(&cheeks["color"], "cheeks.color", "#ff7d96")?,
        },
        "arms": pick(&v["arms"], "arms", "arms", "nubs")?,
        "feet": pick(&v["feet"], "feet", "feet", "stubs")?,
        "objects": objects,
        "background": {
            "style": pick(&ground["style"], "background.style", "backgrounds", "none")?,
            "color": color(&ground["color"], "background.color", "#fdebd3")?,
            "color2": color(&ground["color2"], "background.color2", "#ffd6ba")?,
        },
        "view": {
            "turn": turn(&view["turn"], "view.turn")?,
            "tilt": number(&view["tilt"], "view.tilt", 8.0, -80.0, 80.0)?,
            "zoom": number(&view["zoom"], "view.zoom", 1.0, 0.5, 3.0)?,
        },
    }))
}

/// `patch` over `base`: objects field by field, everything else replaced.
pub fn merged(base: &Value, patch: &Value) -> Value {
    match (base, patch) {
        (Value::Object(a), Value::Object(b)) => {
            let mut out: Map<String, Value> = a.clone();
            for (k, v) in b {
                let next = merged(out.get(k).unwrap_or(&Value::Null), v);
                out.insert(k.clone(), next);
            }
            Value::Object(out)
        }
        _ => patch.clone(),
    }
}

/// The same seed gives the same avatar, on every computer.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: &str) -> Self { Self(seed.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))) }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn chance(&mut self, p: f64) -> bool { self.unit() < p }
    fn between(&mut self, low: f64, high: f64) -> f64 { low + (high - low) * self.unit() }
    fn one<'a>(&mut self, from: &[&'a str]) -> &'a str { from[(self.next() % from.len() as u64) as usize] }
}

/// A whole avatar from a seed. Colours come from one palette so that they go together.
pub fn random(seed: &str) -> Checked {
    let mut dice = Dice::new(seed);
    let palettes = parts()["palettes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let palette = &palettes[(dice.next() % palettes.len() as u64) as usize];
    let mut shape = dice.one(&["mochi", "mochi", "ball", "gumdrop", "gumdrop", "egg", "bean", "pudding", "cube", "pear", "drop", "ghost", "cloud", "star", "flower", "heart"]);
    // Some plain combinations are somebody else's character: a pink ball with arms and feet, a pink
    // starfish, a yellow pill.
    let [r, g, b] = palette["body"].as_str().and_then(hex).unwrap_or([0.5; 3]);
    let (pink, yellow, green) = (r > 0.85 && g < 0.75 && b > 0.55, r > 0.85 && g > 0.7 && b < 0.6, g > r && g > b);
    if (pink && matches!(shape, "ball" | "star")) || (yellow && shape == "bean") {
        shape = "gumdrop";
    }
    let (accent, accent2) = if dice.chance(0.5) { ("accent", "accent2") } else { ("accent2", "accent") };
    let mut objects: Vec<Value> = Vec::new();
    let mut wear = |dice: &mut Dice, from: &[&str], paint: [&Value; 2]| {
        let part = dice.one(from);
        let mut object = json!({ "part": part });
        // Ears are the body's; metal, wood and glass keep their own colours.
        if !["cat-ears", "bunny-ears", "bear-ears", "horns", "crown", "halo", "sprout", "shades", "moustache", "bandage", "wings"].contains(&part) {
            object["color"] = paint[0].clone();
            object["color2"] = paint[1].clone();
        }
        objects.push(object);
    };
    let paint = [&palette[accent], &palette[accent2]];
    let back = [&palette[accent2], &palette[accent]];
    // So are a green one with a single eye and a one-eyed one with horns.
    let eyes = dice.one(&["bead", "bead", "bead", "sparkle", "sparkle", "googly", "happy", "sleepy", "wink", "calm", "one"]);
    let eyes = if eyes == "one" && green { "bead" } else { eyes };
    // A pointed or lobed body has no room for a hat, a band over the head or one around the neck.
    let round = !matches!(shape, "drop" | "star" | "flower" | "heart");
    if round && dice.chance(0.62) {
        wear(&mut dice, &["top-hat", "beanie", "beanie", "party-hat", "crown", "wizard-hat", "mushroom", "propeller", "halo", "sprout", "sprout", "antenna", "antennae"], paint);
    } else if round && dice.chance(0.6) {
        let ears = ["cat-ears", "bunny-ears", "bear-ears", "headphones", "headset", "horns"];
        wear(&mut dice, if eyes == "one" { &ears[..5] } else { &ears }, paint);
    } else if shape != "star" && dice.chance(0.5) {
        wear(&mut dice, &["cat-ears", "bunny-ears", "bear-ears"], paint);
    } else if dice.chance(0.6) {
        wear(&mut dice, &["bow", "flower", "star", "heart"], paint);
    }
    if eyes != "one" && dice.chance(0.24) {
        wear(&mut dice, &["glasses", "glasses", "shades", "moustache"], back);
    }
    if dice.chance(0.3) {
        let neck = ["bow-tie", "bell", "scarf"];
        wear(&mut dice, match shape { _ if !round || shape == "cloud" => &neck[..1], "mochi" => &neck[..2], _ => &neck }, back);
    }
    if dice.chance(0.12) {
        wear(&mut dice, &["wings", "balloon", "bandage"], back);
    }
    let side = if dice.chance(0.5) { 1.0 } else { -1.0 };
    checked(&json!({
        "body": {
            "shape": shape,
            "color": palette["body"],
            "color2": palette["body2"],
            "pattern": dice.one(&["plain", "plain", "plain", "fade", "fade", "belly", "belly", "spots", "stripes"]),
            "finish": dice.one(&["clay", "clay", "clay", "gloss", "gloss", "pearl"]),
            "width": dice.between(0.94, 1.08),
            "height": dice.between(0.92, 1.08),
        },
        "eyes": { "style": eyes, "color2": palette[accent], "size": dice.between(0.95, 1.35), "gap": dice.between(0.85, 1.25), "height": dice.between(-0.3, 0.3) },
        "mouth": { "style": dice.one(&["smile", "smile", "smile", "grin", "cat", "cat", "oh", "tongue", "fang", "beak"]), "size": dice.between(0.9, 1.25) },
        "cheeks": { "style": dice.one(&["blush", "blush", "blush", "freckles", "none"]) },
        "arms": dice.one(&["nubs", "nubs", "wave", "cheer", "none"]),
        "feet": dice.one(&["stubs", "stubs", "paws", "none"]),
        "objects": objects,
        "background": { "style": "fade", "color": palette["sky"], "color2": palette["sky2"] },
        "view": { "turn": side * dice.between(8.0, 24.0), "tilt": dice.between(6.0, 12.0), "zoom": 1.0 },
    }))
}
