//! `@rightplace/avatar-maker` methods (profile `portable-wasm-v1`). One Resource is one folder of
//! avatars. An avatar is a look (JSON), never a picture: pictures are drawn from it here, without
//! a screen, so that an agent can make itself a face while no page is open.

mod geom;
mod jpeg;
mod look;
mod render;
mod root;
mod scene;

use root::{Root, R};
use rp_applet_guest::{Ctx, MethodError};
use serde_json::{json, Value};

rp_applet_guest::methods! {
    health => health,
    getResourceContext => get_resource_context,
    listParts => list_parts,
    randomLook => random_look,
    listAvatars => list_avatars,
    getAvatar => get_avatar,
    createAvatar => create_avatar,
    updateAvatar => update_avatar,
    deleteAvatar => delete_avatar,
    exportImage => export_image,
    saveImageAs => save_image_as,
    makeAgentFace => make_agent_face,
}

const SIZES: std::ops::RangeInclusive<u64> = 32..=2048;
/// What RightPlace keeps as an agent's picture is about 14 KB, a 128 x 128 one.
const FACE_SIZE: usize = 128;
const FACE_BYTES: usize = 13_500;

fn health(ctx: &Ctx, _: Value) -> R {
    Ok(json!({ "ok": true, "appletId": ctx.applet_id }))
}

fn text(params: &Value, key: &str) -> Result<String, MethodError> {
    params[key].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).ok_or_else(|| MethodError::invalid(format!("`{key}` is required")))
}

/// One change of a folder at a time.
fn change<T>(ctx: &Ctx, params: &Value, action: impl FnOnce(&Root) -> Result<T, MethodError>) -> Result<T, MethodError> {
    let key = format!("avatars:{}", text(params, "resourceId")?);
    let granted = ctx.op("lock.acquire", json!({ "key": key }))?;
    let outcome = Root::open(ctx).and_then(|root| action(&root));
    let _ = ctx.op("lock.release", json!({ "lockRef": granted["lockRef"] }));
    outcome
}

fn path_of(id: &str) -> Result<String, MethodError> {
    let plain = !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_alphanumeric());
    if plain { Ok(format!("avatars/{id}.json")) } else { Err(MethodError::invalid("`avatarId` is an id from listAvatars")) }
}

fn load(root: &Root, id: &str) -> R {
    let path = path_of(id)?;
    if !root.exists(&path)? {
        return Err(MethodError::coded("not_found", "There is no avatar with this id. listAvatars lists them."));
    }
    let mut avatar: Value = serde_json::from_str(&root.read(&path)?).map_err(|error| MethodError::new(format!("The avatar's file cannot be read: {error}")))?;
    avatar["look"] = look::checked(&avatar["look"])?;
    Ok(avatar)
}

fn save(root: &Root, avatar: &Value) -> Result<(), MethodError> {
    let text = serde_json::to_string_pretty(avatar).unwrap_or_default() + "\n";
    root.write(&path_of(avatar["id"].as_str().unwrap_or_default())?, &text)
}

fn all(root: &Root) -> Result<Vec<Value>, MethodError> {
    let mut avatars: Vec<Value> = Vec::new();
    for file in root.files("avatars")? {
        // A file somebody broke by hand is left alone and does not hide the others.
        if let Some(avatar) = file.strip_suffix(".json").and_then(|id| load(root, id).ok()) {
            avatars.push(avatar);
        }
    }
    avatars.sort_by(|a, b| b["createdAt"].as_f64().unwrap_or(0.0).total_cmp(&a["createdAt"].as_f64().unwrap_or(0.0)));
    Ok(avatars)
}

fn name_or(params: &Value, other: &str) -> String {
    let name: String = params["name"].as_str().unwrap_or_default().trim().chars().take(80).collect();
    if name.is_empty() { other.to_owned() } else { name }
}

const NAMES: [&str; 24] = [
    "Mochi", "Pip", "Bobo", "Nori", "Tofu", "Dot", "Puddle", "Bean", "Momo", "Pebble", "Suri", "Biscuit", "Lumi", "Taro", "Pom", "Nib", "Kiki", "Dumpling", "Olive", "Button",
    "Miso", "Sprig", "Coco", "Wisp",
];

fn new_avatar(name: &str, seed: &str, look: Value) -> Value {
    let id: String = rp_applet_guest::uuid_v4().chars().filter(char::is_ascii_alphanumeric).take(12).collect();
    let now = rp_applet_guest::now_ms().floor();
    json!({ "format": 1, "id": id, "name": name, "seed": seed, "createdAt": now, "updatedAt": now, "look": look })
}

fn seed_of(params: &Value) -> String {
    params["seed"].as_str().filter(|s| !s.is_empty()).map(|s| s.chars().take(200).collect()).unwrap_or_else(rp_applet_guest::uuid_v4)
}

fn list_parts(_: &Ctx, _: Value) -> R {
    let kit = scene::parts();
    let labels = |section: &str| -> Value {
        kit[section].as_object().into_iter().flatten().map(|(id, part)| (id.clone(), part["label"].as_str().map_or_else(|| part.clone(), |l| json!(l)))).collect::<serde_json::Map<_, _>>().into()
    };
    let objects: Vec<Value> = kit["objects"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, part)| json!({ "part": id, "label": part["label"], "group": kit["groups"][part["group"].as_str().unwrap_or_default()], "movable": part["wear"] != true }))
        .collect();
    Ok(json!({
        "bodies": labels("bodies"), "patterns": labels("patterns"), "finishes": labels("finishes"), "eyes": labels("eyes"), "mouths": labels("mouths"),
        "cheeks": labels("cheeks"), "arms": labels("arms"), "feet": labels("feet"), "backgrounds": labels("backgrounds"), "objects": objects,
    }))
}

fn random_look(_: &Ctx, params: Value) -> R {
    let seed = seed_of(&params);
    Ok(json!({ "seed": seed, "look": look::random(&seed)? }))
}

fn list_avatars(ctx: &Ctx, params: Value) -> R {
    let avatars = all(&Root::open(ctx)?)?;
    if params["withLook"] == true {
        return Ok(avatars.into());
    }
    Ok(avatars.iter().map(|a| json!({ "id": a["id"], "name": a["name"], "agent": a["agent"], "createdAt": a["createdAt"], "updatedAt": a["updatedAt"], "shape": a["look"]["body"]["shape"], "color": a["look"]["body"]["color"] })).collect())
}

fn get_avatar(ctx: &Ctx, params: Value) -> R {
    load(&Root::open(ctx)?, &text(&params, "avatarId")?)
}

fn create_avatar(ctx: &Ctx, params: Value) -> R {
    let seed = seed_of(&params);
    // A copy of another avatar, or a throw of the dice; what is asked for goes over it.
    let base = match params["from"].as_str() {
        Some(id) => load(&Root::open(ctx)?, id)?["look"].clone(),
        None => look::random(&seed)?,
    };
    let look = look::checked(&look::merged(&base, &params["look"].as_object().map_or_else(|| json!({}), |_| params["look"].clone())))?;
    let name = name_or(&params, NAMES[seed.bytes().map(usize::from).sum::<usize>() % NAMES.len()]);
    let avatar = new_avatar(&name, &seed, look);
    change(ctx, &params, |root| save(root, &avatar))?;
    Ok(avatar)
}

fn update_avatar(ctx: &Ctx, params: Value) -> R {
    let id = text(&params, "avatarId")?;
    change(ctx, &params, |root| {
        let mut avatar = load(root, &id)?;
        let mut look = look::merged(&avatar["look"], &params["look"].as_object().map_or_else(|| json!({}), |_| params["look"].clone()));
        if let Some(gone) = params["removeObjects"].as_array() {
            if let Some(objects) = look["objects"].as_array_mut() {
                objects.retain(|o| !gone.contains(&o["id"]) && !gone.contains(&o["part"]));
            }
        }
        if let (Some(more), Some(objects)) = (params["addObjects"].as_array(), look["objects"].as_array_mut()) {
            objects.extend(more.iter().cloned());
        }
        avatar["look"] = look::checked(&look)?;
        avatar["name"] = json!(name_or(&params, avatar["name"].as_str().unwrap_or("Avatar")));
        avatar["updatedAt"] = json!(rp_applet_guest::now_ms().floor());
        save(root, &avatar)?;
        Ok(avatar)
    })
}

fn delete_avatar(ctx: &Ctx, params: Value) -> R {
    let id = text(&params, "avatarId")?;
    change(ctx, &params, |root| {
        root.trash(&path_of(&id)?)?;
        Ok(json!({ "deleted": id }))
    })
}

struct Shot {
    size: usize,
    jpeg: bool,
    look: Value,
}

fn shot(params: &Value, avatar: &Value) -> Result<Shot, MethodError> {
    let size = match &params["size"] {
        Value::Null => 1024,
        v => v.as_u64().filter(|s| SIZES.contains(s)).ok_or_else(|| MethodError::invalid("`size` is a whole number from 32 to 2048"))?,
    };
    let jpeg = match params["format"].as_str() {
        None | Some("png") => false,
        Some("jpeg" | "jpg") => true,
        Some(_) => return Err(MethodError::invalid("`format` is png or jpeg")),
    };
    let mut patch = json!({ "view": params["view"].as_object().map_or_else(|| json!({}), |_| params["view"].clone()) });
    if params["transparent"] == true {
        patch["background"] = json!({ "style": "none" });
    }
    Ok(Shot { size: size as usize, jpeg, look: look::checked(&look::merged(&avatar["look"], &patch))? })
}

fn pixels(look: &Value, size: usize) -> Vec<u8> {
    render::draw(&scene::build(look), &render::View::read(&look["view"]), &render::Ground::read(&look["background"]), size)
}

fn encoded(shot: &Shot) -> Result<Vec<u8>, MethodError> {
    let rgba = pixels(&shot.look, shot.size);
    if shot.jpeg { Ok(render::jpeg(&rgba, shot.size, 92)) } else { render::png(&rgba, shot.size) }
}

/// A file name from an avatar's name: letters and digits of any script.
fn file_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().take(48) {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    if out.is_empty() { "avatar".into() } else { out.to_owned() }
}

fn export_image(ctx: &Ctx, params: Value) -> R {
    let resource = text(&params, "resourceId")?;
    let id = text(&params, "avatarId")?;
    let root = Root::open(ctx)?;
    let avatar = load(&root, &id)?;
    let shot = shot(&params, &avatar)?;
    let bytes = encoded(&shot)?;
    let name = file_name(avatar["name"].as_str().unwrap_or_default());
    let path = format!("pictures/{name}-{}-{}.{}", &id[..id.len().min(4)], shot.size, if shot.jpeg { "jpg" } else { "png" });
    root.write_bytes(&path, &bytes)?;
    let (project, path) = root::place(ctx, &resource, &path)?;
    Ok(json!({ "projectId": project, "path": path, "size": shot.size, "bytes": bytes.len() }))
}

/// The save dialog, for the page. `null` when the person cancels.
fn save_image_as(ctx: &Ctx, params: Value) -> R {
    let avatar = load(&Root::open(ctx)?, &text(&params, "avatarId")?)?;
    let shot = shot(&params, &avatar)?;
    let (kind, ending) = if shot.jpeg { ("JPEG picture", "jpg") } else { ("PNG picture", "png") };
    let name = format!("{}.{ending}", file_name(avatar["name"].as_str().unwrap_or_default()));
    let picked = ctx.op("localFs.saveFile", json!({ "defaultFileName": name, "filters": [{ "name": kind, "extensions": [ending] }] }))?;
    let Some(path) = picked["path"].as_str() else { return Ok(Value::Null) };
    let folder = &path[..path.rfind(['/', '\\']).unwrap_or(0)];
    root::write_lease(ctx, json!({ "leaseId": picked["leaseId"], "path": path, "basePath": folder, "overwrite": true }), &encoded(&shot)?)?;
    Ok(json!({ "path": path }))
}

/// The milestone: one agent, one face of its own. The first call draws it from the agent's id, so an
/// agent looks the same again in another folder; `again` throws the dice once more.
fn make_agent_face(ctx: &Ctx, params: Value) -> R {
    let resource = text(&params, "resourceId")?;
    let caller = rp_applet_guest::caller().filter(|c| c.kind == "agent");
    let own = caller.as_ref().and_then(|c| c.agent.as_ref()?.connection_id.clone());
    let agent = match params["agentId"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        Some(id) => id.to_owned(),
        None => own.clone().ok_or_else(|| MethodError::invalid("Say whose face it is: pass `agentId`, an id from `rprp connections agents --json`"))?,
    };
    let own_name = caller.filter(|_| own.as_deref() == Some(agent.as_str())).map(|c| c.name).unwrap_or_default();
    let again = params["again"] == true;
    let patch = params["look"].as_object().map_or_else(|| json!({}), |_| params["look"].clone());

    let avatar = change(ctx, &params, |root| {
        let found = all(root)?.into_iter().find(|a| a["agent"]["connectionId"] == agent.as_str());
        let mut avatar = match found {
            Some(mut avatar) => {
                if again {
                    let seed = rp_applet_guest::uuid_v4();
                    avatar["look"] = look::random(&seed)?;
                    avatar["seed"] = json!(seed);
                }
                avatar["name"] = json!(name_or(&params, avatar["name"].as_str().unwrap_or("Agent")));
                avatar["updatedAt"] = json!(rp_applet_guest::now_ms().floor());
                avatar
            }
            None => {
                let seed = if again { rp_applet_guest::uuid_v4() } else { agent.clone() };
                let mut avatar = new_avatar(&name_or(&params, if own_name.is_empty() { "Agent" } else { &own_name }), &seed, look::random(&seed)?);
                avatar["agent"] = json!({ "connectionId": agent });
                avatar
            }
        };
        avatar["look"] = look::checked(&look::merged(&avatar["look"], &patch))?;
        save(root, &avatar)?;
        Ok(avatar)
    })?;

    // An agent's picture is a small circle: it always has a ground, and the avatar fills it.
    let mut close = avatar["look"].clone();
    if close["background"]["style"] == "none" {
        close["background"]["style"] = json!("fade");
    }
    let root = Root::open(ctx)?;
    let id = avatar["id"].as_str().unwrap_or_default();
    let small = pixels(&close, FACE_SIZE);
    let mut face = Vec::new();
    for quality in [92, 84, 74, 60, 40] {
        face = render::jpeg(&small, FACE_SIZE, quality);
        if face.len() <= FACE_BYTES {
            break;
        }
    }
    let (face_path, large_path) = (format!("pictures/face-{id}.jpg"), format!("pictures/face-{id}-512.png"));
    root.write_bytes(&face_path, &face)?;
    root.write_bytes(&large_path, &render::png(&pixels(&close, 512), 512)?)?;
    let (project, picture) = root::place(ctx, &resource, &face_path)?;
    Ok(json!({
        "avatar": avatar,
        "agentId": agent,
        "projectId": project,
        "picture": picture,
        "largePicture": root::place(ctx, &resource, &large_path)?.1,
        "next": "Set it: rprp connections picture <agentId> <folderPath of `rprp project get <projectId>`>/<picture>",
    }))
}

fn get_resource_context(ctx: &Ctx, params: Value) -> R {
    let id = text(&params, "resourceId")?;
    let avatars = all(&Root::open(ctx)?)?;
    let mut lines = vec!["# Avatar Maker".to_owned(), String::new(), format!("- **Resource:** `{id}`"), format!("- **Avatars:** {}", avatars.len())];
    for a in avatars.iter().take(30) {
        lines.push(format!("  - {} (`{}`): {}", a["name"].as_str().unwrap_or_default(), a["id"].as_str().unwrap_or_default(), a["look"]["body"]["shape"].as_str().unwrap_or_default()));
    }
    Ok(json!({ "markdown": lines.join("\n") + "\n" }))
}

#[cfg(test)]
mod tests;
