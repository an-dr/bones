use std::path::Path;

use bones_messages::area::{Defeated as AreaDefeated, Interacted, Loaded, Unloaded};
use bones_messages::game_core::{EntityOp, EntityOpMessage, LoadTilemap};
use bones_messages::gameplay::{Actor, Remove};
use bones_messages::gfx::LoadSprite;
use bones_messages::{DecodeMessage, Message};

use super::*;

/// A `w` x `h` opaque PNG.
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![255; (w * h * 4) as usize])
        .unwrap();
    writer.finish().unwrap();
    out
}

const FIELD: &str = r#"{
    "api": 1, "title": "Field", "order": 2, "spawn": [10, 20],
    "camera": {"smoothing": 5},
    "map": {"tmx": "field.tmx", "tilesets": {"grass": {"image": "assets:grass.png"}}},
    "sprites": {
        "box": {"image": "box.png"},
        "slime": {"image": "strip.png", "frames": 4, "fps": 8},
        "slime_death": {"image": "strip.png", "frames": 4, "fps": 8, "loop": false}
    },
    "prefabs": {
        "box": {"sprite": "box", "collider": [20, 28], "body": "frictionless",
                "actor": {"rewards": {"coins": 1}, "half": [20, 28]}},
        "slime": {"sprite": "slime", "draw": [96, 96], "collider": [27, 21], "body": "frictionless",
                  "states": {"death": "slime_death"}, "actor": {"health": 2, "death": 0.8}},
        "wall": {"collider": [16, 16]},
        "sign": {"sprite": "box", "interact": true}
    },
    "entities": [
        {"prefab": "box", "at": [100, 100], "actor": {"rewards": {"coins": 3}}},
        {"prefab": "slime", "at": [200, 100], "name": "boss"},
        {"prefab": "wall", "at": [0, 0], "collider": [400, 8]},
        {"prefab": "sign", "at": [50, 50], "name": "sign"}
    ]
}"#;

struct World {
    _dir: tempfile::TempDir,
    loader: Loader,
}

fn write(dir: &Path, path: &str, bytes: &[u8]) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
}

fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let areas = dir.path().join("areas");
    let assets = dir.path().join("assets");
    write(&areas, "field/area.json", FIELD.as_bytes());
    write(&areas, "field/field.tmx", b"<map/>");
    write(&areas, "field/box.png", &png(64, 64));
    write(&areas, "field/strip.png", &png(256, 64));
    write(&areas, "field/init.lua", b"function init() end");
    write(&assets, "grass.png", &png(8, 8));
    write(
        &areas,
        "harbour/area.json",
        br#"{"api": 1, "title": "Harbour", "order": 1, "spawn": [0, 0]}"#,
    );
    write(
        &areas,
        "future/area.json",
        br#"{"api": 2, "title": "Future", "spawn": [0, 0]}"#,
    );
    let mut loader = Loader::new(
        Paths {
            areas,
            assets: Some(assets),
        },
        1000,
        5000,
    );
    loader.follow(1);
    World { _dir: dir, loader }
}

fn ops(outs: &[Out]) -> Vec<EntityOp> {
    outs.iter()
        .filter(|out| out.topic == EntityOpMessage::TOPIC)
        .map(|out| EntityOpMessage::decode(&out.payload).unwrap().0)
        .collect()
}

fn topics(outs: &[Out]) -> Vec<&'static str> {
    outs.iter().map(|out| out.topic).collect()
}

#[test]
fn loading_publishes_sprites_the_map_entities_actors_the_camera_then_loaded() {
    let mut w = world();
    let outs = w.loader.load("field").unwrap();
    let sprites: Vec<u32> = outs
        .iter()
        .filter(|out| out.topic == LoadSprite::TOPIC)
        .map(|out| LoadSprite::decode(&out.payload).unwrap().id)
        .collect();
    assert_eq!(
        sprites,
        vec![1000, 1001, 1002, 1003],
        "the pixel, then by name"
    );
    let map = outs
        .iter()
        .find(|out| out.topic == LoadTilemap::TOPIC)
        .unwrap();
    let map = LoadTilemap::decode(&map.payload).unwrap();
    assert_eq!(map.tmx_bytes, b"<map/>");
    assert_eq!(map.tileset_images[0].name, "grass");

    let spawns: Vec<(u32, f32, u32)> = ops(&outs)
        .into_iter()
        .filter_map(|op| match op {
            EntityOp::Spawn {
                entity_id,
                collider_half_w,
                sprite,
                ..
            } => Some((entity_id, collider_half_w, sprite.unwrap().sprite_id)),
            _ => None,
        })
        .collect();
    assert_eq!(
        spawns,
        vec![
            (5000, 20.0, 1001),
            (5001, 27.0, 1002),
            (5002, 400.0, 1000),
            (5003, 0.0, 1001)
        ]
    );
    let slime_draw = ops(&outs).into_iter().find_map(|op| match op {
        EntityOp::SetSprite {
            entity_id: 5001,
            presentation,
        } => Some(presentation),
        _ => None,
    });
    let slime_draw = slime_draw.unwrap();
    assert_eq!((slime_draw.draw_w, slime_draw.draw_h), (96, 96));
    assert_eq!(slime_draw.sprite.frame_w, 64);
    assert!(slime_draw.looping);

    let actors: Vec<(u32, serde_json::Value)> = outs
        .iter()
        .filter(|out| out.topic == Actor::TOPIC)
        .map(|out| {
            let actor = Actor::decode(&out.payload).unwrap();
            (actor.entity_id, serde_json::from_str(actor.config).unwrap())
        })
        .collect();
    assert_eq!(actors[0].0, 5000);
    assert_eq!(actors[0].1["rewards"]["coins"], 3, "the placement wins");
    assert_eq!(
        actors[0].1["half"][0], 20.0,
        "the prefab's other fields stay"
    );
    assert!(ops(&outs).contains(&EntityOp::SetCameraSmoothing {
        responsiveness: 5.0
    }));
    let last = outs.last().unwrap();
    assert_eq!(last.topic, Loaded::TOPIC);
    let loaded = Loaded::decode(&last.payload).unwrap();
    assert_eq!(
        (loaded.spawn_x, loaded.spawn_y, loaded.area),
        (10.0, 20.0, "field")
    );
    assert!(w.loader.has_script("field"));
    assert!(!w.loader.has_script("harbour"));
}

#[test]
fn loading_another_area_first_removes_the_current_one() {
    let mut w = world();
    w.loader.load("field").unwrap();
    let outs = w.loader.load("harbour").unwrap();
    let removed: Vec<u32> = outs
        .iter()
        .filter(|out| out.topic == Remove::TOPIC)
        .map(|out| Remove::decode(&out.payload).unwrap().entity_id)
        .collect();
    assert_eq!(removed, vec![5001, 5000, 5003, 5002], "by name");
    let unloaded = outs
        .iter()
        .find(|out| out.topic == Unloaded::TOPIC)
        .unwrap();
    assert_eq!(Unloaded::decode(&unloaded.payload).unwrap().area, "field");
    assert!(
        !topics(&outs).contains(&LoadSprite::TOPIC) || {
            // The transparent pixel is loaded once.
            outs.iter()
                .filter(|out| out.topic == LoadSprite::TOPIC)
                .all(|out| LoadSprite::decode(&out.payload).unwrap().id != 1000)
        }
    );
    assert_eq!(w.loader.current(), Some("harbour"));
}

#[test]
fn a_bad_area_is_refused_and_leaves_the_current_one_loaded() {
    let mut w = world();
    w.loader.load("field").unwrap();
    assert!(w.loader.load("future").unwrap_err().contains("area API 2"));
    assert!(w.loader.load("missing").is_err());
    assert!(w.loader.load("../field").is_err());
    assert_eq!(w.loader.current(), Some("field"));
    assert!(w.loader.resolve("field", "../secret").is_err());
    assert!(w.loader.resolve("field", "assets:../secret").is_err());
    assert!(w.loader.resolve("field", "/etc/passwd").is_err());
}

#[test]
fn the_list_holds_every_area_that_parses_in_order() {
    let w = world();
    let (areas, errors) = w.loader.list();
    let names: Vec<&str> = areas.iter().map(|area| area.name.as_str()).collect();
    assert_eq!(names, vec!["harbour", "field"]);
    assert_eq!(errors.len(), 1, "{errors:?}");
}

#[test]
fn gameplay_states_change_the_sprite_death_drops_the_collider_and_gone_removes() {
    let mut w = world();
    w.loader.load("field").unwrap();
    w.loader.moved(5001, 210.0, 105.0);
    let walk = ops(&w.loader.state(5001, "walk"));
    assert!(matches!(
        walk[..],
        [EntityOp::SetSprite {
            entity_id: 5001,
            ..
        }]
    ));
    let death = ops(&w.loader.state(5001, "death"));
    assert!(matches!(death[0], EntityOp::Despawn { entity_id: 5001 }));
    assert!(matches!(
        death[1],
        EntityOp::Spawn {
            entity_id: 5001,
            x: 210.0,
            collider_half_w: 0.0,
            ..
        }
    ));
    let defeated = w.loader.defeated(5001);
    let defeated = AreaDefeated::decode(&defeated[0].payload).unwrap();
    assert_eq!((defeated.name, defeated.prefab), ("boss", "slime"));
    let gone = w.loader.state(5001, "gone");
    assert_eq!(topics(&gone), vec![Remove::TOPIC, EntityOpMessage::TOPIC]);
    assert!(w.loader.state(5001, "walk").is_empty());
}

#[test]
fn scripts_spawn_and_despawn_named_prefabs() {
    let mut w = world();
    assert!(w.loader.spawn_named("x", "box", (0.0, 0.0)).is_err());
    w.loader.load("field").unwrap();
    let outs = w.loader.spawn_named("chest", "box", (5.0, 6.0)).unwrap();
    assert!(matches!(
        ops(&outs)[0],
        EntityOp::Spawn {
            entity_id: 5004,
            x: 5.0,
            ..
        }
    ));
    assert!(w.loader.spawn_named("chest", "box", (0.0, 0.0)).is_err());
    assert!(w.loader.spawn_named("y", "dragon", (0.0, 0.0)).is_err());
    assert_eq!(w.loader.despawn_named("chest").len(), 2);
    assert!(w.loader.despawn_named("chest").is_empty());
}

#[test]
fn interacting_names_the_nearest_interactable_entity_in_reach() {
    let mut w = world();
    w.loader.load("field").unwrap();
    let outs = w.loader.interact((60.0, 50.0), 20.0);
    assert_eq!(Interacted::decode(&outs[0].payload).unwrap().name, "sign");
    assert!(w.loader.interact((60.0, 50.0), 5.0).is_empty());
    assert!(
        w.loader.interact((100.0, 100.0), 5.0).is_empty(),
        "a box is not interactable"
    );
}

#[test]
fn sibling_paths_keep_the_document_folder_and_prefix() {
    assert_eq!(
        sibling("assets:packs/p/pack.json", "upstream/a.png"),
        "assets:packs/p/upstream/a.png"
    );
    assert_eq!(sibling("assets:pack.json", "a.png"), "assets:a.png");
    assert_eq!(sibling("sheet.json", "a.png"), "a.png");
}
