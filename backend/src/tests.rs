use crate::{look, render, scene};
use serde_json::json;

fn picture(look: &serde_json::Value, size: usize) -> Vec<u8> {
    render::draw(&scene::build(look), &render::View::read(&look["view"]), &render::Ground::read(&look["background"]), size)
}

/// Every part draws, is closed (nothing faces the wrong way out) and stays inside the picture.
#[test]
fn every_part_draws() {
    let kit = scene::parts();
    let sections = [("body", "shape", "bodies"), ("body", "pattern", "patterns"), ("body", "finish", "finishes"), ("eyes", "style", "eyes"), ("mouth", "style", "mouths"), ("cheeks", "style", "cheeks")];
    let mut looks = Vec::new();
    for (section, key, names) in sections {
        for name in kit[names].as_object().unwrap().keys() {
            looks.push((name.clone(), json!({ section: { key: name } })));
        }
    }
    for limb in ["arms", "feet"] {
        looks.extend(kit[limb].as_object().unwrap().keys().map(|name| (name.clone(), json!({ limb: name }))));
    }
    looks.extend(kit["objects"].as_object().unwrap().keys().map(|name| (name.clone(), json!({ "objects": [{ "part": name }] }))));
    for (name, look) in looks {
        let scene = scene::build(&look::checked(&look).unwrap());
        for piece in &scene.pieces {
            assert!(piece.mesh.pos.iter().flatten().chain(piece.mesh.nor.iter().flatten()).all(|x| x.is_finite()), "{name}: {}", piece.owner);
            // The signed volume of a closed mesh with its faces out is positive.
            let volume: f64 = piece.mesh.tri.iter().map(|t| { let [a, b, c] = t.map(|i| piece.mesh.pos[i as usize]); crate::geom::dot(a, crate::geom::cross(b, c)) }).sum();
            assert!(volume > -1e-3, "{name}: {} is inside out ({volume})", piece.owner);
        }
    }
}

#[test]
fn a_seed_always_gives_the_same_avatar() {
    assert_eq!(look::random("agent-1").unwrap(), look::random("agent-1").unwrap());
    assert_ne!(look::random("agent-1").unwrap(), look::random("agent-2").unwrap());
    for i in 0..400 {
        let look = look::random(&format!("seed {i}")).unwrap();
        assert_eq!(look::checked(&look).unwrap(), look, "a checked look stays as it is");
    }
}

#[test]
fn a_wrong_name_is_answered_with_the_right_ones() {
    let error = look::checked(&json!({ "body": { "shape": "blobby" } })).unwrap_err();
    assert!(error.message.contains("mochi"), "{}", error.message);
    assert!(look::checked(&json!({ "body": { "color": "blue" } })).is_err());
}

#[test]
fn a_picture_is_clear_around_the_avatar_and_solid_inside() {
    let look = look::checked(&json!({ "view": { "tilt": 0 } })).unwrap();
    let rgba = picture(&look, 96);
    assert_eq!(rgba[3], 0);
    assert_eq!(rgba[(48 * 96 + 48) * 4 + 3], 255);
}

/// The page draws from the same numbers: `tests/golden.test.ts` reads this file.
#[test]
fn golden() {
    let looks = [
        json!({}),
        json!({ "body": { "shape": "ghost", "width": 1.1 }, "eyes": { "style": "wink", "gap": 1.2 }, "mouth": { "style": "grin" }, "arms": "wave", "feet": "paws", "objects": [{ "part": "wizard-hat" }, { "part": "glasses" }, { "part": "scarf" }] }),
        json!({ "body": { "shape": "cloud" }, "eyes": { "style": "one" }, "mouth": { "style": "cat" }, "objects": [{ "part": "bunny-ears", "at": [90, 60] }, { "part": "heart", "spin": 40, "size": 1.4 }, { "part": "wings" }, { "part": "moustache" }, { "part": "crown", "at": [20, 70] }] }),
        json!({ "body": { "shape": "heart", "height": 0.8 }, "eyes": { "style": "googly" }, "objects": [{ "part": "headphones" }, { "part": "balloon" }, { "part": "ring", "at": [-120, 10] }] }),
    ];
    let round = |x: f64| (x * 1e6).round() / 1e6;
    let golden: Vec<_> = looks
        .iter()
        .map(|look| {
            let look = look::checked(look).unwrap();
            let scene = scene::build(&look);
            let pieces: Vec<_> = scene
                .pieces
                .iter()
                .map(|p| {
                    let sum = |of: &Vec<[f64; 3]>| [0, 1, 2].map(|i| round(of.iter().enumerate().map(|(k, v)| v[i] * (1.0 + (k % 7) as f64)).sum::<f64>() / of.len() as f64));
                    json!({ "owner": p.owner, "finish": p.finish, "color": p.color.map(round), "vertices": p.mesh.pos.len(), "triangles": p.mesh.tri.len(), "pos": sum(&p.mesh.pos), "nor": sum(&p.mesh.nor), "ao": round(p.ao.iter().sum::<f64>() / p.ao.len() as f64) })
                })
                .collect();
            json!({ "look": look, "middle": round(scene.middle), "radius": round(scene.radius), "floor": round(scene.floor), "foot": round(scene.foot), "pieces": pieces })
        })
        .collect();
    let text = serde_json::to_string(&golden).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests-data/golden.json");
    if std::env::var_os("WRITE_GOLDEN").is_some() {
        std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/tests-data")).unwrap();
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), text, "run once with WRITE_GOLDEN=1 after a change of shapes");
}

#[test]
fn an_agents_picture_is_a_small_jpeg() {
    for i in 0..20 {
        let look = look::random(&format!("agent {i}")).unwrap();
        let jpeg = render::jpeg(&picture(&look, crate::FACE_SIZE), crate::FACE_SIZE, 92);
        assert!(jpeg.starts_with(&[0xff, 0xd8, 0xff, 0xe0]) && jpeg.ends_with(&[0xff, 0xd9]));
        assert!(jpeg.len() <= crate::FACE_BYTES, "{} bytes", jpeg.len());
    }
}

#[test]
fn agents_faces_stay_apart() {
    let mut others: Vec<serde_json::Value> = Vec::new();
    for i in 0..5 {
        let (seed, look) = crate::distinct(&format!("agent {i}"), &others).unwrap();
        assert_eq!(crate::likeness(&look, &others), 0, "{seed}");
        assert_eq!(crate::distinct(&format!("agent {i}"), &others).unwrap().1, look);
        others.push(look);
    }
}

/// Core ends a grant when the Applet is built again or updated: a call in flight opens the folder
/// once more; a folder that stays closed is said with its own code, before anything is written.
#[test]
fn an_ended_folder_grant_is_renewed_once() {
    use rp_applet_guest::testing;
    use std::{cell::RefCell, rc::Rc};
    let seen = Rc::new(RefCell::new(Vec::<String>::new()));
    let (log, opens) = (seen.clone(), RefCell::new(0));
    testing::set_op_handler(move |name, params| {
        log.borrow_mut().push(name.to_owned());
        match name {
            "localFs.openResourceRoot" => {
                *opens.borrow_mut() += 1;
                Ok(json!({ "rootGrantId": format!("grant-{}", opens.borrow()) }))
            }
            _ if params["rootGrantId"] == "grant-1" => Err(("stale_context".into(), "resource root grant is stale".into())),
            _ => Ok(json!(false)),
        }
    });
    let ctx = rp_applet_guest::Ctx { applet_id: "@rightplace/avatar-maker".into(), resource_id: Some("r".into()) };
    assert_eq!(crate::list_avatars(&ctx, json!({ "resourceId": "r" })).unwrap(), json!([]));
    assert_eq!(*seen.borrow(), ["localFs.openResourceRoot", "localFs.resourceRoot.exists", "localFs.openResourceRoot", "localFs.resourceRoot.exists"]);

    testing::set_op_handler(|_, _| Err(("stale_context".into(), "resource root grant is stale".into())));
    let error = crate::list_avatars(&ctx, json!({ "resourceId": "r" })).unwrap_err();
    assert_eq!(error.code.as_deref(), Some("folder_not_open"));
    assert!(error.message.contains("resource root grant is stale"), "{}", error.message);
}

/// Contact sheets to look at: `SHEET=<folder> cargo test --release sheet`.
#[test]
fn sheet() {
    let Some(folder) = std::env::var_os("SHEET") else { return };
    let kit = scene::parts();
    let names = |s: &str| kit[s].as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    let ground = json!({ "style": "plain", "color": "#f2efe9" });
    let mut sheets = vec![("random", (0..40).map(|i| look::random(&format!("agent {i}")).unwrap()).collect::<Vec<_>>())];
    sheets.push(("bodies", names("bodies").iter().map(|n| json!({ "body": { "shape": n }, "background": ground })).collect()));
    sheets.push(("faces", names("eyes").iter().map(|n| json!({ "eyes": { "style": n }, "background": ground })).chain(names("mouths").iter().map(|n| json!({ "mouth": { "style": n }, "background": ground }))).collect()));
    sheets.push(("objects", names("objects").iter().map(|n| json!({ "objects": [{ "part": n }], "view": { "turn": -18 }, "background": ground })).collect()));
    sheets.push(("skins", names("patterns").iter().map(|n| json!({ "body": { "pattern": n, "color2": "#ff9e80" }, "background": ground })).chain(names("finishes").iter().map(|n| json!({ "body": { "finish": n }, "background": ground }))).collect()));
    for (name, looks) in sheets {
        // A square sheet, as large as the most looks need.
        let (cell, across) = (200usize, 8usize);
        let mut all = vec![255u8; (cell * across).pow(2) * 4];
        for (i, look) in looks.iter().enumerate() {
            let rgba = picture(&look::checked(look).unwrap(), cell);
            for y in 0..cell {
                let to = ((i / across * cell + y) * cell * across + i % across * cell) * 4;
                all[to..to + cell * 4].copy_from_slice(&rgba[y * cell * 4..(y + 1) * cell * 4]);
            }
        }
        let file = std::path::Path::new(&folder).join(name);
        std::fs::write(file.with_extension("png"), render::png(&all, cell * across).unwrap()).unwrap();
        std::fs::write(file.with_extension("jpg"), render::jpeg(&all, cell * across, 92)).unwrap();
    }
}
