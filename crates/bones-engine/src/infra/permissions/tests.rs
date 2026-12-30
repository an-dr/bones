use super::*;

fn may(permissions: &Permissions, call: Call<'_>) -> bool {
    permissions.check("notes", call).is_ok()
}

#[test]
fn nothing_is_granted_by_default() {
    let none = Permissions::default();
    assert_eq!(none, Permissions::none());
    for call in [
        Call::Publish("gfx/clear"),
        Call::Subscribe("input/key-down"),
        Call::Subscribe("a-module-added-later/thing"),
        Call::Subscribe("*"),
        Call::Send("persistence"),
        Call::Exit,
    ] {
        assert!(!may(&none, call), "{call:?}");
    }
}

#[test]
fn the_tick_and_the_guests_own_topics_need_no_grant() {
    let none = Permissions::none();
    for call in [
        Call::Subscribe("core/tick"),
        Call::Subscribe("notes/*"),
        Call::Subscribe("ui/notes/clicked"),
        Call::Subscribe("os/notes/reply"),
        Call::Publish("notes/changed"),
    ] {
        assert!(may(&none, call), "{call:?}");
    }
    for call in [
        Call::Publish("core/tick"),
        Call::Publish("notes-cache/changed"),
        Call::Subscribe("notes*"),
        Call::Subscribe("ui/other/clicked"),
        Call::Subscribe("os/other/reply"),
        Call::Subscribe("os/*"),
        Call::Publish("os/dialog"),
        Call::Publish("ui/notes/clicked"),
        Call::Publish("os/notes/reply"),
        Call::Subscribe("ui/*"),
    ] {
        assert!(!may(&none, call), "{call:?}");
    }
}

#[test]
fn a_guest_named_like_a_part_of_the_engine_owns_no_topics() {
    let none = Permissions::none();
    for name in ["os", "core", "ui", "gfx", "devtools", "persistence", ""] {
        let topic = format!("{name}/request");
        assert!(none.check(name, Call::Publish(&topic)).is_err(), "{name}");
    }
}

#[test]
fn each_verb_is_granted_on_its_own() {
    let hears = Permissions::none().subscribe(["core/lifecycle"]);
    assert!(may(&hears, Call::Subscribe("core/lifecycle")));
    assert!(!may(&hears, Call::Publish("core/lifecycle")));
    assert!(!may(&hears, Call::Send("core/lifecycle")));
}

#[test]
fn a_prefix_covers_what_lies_under_it_and_nothing_wider() {
    let granted = Permissions::none().subscribe(["gfx/*"]);
    assert!(may(&granted, Call::Subscribe("gfx/*")));
    assert!(may(&granted, Call::Subscribe("gfx/draw-*")));
    assert!(may(&granted, Call::Subscribe("gfx/clear")));
    assert!(!may(&granted, Call::Subscribe("g*")));
    assert!(!may(&granted, Call::Subscribe("*")));
    assert!(!may(&granted, Call::Subscribe("gfxx/clear")));

    let exact = Permissions::none().send(["files"]);
    assert!(may(&exact, Call::Send("files")));
    assert!(!may(&exact, Call::Send("files-cache")));
}

#[test]
fn all_grants_every_call_and_and_joins_two_lists() {
    let all = Permissions::all();
    for call in [
        Call::Publish("os/fetch"),
        Call::Subscribe("*"),
        Call::Send("anything"),
        Call::Exit,
    ] {
        assert!(may(&all, call), "{call:?}");
    }
    let both = Permissions::none()
        .ui()
        .and(Permissions::none().saved_state().exit());
    assert!(may(&both, Call::Publish("ui/spec")));
    assert!(may(&both, Call::Send("persistence")));
    assert!(may(&both, Call::Exit));
}

#[test]
fn a_refusal_names_the_grant_to_add() {
    let refusal = |call| Permissions::none().check("notes", call).unwrap_err();
    for (call, grant) in [
        (Call::Publish("ui/spec"), "add .ui() "),
        (Call::Publish("gfx/clear"), "add .graphics() "),
        (Call::Publish("audio/play-sound"), "add .audio() "),
        (Call::Publish("shop/buy"), "add .publish([\"shop/buy\"]) "),
        (Call::Subscribe("input/key-down"), "add .input() "),
        (
            Call::Subscribe("core/lifecycle"),
            "add .subscribe([\"core/lifecycle\"]) ",
        ),
        (Call::Send("persistence"), "add .saved_state() "),
        (Call::Send("files"), "add .send([\"files\"]) "),
        (Call::Exit, "add .exit() "),
    ] {
        let text = refusal(call);
        assert!(text.contains(grant), "{text}");
        assert!(text.contains("'notes'"), "{text}");
    }
}

#[test]
fn a_refused_short_topic_names_the_guests_own_instead_of_a_grant() {
    for (short, own) in [
        ("ui/clicked", "'ui/notes/clicked'"),
        ("os/reply", "'os/notes/reply'"),
    ] {
        let text = Permissions::none()
            .check("notes", Call::Subscribe(short))
            .unwrap_err();
        assert!(text.contains(own), "{text}");
        assert!(!text.contains("add ."), "{text}");
    }
}
