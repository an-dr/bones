use super::*;

fn names(engine: GameEngine) -> Vec<String> {
    engine
        .into_modules()
        .iter()
        .map(|module| module.name().to_owned())
        .collect()
}

#[test]
fn the_simulation_alone_is_one_module() {
    assert_eq!(names(GameEngine::new()), ["game-core"]);
}

#[cfg(all(feature = "game-area", feature = "game-ui"))]
#[test]
fn parts_register_after_what_they_act_on_and_screens_last() {
    let engine = GameEngine::new().ui().areas(area::Areas::new("areas"));
    assert_eq!(
        names(engine),
        ["game-core", "game-behaviours", "game-area", "game-ui"]
    );
}

#[cfg(feature = "game-behaviours")]
#[test]
fn asking_for_gameplay_twice_registers_it_once() {
    let engine = GameEngine::new().behaviours().behaviours();
    assert_eq!(names(engine), ["game-core", "game-behaviours"]);
}
