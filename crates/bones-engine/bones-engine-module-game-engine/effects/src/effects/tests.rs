use super::*;

fn burst(count: u8) -> Particles {
    Particles {
        x: 10.0,
        y: 20.0,
        count,
        speed: 100.0,
        life: 0.5,
        size: 4.0,
        r: 255,
        g: 255,
        b: 0,
        a: 200,
    }
}

#[test]
fn a_fade_eases_to_its_opacity_and_holds() {
    let mut effects = EffectsState::default();
    assert!(effects.rects().is_empty());
    effects.fade(&Fade {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
        duration: 1.0,
    });
    effects.tick(0.5);
    let rects = effects.rects();
    assert_eq!(rects.len(), 1);
    assert!(rects[0].screen);
    assert_eq!(rects[0].color.3, 128);
    effects.tick(2.0);
    assert_eq!(effects.rects()[0].color.3, 255);
    effects.fade(&Fade {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
        duration: 0.0,
    });
    assert!(effects.rects().is_empty());
}

#[test]
fn particles_fly_outward_fade_and_expire() {
    let mut effects = EffectsState::default();
    effects.burst(&burst(4));
    effects.tick(0.25);
    let rects = effects.rects();
    assert_eq!(rects.len(), 4);
    assert!(rects.iter().all(|rect| !rect.screen && rect.color.3 == 100));
    assert!(rects.iter().any(|rect| rect.x > 10.0));
    assert!(rects.iter().any(|rect| rect.x < 6.0));
    effects.tick(0.3);
    assert!(effects.rects().is_empty());
}

#[test]
fn bursts_are_capped_and_bad_numbers_are_ignored() {
    let mut effects = EffectsState::default();
    for _ in 0..3 {
        effects.burst(&burst(255));
    }
    assert_eq!(effects.rects().len(), MAX_PARTICLES);
    let mut bad = burst(4);
    bad.speed = f32::NAN;
    let mut fresh = EffectsState::default();
    fresh.burst(&bad);
    assert!(fresh.rects().is_empty());
}
