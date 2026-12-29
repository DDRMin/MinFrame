use super::*;
fn chord(key: &str) -> Chord {
    Chord::parse(key).unwrap()
}
fn def(id: &str) -> &'static Definition {
    ACTIONS.iter().find(|d| d.id == id).unwrap()
}
#[test]
fn catalogue_is_unique_and_factory_routes_are_complete() {
    let keys = Shortcuts::default();
    for d in ACTIONS {
        assert_eq!(definition(d.action).unwrap().id, d.id);
        assert!(CATEGORIES.contains(&d.category));
        assert_eq!(keys.keys(d).join(" "), d.defaults, "{}", d.id);
        for raw in d.defaults.split_whitespace() {
            assert_eq!(
                keys.route(chord(raw), Context::Playback, false, true),
                Some(d.action)
            );
        }
    }
    for (raw, action) in [
        ("Space", Button::Play.into()),
        ("Ctrl+Right", Action::Op(Op::Seek(1, true))),
        ("Shift+Left", Action::Op(Op::Seek(2, false))),
        ("Ctrl+Alt+Right", Action::Op(Op::Seek(3, true))),
        ("F", Action::Op(Op::Frame(true))),
        ("Enter", Button::Fullscreen.into()),
        ("Shift+Slash", Action::Op(Op::Delay(false, 0))),
        ("Ctrl+Comma", Action::Op(Op::Delay(true, -10))),
        ("F5", Action::Menu(Menu::Settings)),
        ("F4", Action::Stop),
        ("Backspace", Action::Op(Op::Start)),
    ] {
        assert_eq!(keys.owner(chord(raw)).unwrap().action, action)
    }
    assert_eq!(&keys.profile.steps[..4], &[5, 30, 60, 300]);
    for key in ["R", "I", "F11"] {
        assert!(keys.owner(chord(key)).is_none())
    }
}
#[test]
fn canonical_modifiers_and_reserved_keys() {
    assert_eq!(chord(" shift + CTRL + p ").to_string(), "Ctrl+Shift+P");
    assert_ne!(chord("Enter"), chord("NumEnter"));
    for bad in [
        "",
        "ctrl",
        "Shift+Shift+A",
        "F25",
        "Alt+Tab",
        "Ctrl+Alt+Delete",
        "Alt+F4",
        "Win+L",
        "F9",
        "Shift+F9",
        "Bar+M",
        "Bar+LeftClick",
        "exec",
    ] {
        assert!(Chord::parse(bad).is_err(), "{bad}");
    }
}
#[test]
fn focus_and_repeat_isolation() {
    let mut s = Shortcuts::default();
    for c in [
        Context::Menu,
        Context::Text,
        Context::Recording,
        Context::Slider,
        Context::Idle,
    ] {
        assert!(s.route(chord("M"), c, false, true).is_none());
    }
    assert_eq!(
        s.route(chord("F3"), Context::Idle, false, false),
        Some(Action::Open)
    );
    assert!(
        s.route(chord("Ctrl+Y"), Context::Idle, false, false)
            .is_none()
    );
    assert!(
        s.route(chord("Space"), Context::Playback, true, true)
            .is_none()
    );
    assert_eq!(
        s.route(chord("Right"), Context::Playback, true, true),
        Some(Button::Forward.into())
    );
    s.toggle_repeat().unwrap();
    assert!(
        s.route(chord("Right"), Context::Playback, true, true)
            .is_none()
    );
}
#[test]
fn conflicts_are_transactional_and_independent_mouse_targets_coexist() {
    let mut s = Shortcuts::default();
    let mute = def("audio.toggle_mute");
    let play = def("playback.toggle_pause");
    let old = s.encode().unwrap();
    assert!(
        s.change(mute, Some(0), Some(chord("Space")), Resolution::Check)
            .is_err()
    );
    assert!(
        s.change(mute, None, Some(chord("Space")), Resolution::Swap)
            .is_err()
    );
    assert_eq!(s.encode().unwrap(), old);
    s.change(mute, Some(0), Some(chord("Space")), Resolution::Swap)
        .unwrap();
    assert_eq!(s.owner(chord("M")).unwrap().id, play.id);
    assert!(s.reset(|d| d.id == mute.id).is_err());
    s.change(play, None, Some(chord("Space")), Resolution::Replace)
        .unwrap();
    assert!(s.keys(mute).is_empty());
    s.change(mute, None, Some(chord("Bar+WheelUp")), Resolution::Replace)
        .unwrap();
    assert_eq!(
        s.owner(chord("WheelUp")).unwrap().id,
        "audio.volume_increase"
    );
    s.restore().unwrap();
    assert_eq!(s.keys(mute), ["M"]);
}
#[test]
fn labels_follow_edits_and_removals_across_restarts() {
    let mut u = Ui::new(Appearance::fresh(), Policy::default());
    let d = def("window.toggle_fullscreen");
    let change = |s: &mut Shortcuts, k| {
        s.change(d, None, Some(chord(k)), Resolution::Check)
            .unwrap()
    };
    change(&mut u.bindings, "F11");
    change(&mut u.bindings, "F11");
    assert_eq!(u.bindings.keys(d).len(), 4);
    for _ in 0..3 {
        u.bindings
            .change(d, Some(0), None, Resolution::Check)
            .unwrap()
    }
    let label = |u: &Ui| {
        u.menu_rows(Menu::More)
            .1
            .into_iter()
            .find(|r| r.2 == Some(d.action))
            .unwrap()
            .1
    };
    assert_eq!(label(&u), "F11");
    u.stage = Stage::Playing;
    u.hover = Some(d.action);
    u.layout(1080., 600.);
    assert!(
        u.frame
            .panels
            .iter()
            .any(|p| p.kind == Kind::Tip && p.nodes.iter().any(|n| n.label.contains("F11")))
    );
    u.bindings
        .change(d, Some(0), None, Resolution::Check)
        .unwrap();
    u.bindings = Shortcuts::decode(&u.bindings.encode().unwrap()).unwrap();
    assert!(label(&u).is_empty());
    u.bindings.reset(|d| d.category == "Window").unwrap();
    assert_eq!(label(&u), "Enter / Alt+Enter");
}
#[test]
fn migration_preserves_explicit_old_choices_only() {
    let a = Appearance::decode("version=1\n[choices]\nplay-key=1\nfull-key=2\nseek=4\nwheel=1")
        .unwrap();
    let s = Shortcuts::migrate(&a);
    assert_eq!(s.profile.steps[0], 30);
    assert_eq!(
        s.owner(chord("X")).unwrap().action,
        Button::Fullscreen.into()
    );
    assert_eq!(s.owner(chord("K")).unwrap().action, Button::Play.into());
    assert_eq!(
        s.owner(chord("WheelUp")).unwrap().action,
        Button::Forward.into()
    );
    assert_eq!(Shortcuts::migrate(&Appearance::fresh()).active(), FACTORY);
}
#[test]
fn presets_round_trip_and_future_mappings_yield_to_custom_keys() {
    let mut s = Shortcuts::default();
    let d = def("audio.toggle_mute");
    s.step(0, 9).unwrap();
    s.save_as("Test").unwrap();
    s.select(FACTORY).unwrap();
    assert_eq!(s.profile.steps[0], 5);
    s.select(CUSTOM).unwrap();
    assert_eq!(s.profile.steps[0], 9);
    let mut p = s.profile.clone();
    p.bindings.remove("application.open_file");
    *p.list(d) = vec!["F3".into()];
    s.import("Added", &toml::to_string(&p).unwrap()).unwrap();
    assert_eq!(s.owner(chord("F3")).unwrap().id, d.id);
    assert_eq!(s.label(Action::Open), "Ctrl+O");
    let mut loaded = Shortcuts::decode(&s.encode().unwrap()).unwrap();
    assert_eq!(loaded.export().unwrap(), s.export().unwrap());
    loaded.select("Test").unwrap();
    assert_eq!(loaded.keys(d), ["M"]);
}
#[test]
fn reject_unknown_actions_versions_and_broken_imports() {
    let mut s = Shortcuts::default();
    let old = s.encode().unwrap();
    let src = s.export().unwrap();
    for text in [
        "".to_owned(),
        src.replace("version = 1", "version = 2"),
        src.replace("audio.toggle_mute", "run.shell"),
        src.replace("Space", "M"),
        src.replace("Space", "Win+L"),
        "a".repeat(65537),
    ] {
        assert!(s.import("Wrong", &text).is_err());
        assert_eq!(s.encode().unwrap(), old)
    }
    assert!(s.step(0, 0).is_err());
    assert!(Shortcuts::decode("version=999").is_err());
}
#[test]
fn repeat_range_and_time_entry() {
    use SectionChange::*;
    let a = Section::default()
        .changed(Set(false), Some(2.), 12.)
        .unwrap();
    assert!(a.changed(Set(true), Some(1.), 12.).is_err());
    let ab = a.changed(Set(true), Some(6.), 12.).unwrap();
    assert_eq!(
        ab.changed(Move(3, 1), None, 12.).unwrap().active(),
        Some((2.1, 6.1))
    );
    assert!(ab.changed(Toggle, None, 12.).unwrap().active().is_none());
    assert_eq!(timestamp("1:02:03.5").unwrap(), 3723.5);
    for bad in ["NaN", "inf", "-1", "1:60", "2:", "1:2:3:4"] {
        assert!(timestamp(bad).is_err())
    }
}
