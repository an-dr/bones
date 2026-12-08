use super::*;

#[test]
fn muting_keeps_the_volume_and_settings_survive_a_save() {
    let mut mixer = Mixer::default();
    mixer.set(BusId::Sfx, 0.4, true);
    mixer.set(BusId::Master, 7.0, false);
    assert_eq!(mixer.gain(BusId::Sfx), 0.0);
    let mut restored = Mixer::default();
    restored.restore(&format!("{}noise 1 false\n", mixer.save()));
    assert_eq!(restored.setting(BusId::Sfx), (0.4, true));
    assert_eq!(restored.setting(BusId::Master), (1.0, false));
}

#[test]
fn the_music_ducks_under_a_voice_or_on_request_and_comes_back() {
    let mut mixer = Mixer::default();
    mixer.set(BusId::Music, 0.8, false);
    mixer.speak(1.0);
    assert_eq!(mixer.gain(BusId::Music), 0.8 * UNDER_VOICE);
    mixer.duck(0.1, 2.0);
    assert!(!mixer.tick(0.5), "nothing changes yet");
    assert_eq!(mixer.gain(BusId::Music), 0.8 * 0.1);
    assert!(!mixer.tick(1.0), "the request still holds it down");
    assert!(mixer.tick(1.0));
    assert_eq!(mixer.gain(BusId::Music), 0.8);
}

#[test]
fn a_far_sound_is_quiet_and_one_to_the_left_pans_left() {
    assert_eq!(spatial((0.0, 0.0), (0.0, 0.0), 100.0), (1.0, 0.0));
    assert_eq!(spatial((0.0, 0.0), (-50.0, 0.0), 100.0), (0.5, -0.5));
    assert_eq!(spatial((0.0, 0.0), (500.0, 0.0), 100.0).0, 0.0);
    assert_eq!(spatial((0.0, 0.0), (1.0, 0.0), 0.0).0, 0.0);
}
