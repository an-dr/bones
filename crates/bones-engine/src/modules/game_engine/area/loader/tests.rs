use std::path::Path;

use bones_engine_messages::game_area::{Defeated as AreaDefeated, Interacted, Loaded, Unloaded};
use bones_engine_messages::game_behaviours::{Actor, Remove};
use bones_engine_messages::game_core::{EntityOp, EntityOpMessage, LoadTilemap};
use bones_engine_messages::gfx::LoadSprite;
use bones_engine_messages::{DecodeMessage, Message};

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
fn prefab_components_are_merged_with_placement_overrides() {
    let mut w = world();
    let field = FIELD
        .replace("\"box\": {\"sprite\": \"box\",", "\"box\": {\"components\": {\"score\": {\"value\": 3, \"bonus\": 1}}, \"sprite\": \"box\",")
        .replace("\"prefab\": \"box\", \"at\": [100, 100],", "\"prefab\": \"box\", \"at\": [100, 100], \"components\": {\"score\": {\"value\": 7}},");
    write(
        &w._dir.path().join("areas"),
        "field/area.json",
        field.as_bytes(),
    );
    let outs = w.loader.load("field").unwrap();
    let component = ops(&outs)
        .into_iter()
        .find_map(|op| match op {
            EntityOp::SetComponent {
                entity_id: 5000,
                name,
                json,
            } if name == "score" => Some(json),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&component).unwrap(),
        serde_json::json!({"value": 7, "bonus": 1})
    );
}

#[test]
fn invalid_registered_component_rejects_an_area_before_unloading() {
    let mut w = world();
    let components = std::sync::Arc::new(std::sync::RwLock::new(
        crate::modules::game_engine::components::ComponentStore::default(),
    ));
    components
        .write()
        .unwrap()
        .register::<u32>("score")
        .unwrap();
    w.loader.set_components(components);
    w.loader.load("harbour").unwrap();
    let field = FIELD.replace(
        "\"box\": {\"sprite\": \"box\",",
        "\"box\": {\"components\": {\"score\": \"bad\"}, \"sprite\": \"box\",",
    );
    write(
        &w._dir.path().join("areas"),
        "field/area.json",
        field.as_bytes(),
    );
    assert!(w
        .loader
        .load("field")
        .unwrap_err()
        .contains("component `score`"));
    assert_eq!(w.loader.current(), Some("harbour"));
    assert!(w
        .loader
        .check_all()
        .iter()
        .any(|(name, result)| name == "field" && result.is_err()));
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
    assert!(ops(&outs).contains(&EntityOp::ClearTilemap));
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
    assert!(matches!(
        death[0],
        EntityOp::RemoveCollider { entity_id: 5001 }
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

const KEEP: &str = r#"{
    "api": 1, "title": "Keep", "spawn": [0, 0],
    "sprites": {"box": {"image": "box.png"}},
    "sounds": {"squish": "squish.wav", "tune": "tune.ogg"},
    "music": {"sound": "tune", "volume": 0.5},
    "triggers": [
        {"name": "hall", "at": [100, 0], "half": [10, 10]},
        {"name": "door", "at": [300, 0], "half": [10, 10], "load": "field", "once": true}
    ],
    "prefabs": {
        "wall": {"sprite": "box", "collider": [8, 40]},
        "coin": {"sprite": "box", "pickup": {"kind": "coins", "amount": 2, "once": true}},
        "slime": {"sprite": "box", "collider": [8, 8], "body": "kinematic",
                  "sounds": {"hurt": "squish"}, "drops": "coin", "actor": {}},
        "nest": {"sprite": "box", "spawner": {"prefab": "slime", "every": 1, "max": 1}},
        "arrow": {"sprite": "box"}
    },
    "entities": [
        {"prefab": "wall", "at": [50, 50]},
        {"prefab": "coin", "at": [200, 0], "name": "coin"},
        {"prefab": "slime", "at": [0, 100], "name": "slime"},
        {"prefab": "nest", "at": [0, 300], "name": "nest"}
    ]
}"#;

fn keep() -> World {
    let w = world();
    let areas = w.loader.paths().areas.clone();
    write(&areas, "keep/area.json", KEEP.as_bytes());
    write(&areas, "keep/box.png", &png(16, 16));
    write(&areas, "keep/squish.wav", b"RIFF");
    write(&areas, "keep/tune.ogg", b"OggS");
    w
}

fn id_of(w: &World, name: &str) -> u32 {
    w.loader.current.as_ref().unwrap().entities[name].entity_id
}

#[test]
fn sounds_load_music_loops_and_states_play_their_sound() {
    let mut w = keep();
    let outs = w.loader.load("keep").unwrap();
    let t = topics(&outs);
    assert_eq!(t.iter().filter(|t| **t == "audio/load-sound").count(), 2);
    assert!(t.contains(&"audio/play-music"));
    assert!(t.contains(&"game-behaviours/obstacles"));
    let obstacles = outs
        .iter()
        .find(|o| o.topic == "game-behaviours/obstacles")
        .unwrap();
    let obstacles =
        bones_engine_messages::game_behaviours::Obstacles::decode(&obstacles.payload).unwrap();
    assert_eq!(
        obstacles.rects, "[[50.0,50.0,8.0,40.0]]",
        "only the fixed wall"
    );
    let slime = id_of(&w, "slime");
    assert!(topics(&w.loader.state(slime, "hurt")).contains(&"audio/play-sound"));
    assert!(!topics(&w.loader.state(slime, "walk")).contains(&"audio/play-sound"));
    assert!(topics(&w.loader.unload()).contains(&"audio/stop-music"));
}

#[test]
fn triggers_report_entering_and_leaving_and_a_door_loads_once() {
    let mut w = keep();
    w.loader.load("keep").unwrap();
    let entered = w.loader.moved(1, 100.0, 0.0).outs;
    assert_eq!(topics(&entered), vec!["game-area/entered", "game/event"]);
    let event = bones_engine_messages::game::Event::decode(&entered[1].payload).unwrap();
    assert_eq!((event.name, event.entity), ("area.entered", 1));
    assert!(
        w.loader.moved(1, 100.0, 5.0).outs.is_empty(),
        "still inside"
    );
    assert_eq!(
        topics(&w.loader.moved(1, 150.0, 0.0).outs),
        vec!["game-area/exited", "game/event"]
    );
    let door = w.loader.moved(1, 300.0, 0.0);
    assert_eq!(door.load.as_deref(), Some("field"));
    w.loader.moved(1, 400.0, 0.0);
    assert_eq!(
        w.loader.moved(1, 300.0, 0.0).load,
        None,
        "a once trigger is spent"
    );
}

#[test]
fn a_pickup_rewards_and_stays_taken_across_loads_and_sessions() {
    let mut w = keep();
    w.loader.load("keep").unwrap();
    let outs = w.loader.moved(1, 195.0, 0.0).outs;
    let t = topics(&outs);
    assert!(
        t.contains(&"game-area/picked")
            && t.contains(&"game-area/reward")
            && t.contains(&"game-area/flags")
    );
    let reward = outs.iter().find(|o| o.topic == "game-area/reward").unwrap();
    let reward = bones_engine_messages::game_area::Reward::decode(&reward.payload).unwrap();
    assert_eq!((reward.amount, reward.kind), (2, "coins"));
    w.loader.load("keep").unwrap();
    assert!(!w
        .loader
        .current
        .as_ref()
        .unwrap()
        .entities
        .contains_key("coin"));
    assert!(w.loader.take_flags_changed());
    let saved = w.loader.saved_json();
    w.loader.restore_saved(b"{}");
    w.loader.load("keep").unwrap();
    assert!(w
        .loader
        .current
        .as_ref()
        .unwrap()
        .entities
        .contains_key("coin"));
    w.loader.restore_saved(&saved);
    w.loader.load("keep").unwrap();
    assert!(
        !w.loader
            .current
            .as_ref()
            .unwrap()
            .entities
            .contains_key("coin"),
        "restored"
    );
}

#[test]
fn a_defeated_actor_drops_its_prefab_and_spawners_keep_their_count() {
    let mut w = keep();
    w.loader.load("keep").unwrap();
    let slime = id_of(&w, "slime");
    let outs = w.loader.defeated(slime);
    assert!(ops(&outs)
        .iter()
        .any(|op| matches!(op, EntityOp::Spawn { y, .. } if *y == 100.0)));
    assert!(w.loader.tick(0.5).is_empty());
    assert!(ops(&w.loader.tick(0.6))
        .iter()
        .any(|op| matches!(op, EntityOp::Spawn { .. })));
    assert!(w.loader.tick(2.0).is_empty(), "max 1 alive");
}

#[test]
fn flags_are_set_cleared_and_reported() {
    let mut w = keep();
    w.loader.load("keep").unwrap();
    let outs = w.loader.set_flag("paid", "true");
    let flags = bones_engine_messages::game_area::Flags::decode(&outs[0].payload).unwrap();
    assert_eq!((flags.area, flags.flags), ("keep", r#"{"paid":true}"#));
    let outs = w.loader.set_flag("paid", "");
    assert_eq!(
        bones_engine_messages::game_area::Flags::decode(&outs[0].payload)
            .unwrap()
            .flags,
        "{}"
    );
}

#[test]
fn a_projectile_of_a_known_kind_is_shown_and_removed() {
    let mut w = keep();
    w.loader.load("keep").unwrap();
    let outs = w.loader.projectile(7, (0.0, 0.0), (10.0, 0.0), "arrow");
    assert!(ops(&outs)
        .iter()
        .any(|op| matches!(op, EntityOp::SetVelocity { vx, .. } if *vx == 10.0)));
    assert!(ops(&w.loader.projectile_end(7))
        .iter()
        .any(|op| matches!(op, EntityOp::Despawn { .. })));
    assert!(w
        .loader
        .projectile(8, (0.0, 0.0), (1.0, 0.0), "unknown")
        .is_empty());
}

#[test]
fn check_all_reports_each_area() {
    let w = keep();
    let areas = w.loader.paths().areas.clone();
    write(
        &areas,
        "broken/area.json",
        br#"{"api": 1, "title": "B", "spawn": [0, 0], "sprites": {"x": {"image": "missing.png"}}}"#,
    );
    let results = w.loader.check_all();
    let get = |name: &str| {
        results
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| r.clone())
    };
    assert_eq!(get("keep"), Some(Ok(())));
    assert!(get("broken").unwrap().unwrap_err().contains("missing.png"));
    assert!(
        results.iter().any(|(n, r)| n.is_empty() && r.is_err()),
        "future fails to parse"
    );
}

#[test]
fn the_stamp_changes_when_an_area_file_changes() {
    let mut w = keep();
    w.loader.load("keep").unwrap();
    let before = w.loader.stamp().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    let areas = w.loader.paths().areas.clone();
    write(&areas, "keep/notes.txt", b"x");
    assert!(w.loader.stamp().unwrap() > before);
}

#[test]
fn attached_children_spawn_follow_and_leave_with_their_parent() {
    let mut w = world();
    let areas = w.loader.paths().areas.clone();
    write(
        &areas,
        "court/area.json",
        br#"{"api": 1, "title": "Court", "spawn": [0, 0],
            "prefabs": {
                "slime": {"collider": [8, 8], "actor": {"health": 2}},
                "slime_king": {"extends": "slime", "actor": {"health": 9},
                               "children": [{"prefab": "crown", "offset": [0, -12]}]},
                "crown": {}
            },
            "entities": [{"prefab": "slime_king", "at": [100, 100], "name": "king"}]}"#,
    );
    let outs = w.loader.load("court").unwrap();
    let sent = ops(&outs);
    let spawned: Vec<_> = sent
        .iter()
        .filter_map(|op| match op {
            EntityOp::Spawn {
                entity_id, x, y, ..
            } => Some((*entity_id, *x, *y)),
            _ => None,
        })
        .collect();
    assert_eq!(spawned.len(), 2);
    assert_eq!((spawned[1].1, spawned[1].2), (100.0, 88.0));
    assert!(sent.iter().any(|op| matches!(
        op,
        EntityOp::SetComponent { entity_id, name, .. }
            if *entity_id == spawned[1].0 && name == "parent"
    )));
    let removed = ops(&w.loader.despawn_named("king"));
    let despawned: Vec<_> = removed
        .iter()
        .filter_map(|op| match op {
            EntityOp::Despawn { entity_id } => Some(*entity_id),
            _ => None,
        })
        .collect();
    assert_eq!(despawned, vec![spawned[1].0, spawned[0].0]);
}

#[test]
fn an_area_with_hearing_places_its_sounds_and_a_region_confines_the_camera() {
    let mut w = keep();
    let areas = w.loader.paths().areas.clone();
    let near = KEEP
        .replace(r#""title": "Keep","#, r#""title": "Keep", "hearing": 300,"#)
        .replace(r#""name": "hall","#, r#""name": "hall", "confine": true,"#);
    write(&areas, "keep/area.json", near.as_bytes());
    w.loader.load("keep").unwrap();
    let slime = id_of(&w, "slime");
    assert!(topics(&w.loader.state(slime, "hurt")).contains(&"audio/play-at"));
    assert!(topics(&w.loader.named_sound("squish", slime)).contains(&"audio/play-at"));
    assert!(topics(&w.loader.named_sound("squish", 0)).contains(&"audio/play-sound"));
    let bounds = |outs: &[Out]| {
        outs.iter()
            .filter_map(|o| EntityOpMessage::decode(&o.payload).ok())
            .find_map(|message| match message.0 {
                EntityOp::SetCameraBounds { min_x, max_x, .. } => Some((min_x, max_x)),
                _ => None,
            })
    };
    assert_eq!(
        bounds(&w.loader.moved(1, 100.0, 0.0).outs),
        Some((90.0, 110.0))
    );
    assert_eq!(
        bounds(&w.loader.moved(1, 150.0, 0.0).outs),
        Some((0.0, 0.0))
    );
}

#[test]
fn a_slot_keeps_the_area_the_flags_and_marked_components_across_sessions() {
    let mut w = keep();
    let areas = w.loader.paths().areas.clone();
    let marked = KEEP.replace(
        r#""wall": {"sprite": "box", "collider": [8, 40]},"#,
        r#""wall": {"sprite": "box", "collider": [8, 40], "save": ["stock"], "components": {"stock": 3}},"#,
    );
    write(&areas, "keep/area.json", marked.as_bytes());
    let store = crate::modules::game_engine::components::ComponentService::default();
    w.loader.set_components(store.clone());
    assert!(w.loader.save_slot(1, "").is_err(), "nothing is loaded");
    w.loader.load("keep").unwrap();
    let wall = id_of(&w, "wall-0");
    store
        .write()
        .unwrap()
        .set(wall, "stock", serde_json::json!(1))
        .unwrap();
    w.loader.moved(1, 40.0, 7.0);
    w.loader.set_flag("paid", "true");
    w.loader.save_slot(1, "coins").unwrap();
    w.loader.clear_flags();
    let saved = w.loader.saved_json();
    w.loader.restore_saved(b"{}");
    assert!(w.loader.load_slot(1).is_err(), "gone");
    w.loader.restore_saved(&saved);
    let outs = w.loader.load_slot(1).unwrap();
    let loaded = outs
        .iter()
        .find(|o| o.topic == "game-area/slot-loaded")
        .unwrap();
    let loaded = bones_engine_messages::game_area::SlotLoaded::decode(&loaded.payload).unwrap();
    assert_eq!((loaded.x, loaded.y, loaded.data), (40.0, 7.0, "coins"));
    let wall = id_of(&w, "wall-0");
    let restored = outs
        .iter()
        .filter_map(|o| EntityOpMessage::decode(&o.payload).ok())
        .filter_map(|message| match message.0 {
            EntityOp::SetComponent {
                entity_id,
                name,
                json,
            } if entity_id == wall && name == "stock" => Some(json),
            _ => None,
        })
        .next_back();
    assert_eq!(restored.as_deref(), Some("1"), "over the prefab's 3");
    assert!(w.loader.flag("keep", "paid"));
    assert!(!w.loader.clear_slot(1).is_empty());
    assert!(w.loader.clear_slot(1).is_empty());
}
