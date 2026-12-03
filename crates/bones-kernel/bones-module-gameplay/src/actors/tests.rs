use super::*;

const PLAYER: u32 = 1;
const SLIME: u32 = 200;

fn slime() -> ActorConfig {
    ActorConfig::parse(
        r#"{
            "health": 2, "rewards": {"experience": 1}, "half": [27, 21],
            "hurt": 0.4, "death": 0.8,
            "chase": {"speed": 72, "awareness": 360, "stop": 0},
            "melee": {"range": 62, "hit_range": 72, "duration": 0.8, "impact": 0.55, "cooldown": 0.7}
        }"#,
    )
    .unwrap()
}

fn field(player: (f32, f32), slime_at: (f32, f32)) -> Actors {
    let mut actors = Actors::new();
    actors.declare(SLIME, slime());
    actors.set_target(PLAYER);
    actors.update_position(PLAYER, player.0, player.1);
    actors.update_position(SLIME, slime_at.0, slime_at.1);
    actors
}

fn swing(sequence: u32, origin: (f32, f32), direction: Direction) -> Swing {
    Swing {
        sequence,
        origin,
        direction,
        reach: 56.0,
        half_width: 24.0,
        damage: 1,
    }
}

fn velocity(events: &[Event], id: u32) -> Option<(f32, f32)> {
    events.iter().rev().find_map(|event| match *event {
        Event::Velocity { entity_id, vx, vy } if entity_id == id => Some((vx, vy)),
        _ => None,
    })
}

fn states(events: &[Event]) -> Vec<&'static str> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::State { state, .. } => Some(*state),
            _ => None,
        })
        .collect()
}

fn damage(events: &[Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, Event::Damage { target: PLAYER, .. }))
}

#[test]
fn a_chaser_walks_toward_a_target_in_awareness_and_ignores_one_beyond() {
    let mut near = field((300.0, 0.0), (0.0, 0.0));
    let events = near.tick(0.016);
    assert_eq!(velocity(&events, SLIME), Some((72.0, 0.0)));
    assert_eq!(states(&events), vec!["walk"]);

    let mut far = field((400.0, 0.0), (0.0, 0.0));
    assert_eq!(velocity(&far.tick(0.016), SLIME), Some((0.0, 0.0)));
}

#[test]
fn an_attack_lands_at_its_impact_point_only_while_the_target_is_close() {
    let mut actors = field((50.0, 0.0), (0.0, 0.0));
    let events = actors.tick(0.0);
    assert_eq!(states(&events), vec!["attack"]);
    // Impact at 55% of 0.8 s = 0.44 s.
    assert!(!damage(&actors.tick(0.40)));
    assert!(damage(&actors.tick(0.05)));
    assert!(!damage(&actors.tick(0.05)), "an attack lands once");

    let mut escaped = field((50.0, 0.0), (0.0, 0.0));
    escaped.tick(0.0);
    escaped.update_position(PLAYER, 200.0, 0.0);
    assert!(!damage(&escaped.tick(0.5)));
}

#[test]
fn a_hit_during_the_wind_up_cancels_the_impact_and_starts_the_cooldown() {
    let mut actors = field((50.0, 0.0), (0.0, 0.0));
    actors.tick(0.0);
    let events = actors.attack(swing(1, (50.0, 0.0), Direction::Left));
    assert_eq!(states(&events), vec!["hurt"]);
    // Hurt lasts 0.4 s: it ends inside this tick, with no impact.
    let events = actors.tick(0.5);
    assert!(!damage(&events));
    assert_eq!(states(&events), vec!["idle"]);
    // The 0.7 s cooldown started at the hit, so no new attack yet.
    assert!(states(&actors.tick(0.1)).is_empty());
    assert_eq!(states(&actors.tick(0.2)), vec!["attack"]);
}

#[test]
fn the_last_hit_defeats_with_rewards_then_death_plays_out_to_gone() {
    let mut actors = field((50.0, 0.0), (0.0, 0.0));
    actors.attack(swing(1, (50.0, 0.0), Direction::Left));
    let events = actors.attack(swing(2, (50.0, 0.0), Direction::Left));
    assert!(events.contains(&Event::Defeated {
        entity_id: SLIME,
        at: (0.0, 0.0),
        rewards: r#"{"experience":1}"#.into(),
    }));
    assert_eq!(states(&events), vec!["death"]);
    actors.update_position(SLIME, 9.0, 9.0);
    assert!(states(&actors.tick(0.5)).is_empty());
    assert_eq!(states(&actors.tick(0.4)), vec!["gone"]);
    assert!(actors.tick(1.0).is_empty());
    assert!(actors
        .attack(swing(3, (50.0, 0.0), Direction::Left))
        .is_empty());
}

#[test]
fn a_still_actor_with_no_death_time_is_gone_at_once_and_never_sets_velocity() {
    let mut actors = Actors::new();
    actors.declare(
        7,
        ActorConfig::parse(r#"{"rewards": {"coins": 2}, "half": [20, 28]}"#).unwrap(),
    );
    actors.update_position(7, 0.0, 40.0);
    assert!(actors.tick(0.1).is_empty(), "a box stays pushable");
    let events = actors.attack(swing(1, (0.0, 0.0), Direction::Down));
    assert_eq!(states(&events), vec!["death", "gone"]);
    assert!(events.iter().any(|event| matches!(
        event,
        Event::Defeated { rewards, .. } if rewards == r#"{"coins":2}"#
    )));
    assert_eq!(velocity(&events, 7), None);
}

#[test]
fn pausing_stops_moving_actors_and_a_repeated_swing_strikes_once() {
    let mut actors = field((300.0, 0.0), (0.0, 0.0));
    actors.set_paused(true);
    assert_eq!(velocity(&actors.tick(0.1), SLIME), Some((0.0, 0.0)));
    actors.set_paused(false);
    actors.update_position(PLAYER, 50.0, 0.0);
    assert!(!actors
        .attack(swing(4, (50.0, 0.0), Direction::Left))
        .is_empty());
    assert!(actors
        .attack(swing(4, (50.0, 0.0), Direction::Left))
        .is_empty());
}

#[test]
fn a_swing_takes_the_nearest_box_in_its_lane_and_ties_go_to_the_lower_id() {
    let target = |entity_id, x, y| Target {
        entity_id,
        at: (x, y),
        half: [10.0, 10.0],
    };
    let right = swing(1, (0.0, 0.0), Direction::Right);
    let picked = select_target(right, [target(3, 40.0, 0.0), target(2, 20.0, 0.0)]);
    assert_eq!(picked.map(|t| t.entity_id), Some(2));
    let tie = select_target(right, [target(9, 20.0, 5.0), target(4, 20.0, -5.0)]);
    assert_eq!(tie.map(|t| t.entity_id), Some(4));
    assert_eq!(select_target(right, [target(5, -30.0, 0.0)]), None);
    assert_eq!(select_target(right, [target(5, 20.0, 60.0)]), None);
    let up = swing(1, (0.0, 0.0), Direction::Up);
    assert_eq!(
        select_target(up, [target(6, 0.0, -50.0)]).map(|t| t.entity_id),
        Some(6)
    );
}

#[test]
fn unusable_configurations_are_refused() {
    assert!(ActorConfig::parse(r#"{"health": 0}"#).is_err());
    assert!(ActorConfig::parse(r#"{"hurt": -1}"#).is_err());
    assert!(ActorConfig::parse(r#"{"speed": 3}"#).is_err());
    assert!(ActorConfig::parse(
        r#"{"melee": {"range": 1, "hit_range": 1, "duration": 1, "impact": 2}}"#
    )
    .is_err());
    assert_eq!(ActorConfig::parse("{}").unwrap().health, 1);
}
