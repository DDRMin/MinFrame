use super::*;

#[test]
fn start_screen_centers_content_and_keeps_controls_above_the_open_target() {
    let mut ui = Ui::new(Appearance::fresh(), Policy::default());
    for (w, h, chrome, full) in [
        (626., 380., 1, false),
        (264., 190., 2, false),
        (800., 520., 0, false),
        (1920., 1080., 1, true),
    ] {
        ui.a.set(Key::Chrome, chrome);
        ui.set_fullscreen(full);
        ui.hover = Some(Action::Open);
        ui.layout(w, h);
        let top = if chrome != 0 && !full {
            CAPTION_HEIGHT
        } else {
            0.
        };
        let panel = &ui.frame.panels[0];
        assert!(panel.nodes.iter().all(|n| !matches!(n.face, Face::Pill(_))));
        assert!(!ui.frame.panels.iter().any(|p| p.kind == Kind::Tip));
        let brand = panel
            .nodes
            .iter()
            .find(|n| n.face == Face::Brand)
            .unwrap()
            .rect;
        let prompt = panel
            .nodes
            .iter()
            .find(|n| n.label == "Click or Drop to open media")
            .unwrap()
            .rect;
        assert_eq!(brand.y + prompt.y + prompt.h, h + top);
        for r in [brand, prompt] {
            assert_eq!(r.x + r.w * 0.5, w * 0.5);
            assert_eq!(ui.frame.hit((w * 0.5, r.y + 1.)), Some(Action::Open));
        }
        assert_eq!(ui.frame.hit((2., h - 2.)), Some(Action::Open));
        assert_eq!(
            ui.frame.hit((w - 22., top + 20.)),
            Some(Button::Settings.into())
        );
        if top > 0. {
            assert_eq!(ui.frame.hit((40., 10.)), None);
            assert_eq!(ui.frame.hit((w - 12., 10.)), Some(Action::Close));
        }
        assert_eq!(
            ui.frame.focusables().next().unwrap().action,
            Some(Action::Open)
        );
    }
}

#[test]
fn loading_is_cancellable_and_does_not_reopen_the_picker() {
    let mut ui = Ui::new(Appearance::fresh(), Policy::default());
    ui.stage = Stage::Loading;
    for (w, h) in [(264., 190.), (626., 380.)] {
        ui.layout(w, h);
        assert!(ui.frame.node(Action::Open).is_none());
        let cancel = ui.frame.node(Action::Stop).unwrap().rect;
        assert!(cancel.y + cancel.h <= h);
        assert_eq!(ui.frame.hit((w * 0.5, cancel.y + 1.)), Some(Action::Stop));
    }
    for stage in [Stage::Error, Stage::Ended] {
        ui.stage = stage;
        ui.layout(626., 380.);
        assert!(ui.frame.node(Action::Replay).is_some());
        assert_eq!(ui.frame.node(Action::Open).unwrap().face, Face::Pill(false));
    }
}

fn player() -> Ui {
    let mut u = Ui::new(Appearance::default(), Policy::default());
    u.stage = Stage::Playing;
    u.details.duration = 180.;
    u
}
#[test]
fn versioning_and_presets() {
    let mut a = Appearance::decode("version=0\nbuttons=['play','volume']").unwrap();
    assert_eq!(a.version, 1);
    assert_eq!(a.buttons.len(), Button::ALL.len());
    a.toggle(Button::Previous);
    a.step(Key::Theme, -1);
    assert_eq!(a.get(Key::Theme), 3);
    assert_eq!(Appearance::decode(&a.encode().unwrap()).unwrap(), a);
    for bad in [
        "",
        "not toml",
        "version=2",
        "custom=16777216",
        "buttons=['play','play']",
        "script='run'",
        "[choices]\nscale=48",
        "[choices]\nmaterial=-1",
    ] {
        assert!(Appearance::decode(bad).is_err(), "{bad}");
    }
}
#[test]
fn material_and_motion_precedence() {
    let mut u = player();
    u.a.set(Key::Material, 1);
    u.a.set(Key::Menu, 1);
    assert_eq!(u.policy.material(&u.a, true), Material::Frosted);
    assert_eq!(u.policy.material(&u.a, false), Material::Liquid);
    u.policy.battery = true;
    assert_eq!(u.policy.material(&u.a, false), Material::Translucent);
    assert!(u.policy.duration(&u.a, 200) < 100);
    u.policy.reduce = true;
    assert_eq!(u.policy.material(&u.a, false), Material::Solid);
    u.policy = Policy {
        no_blur: true,
        ..Default::default()
    };
    assert_eq!(u.policy.material(&u.a, false), Material::Translucent);
    u.a.set(Key::Motion, 3);
    assert_eq!(u.policy.duration(&u.a, 200), 0);
    assert_eq!(u.a.get(Key::Material), 1);
}
#[test]
fn theme_tokens() {
    let mut u = player();
    u.a.set(Key::Theme, 2);
    assert_eq!(Palette::new(&u.a, u.policy).bg, 0);
    u.a.set(Key::Theme, 3);
    u.a.set(Key::Accent, 1);
    u.policy.light = true;
    u.policy.accent = Some(0x4422aa);
    let light = Palette::new(&u.a, u.policy);
    assert_eq!(light.accent, 0x4422aa);
    u.policy.light = false;
    assert_ne!(light.bg, Palette::new(&u.a, u.policy).bg);
}
#[test]
fn responsive_transport_no_overlap() {
    let mut u = player();
    for dpi in [96, 120, 144, 168, 192] {
        for width in [300, 475, 800, 1096, 1280, 2560] {
            for layout in 0..Key::Layout.items().len() {
                for sz in 0..5 {
                    u.a.set(Key::Layout, layout);
                    u.a.set(Key::Size, sz);
                    let (w, h, _) = viewport((width, 540), dpi, &u.a, false);
                    u.layout(w, h);
                    let nodes: Vec<_> = u.frame.focusables().collect();
                    assert!(u.frame.node(Button::Play.into()).is_some());
                    assert!(u.frame.node(Button::More.into()).is_some());
                    for (i, n) in nodes.iter().enumerate() {
                        let r = n.rect;
                        assert!(
                            r.x >= 0.
                                && r.y >= 0.
                                && r.x + r.w <= w + 0.01
                                && r.y + r.h <= h + 0.01
                        );
                        assert_eq!(u.frame.hit((r.x + r.w / 2., r.y + r.h / 2.)), n.action);
                        for other in &nodes[..i] {
                            let q = other.rect;
                            assert!(
                                r.x + r.w <= q.x + 0.01
                                    || q.x + q.w <= r.x + 0.01
                                    || r.y + r.h <= q.y + 0.01
                                    || q.y + q.h <= r.y + 0.01,
                                "{r:?} {q:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    u.layout(f32::NAN, 90.);
    assert!(u.frame.panels.is_empty());
}
#[test]
fn popup_edges_keyboard_and_dismissal() {
    let mut u = player();
    u.layout(380., 212.);
    u.focus = Some(Button::More.into());
    u.open(Menu::Settings, Rect::new(379., 211., 12., 12.), true);
    u.layout(380., 212.);
    let popup = u.frame.panels.last().unwrap().bounds;
    assert!(popup.x + popup.w <= 380. && popup.y + popup.h <= 212.);
    assert!(u.pinned());
    u.navigate(false);
    assert_eq!(
        u.focus,
        Some(Action::Menu(Menu::Category(Page::Appearance)))
    );
    u.scroll(1000);
    u.layout(380., 212.);
    assert!(u.frame.node(Action::Reset(None)).is_some());
    u.dismiss();
    assert_eq!(u.focus, Some(Button::More.into()));
}
#[test]
fn hiding_deactivates_glass_and_drag_keeps_controls() {
    let mut u = player();
    u.layout(1024., 512.);
    assert_eq!(u.frame.panels[0].material, Material::Frosted);
    u.visible = false;
    u.pressed = Some(Action::Seek);
    u.layout(1024., 512.);
    assert!(u.controls());
    u.pressed = None;
    u.layout(1024., 512.);
    assert!(u.frame.panels.is_empty());
    u.stage = Stage::Paused;
    u.layout(1024., 512.);
    assert!(u.controls());
    u.a.set(Key::Visibility, 3);
    u.layout(1024., 512.);
    assert!(!u.controls());
    u.open(Menu::Audio, Rect::default(), false);
    u.layout(1024., 512.);
    let play = Action::Button(Button::Play);
    let r = u.frame.node(play).unwrap().rect;
    let point = (r.x + r.w / 2., r.y + r.h / 2.);
    u.dismiss();
    u.pressed = u.frame.hit(point);
    u.layout(1024., 512.);
    assert_eq!(u.frame.hit(point), Some(play));
    u.pressed = None;
    u.layout(1024., 512.);
    assert!(!u.controls());
}
#[test]
fn fullscreen_hover_spans_the_width_from_transport_top_to_bottom_edge() {
    for layout in 0..Key::Layout.items().len() {
        let mut u = player();
        u.a = Appearance::fresh();
        u.a.set(Key::Layout, layout);
        u.a.set(Key::Paused, 0);
        u.set_fullscreen(true);
        for (width, height) in [(1920., 1080.), (620., 340.), (300., 220.)] {
            u.pointer = (-1., -1.);
            u.layout(width, height);
            assert!(u.frame.panels.is_empty());
            u.stage = Stage::Paused;
            u.layout(width, height);
            let r = u.frame.panels[0].bounds;
            u.stage = Stage::Playing;
            u.layout(width, height);
            assert!(u.frame.panels.is_empty());
            u.pointer = (width / 2., r.y - 0.1);
            let inside = (width / 2., r.y);
            assert!(u.crosses_transport(inside));
            u.pointer = inside;
            u.layout(width, height);
            assert_eq!(u.frame.panels[0].bounds, r);
            for point in [(0., r.y), (0., height - 0.1), (width - 0.1, height - 0.1)] {
                u.pointer = point;
                u.layout(width, height);
                assert!(u.controls());
                assert_eq!(u.frame.panels[0].bounds, r);
                if !r.contains(point) {
                    assert!(!u.frame.contains(point));
                    assert_eq!(u.frame.hit(point), None);
                }
            }
            u.pointer = (width, r.y);
            assert!(!u.controls());
            u.pressed = Some(Action::Seek);
            assert!(u.controls());
            u.pressed = None;
            u.open(Menu::Audio, r, false);
            assert!(u.controls());
            u.dismiss();
            assert!(!u.controls());
        }
        u.set_fullscreen(false);
        assert!(u.controls());
    }
}

#[test]
fn fullscreen_subtitles_restore_manual_position_without_drift() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.set_fullscreen(true);
    u.adjust_subtitle_position(-3);
    for h in [720., 1080., 720.] {
        u.stage = Stage::Paused;
        u.layout(1280., h);
        let bar = u.frame.panels[0].bounds;
        let limit = u.subtitle_position(h);
        assert!(f32::from(limit) * h / 100. <= bar.y - 10.);
        u.adjust_subtitle_position(-1);
        assert_eq!(u.subtitle_position(h), limit);
        u.stage = Stage::Playing;
        u.layout(1280., h);
        assert_eq!(u.subtitle_position(h), 96);
        u.adjust_subtitle_position(1);
    }
    u.stage = Stage::Paused;
    u.layout(1280., 720.);
    u.adjust_subtitle_position(-50);
    assert_eq!(u.subtitle_position(720.), 47);
    u.adjust_subtitle_position(0);
    assert!(u.subtitle_position(720.) < 100);
    u.set_fullscreen(false);
    u.layout(1280., 720.);
    assert!(u.subtitle_position(720.) < 100);
    u.stage = Stage::Playing;
    u.visible = false;
    u.layout(1280., 720.);
    assert_eq!(u.subtitle_position(720.), 100);
}

#[test]
fn shared_bar_preference_survives_mode_changes_and_clears_windowed_subtitles() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.a.switch(Key::Visibility);
    u.a = Appearance::decode(&u.a.encode().unwrap()).unwrap();
    assert_eq!(u.a.value(Key::Visibility), "Always show");
    u.adjust_subtitle_position(-2);
    for full in [false, true, false] {
        u.set_fullscreen(full);
        u.visible = false;
        for (w, h) in [(1280., 720.), (620., 340.), (300., 220.)] {
            u.layout(w, h);
            let bar = u
                .frame
                .panels
                .iter()
                .find(|p| p.kind == Kind::Transport)
                .unwrap();
            let baseline = f32::from(u.subtitle_position(h)) * h / 100.;
            assert!(baseline <= bar.bounds.y - 10.);
        }
    }
    u.a.switch(Key::Visibility);
    assert_eq!(u.a.value(Key::Visibility), "Auto-hide");
    u.layout(620., 340.);
    assert!(!u.controls());
    assert_eq!(u.subtitle_position(340.), 98);
}

#[test]
fn caption_tracks_native_state_and_resets_to_first_run_choices() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.title = "A very long filename with several dots.1080p.mkv".into();
    for maximized in [false, true, false] {
        u.maximized = maximized;
        u.layout(626., 380.);
        let node = u.frame.node(Action::Maximize).unwrap();
        assert_eq!(node.label, if maximized { "Restore" } else { "Maximize" });
        assert_eq!(
            u.frame
                .hit((626. - CAPTION_BUTTON * 1.5, CAPTION_HEIGHT / 2.)),
            Some(Action::Maximize)
        );
        let bar = u
            .frame
            .panels
            .iter()
            .find(|p| p.kind == Kind::Title)
            .unwrap();
        assert!(
            bar.nodes
                .iter()
                .any(|n| n.label.ends_with("1080p") && n.rect.w >= 350.)
        );
    }
    for k in [Key::Layout, Key::Chrome, Key::Material] {
        u.a.set(k, 0);
        u.a.reset(k.page());
        assert_eq!(u.a.get(k), Appearance::fresh().get(k));
    }
}

#[test]
fn ordering_and_reset() {
    let mut u = player();
    u.a.shift(Button::Play, -1);
    u.a.toggle(Button::Next);
    u.layout(1200., 640.);
    assert!(u.frame.node(Button::Next.into()).is_none());
    assert!(
        u.frame.node(Button::Play.into()).unwrap().rect.x
            < u.frame.node(Button::Back.into()).unwrap().rect.x
    );
    u.a.reset(Page::Buttons);
    assert_eq!(u.a.buttons, Button::ALL);
    assert!(u.a.hidden.is_empty());
}
#[test]
fn preview_is_not_confirmed_time() {
    let mut u = player();
    u.preview = Some(0.5);
    u.details.position = 2.;
    u.layout(900., 540.);
    assert_eq!(u.details.position, 2.);
    assert!(matches!(
        u.frame.node(Action::Seek).unwrap().face,
        Face::Slider(0.5, _, _)
    ));
    assert_eq!(time(3605., 0), "1:00:05")
}

#[test]
fn released_seek_survives_stale_samples_and_a_cancelled_second_drag() {
    let mut u = player();
    for layout in 0..Key::Layout.items().len() {
        u.a.set(Key::Layout, layout);
        u.details.seek_target = Some(135.);
        u.details.position = 8.;
        u.preview = Some(0.25);
        assert_eq!(u.timeline(), (45., 0.25));
        u.preview = None;
        for position in [8., 8.2, 0.] {
            u.details.position = position;
            u.layout(960., 540.);
            assert_eq!(u.timeline(), (135., 0.75));
            assert!(matches!(
                u.frame.node(Action::Seek).unwrap().face,
                Face::Slider(0.75, ..)
            ));
        }
        u.details.seek_target = None;
        u.details.position = 135.04;
        assert_eq!(u.timeline().0, 135.04);
    }
}

#[test]
fn elapsed_motion_and_immediate_completion() {
    assert_eq!(ease(0., 0), 1.);
    assert_eq!(ease(0., 100), 0.);
    assert_eq!(ease(50., 100), 0.875);
    assert_eq!(ease(201., 100), 1.);
}

#[test]
fn high_contrast_overrides_custom_progress_and_accent() {
    let mut u = player();
    u.a.set(Key::Progress, 1);
    u.a.set(Key::Accent, 2);
    u.policy.contrast = true;
    u.policy.system_colors = Some([0x110022, 0xeeeeee, 0x00ff00, 0]);
    let c = Palette::new(&u.a, u.policy);
    assert_eq!(
        (c.bg, c.text, c.accent, c.ink),
        (0x110022, 0xeeeeee, 0x00ff00, 0)
    );
    assert_eq!(c.seek, c.text);
    assert_eq!(c.volume, c.text);
    assert_eq!(u.policy.material(&u.a, true), Material::Solid);
    assert_eq!(u.policy.duration(&u.a, 185), 0);
}

#[test]
fn wide_metadata_chapters_and_transport() {
    let mut u = player();
    u.a = Appearance::fresh();
    assert!(u.a.wide());
    assert!(!Appearance::decode("version=1").unwrap().wide());
    u.title = "A.long.video.file.name.with.many.details.10bit.mkv".into();
    u.details.video.width = 1920;
    u.details.video.height = 960;
    u.details.video.codec = "hevc".into();
    u.details.video.depth = Some(10);
    u.details.video.fps = Some(23.976);
    u.details.chapters = vec![
        (0., "Start".into()),
        (30., "Golden Hour".into()),
        (90., "Dusk".into()),
    ];
    u.details.position = 45.;
    u.layout(1920., 720.);
    let p = u
        .frame
        .panels
        .iter()
        .find(|p| p.kind == Kind::Transport)
        .unwrap();
    assert_eq!(p.bounds, Rect::new(20., 586., 1880., 116.));
    for label in [
        "Golden Hour",
        "960p",
        "HEVC  ·  10-bit  ·  23.976 FPS",
        "Seek back 5 seconds",
    ] {
        assert!(p.nodes.iter().any(|n| n.label == label), "{label}");
    }
    let play = u.frame.node(Button::Play.into()).unwrap().rect;
    assert_eq!(play.x + play.w / 2., 960.);
    assert_eq!((play.w, play.h), (42., 42.));
    assert_eq!(u.frame.hit((960., play.y - 1.)), Some(Action::Seek));
    assert_eq!(u.frame.hit((960., play.y + 1.)), Some(Button::Play.into()));
    for button in [Button::Back, Button::Forward] {
        let r = u.frame.node(button.into()).unwrap().rect;
        assert_eq!((r.w, r.h), (34., 34.));
    }
    for b in [
        Button::Subtitles,
        Button::Audio,
        Button::Playlist,
        Button::More,
        Button::Fullscreen,
    ] {
        assert!(u.frame.node(b.into()).unwrap().rect.x > play.x);
    }
    u.preview = Some(0.5);
    u.bindings.step(0, 30).unwrap();
    u.a.set(Key::Width, 3);
    u.a.toggle(Button::Audio);
    u.layout(1920., 720.);
    let p = u
        .frame
        .panels
        .iter()
        .find(|p| p.kind == Kind::Transport)
        .unwrap();
    assert_eq!(p.bounds.w, 780.);
    assert!(
        p.nodes
            .iter()
            .any(|n| matches!(n.face, Face::Chapter) && n.label == "Dusk")
    );
    assert!(u.frame.node(Button::Audio.into()).is_none());
    assert_eq!(
        u.frame.node(Button::Forward.into()).unwrap().label,
        "Seek forward 30 seconds"
    );
}

#[test]
fn liquid_fit_and_picker_alignment() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.a.set(Key::Layout, 0);
    u.title = "An example file.mkv".into();
    for width in [264., 480., 546., 600., 626., 780., 912., 1100., 1680.] {
        for size in 0..5 {
            for gap in 0..5 {
                u.a.set(Key::Size, size);
                u.a.set(Key::Gap, gap);
                u.layout(width, 395.);
                let nodes: Vec<_> = u.frame.focusables().collect();
                for (i, n) in nodes.iter().enumerate() {
                    let r = n.rect;
                    assert_eq!(u.frame.hit((r.x + r.w / 2., r.y + r.h / 2.)), n.action);
                    for peer in &nodes[..i] {
                        let q = peer.rect;
                        assert!(
                            r.x + r.w <= q.x + 0.01
                                || q.x + q.w <= r.x + 0.01
                                || r.y + r.h <= q.y + 0.01
                                || q.y + q.h <= r.y + 0.01,
                            "{width} {size} {gap} {n:?} {peer:?}"
                        )
                    }
                }
            }
        }
    }
    u.a = Appearance::fresh();
    u.a.set(Key::Layout, 0);
    u.layout(1672., 464.);
    let audio = u.frame.node(Button::Audio.into()).unwrap().rect;
    let bar = u
        .frame
        .panels
        .iter()
        .find(|p| p.kind == Kind::Transport)
        .unwrap()
        .bounds;
    assert_eq!(u.frame.node(Button::Play.into()).unwrap().rect.w, 54.);
    u.details.audio = vec![(1, "English".into(), true); 4];
    u.open(Menu::Audio, Rect::default(), false);
    u.layout(1672., 464.);
    let pop = u.frame.panels.last().unwrap().bounds;
    assert!(pop.x < audio.x && pop.x + pop.w > audio.x && pop.y + pop.h < bar.y);
}

#[test]
fn track_pickers_have_no_header_action_and_scroll_from_the_first_track() {
    for menu in [Menu::Subtitles, Menu::Audio] {
        let mut u = player();
        let tracks: Vec<_> = (0..15).map(|i| (i, format!("Track {i}"), i == 0)).collect();
        u.details.audio = tracks.clone();
        u.details.subtitles = tracks;
        u.open(menu, Rect::default(), true);
        u.layout(390., 190.);
        let first = if menu == Menu::Subtitles {
            usize::MAX
        } else {
            0
        };
        assert_eq!(u.focus, Some(Action::Item(first)));
        assert!(u.frame.node(Action::CloseMenu).is_none());
        assert!(u.frame.node(Action::Item(0)).unwrap().selected);
        for reverse in [false, true] {
            for _ in 0..10 {
                u.navigate(reverse);
                u.layout(390., 190.);
                assert!(u.frame.node(u.focus.unwrap()).is_some());
            }
            if !reverse {
                assert!(u.popup.as_ref().unwrap().scroll > 0)
            }
        }
        assert_eq!(u.focus, Some(Action::Item(first)));
    }
}

#[test]
fn picker_width_accounts_for_heading_footer_and_each_label() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.details.audio = vec![(1, "AAC".into(), true)];
    u.details.subtitles = vec![(1, "Off".into(), false)];
    u.files = vec!["Short".into(), "Long".into()];
    let mut measure = |label: &str, _: f32| {
        Some(match label {
            "Audio output…" => 105.5,
            "Subtitles" => 92.,
            "Long" => 291.4,
            _ => 50.,
        })
    };
    for (menu, expected) in [
        (Menu::Audio, 186.),
        (Menu::Subtitles, 172.),
        (Menu::Playlist, 372.),
    ] {
        u.open(menu, Rect::default(), false);
        u.layout_with_text(900., 480., &mut measure);
        let bounds = u.frame.panels.last().unwrap().bounds;
        assert_eq!(bounds.w, expected);
        u.layout_with_text(900., 480., &mut |_, _| {
            panic!("remeasured unchanged picker")
        });
        assert_eq!(u.frame.panels.last().unwrap().bounds, bounds);
        u.dismiss();
    }
    u.open(Menu::Playlist, Rect::default(), false);
    u.layout_with_text(264., 480., &mut measure);
    let bounds = u.frame.panels.last().unwrap().bounds;
    assert_eq!((bounds.x, bounds.w), (12., 240.));
    u.layout_with_text(900., 480., &mut measure);
    assert_eq!(u.frame.panels.last().unwrap().bounds.w, 372.);
}

#[test]
fn playlist_width_grows_for_new_pages_and_resets_on_reopen() {
    let mut u = player();
    u.files = vec!["short".into(); 30];
    u.files[29] = "long".into();
    let mut measure = |label: &str, _: f32| Some(if label == "long" { 1200. } else { 52. });
    u.open(Menu::Playlist, Rect::default(), false);
    for (delta, width) in [(0, 160.), (30, 560.), (-30, 560.)] {
        u.scroll(delta);
        u.layout_with_text(1100., 520., &mut measure);
        assert_eq!(u.frame.panels.last().unwrap().bounds.w, width);
    }
    u.dismiss();
    u.open(Menu::Playlist, Rect::default(), false);
    u.layout_with_text(1100., 520., &mut measure);
    assert_eq!(u.frame.panels.last().unwrap().bounds.w, 160.);
}

#[test]
fn playlist_opens_on_current_episode() {
    let mut u = player();
    u.files = (1..=24).map(|n| format!("Lesson {n}.mp4")).collect();
    u.current = 17;
    u.open(Menu::Playlist, Rect::default(), false);
    u.layout(480., 260.);
    let item = u.frame.node(Action::Item(17)).unwrap();
    assert!(item.selected);
    assert_eq!(item.label, "Lesson 18.mp4");
    u.scroll(100);
    u.layout(480., 260.);
    assert_eq!(
        u.frame.node(Action::Item(23)).unwrap().label,
        "Lesson 24.mp4"
    );
    assert!(u.frame.node(Action::Item(17)).is_none());
}

#[test]
fn playlist_uses_the_transport_picker_and_scrolls_above_the_bar() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.files = (1..=40).map(|i| format!("Series - {i}.mkv")).collect();
    u.current = 25;
    u.open(Menu::Playlist, Rect::default(), true);
    u.layout(900., 385.);
    let bar = u
        .frame
        .panels
        .iter()
        .find(|p| p.kind == Kind::Transport)
        .unwrap();
    let picker = u.frame.panels.last().unwrap();
    let anchor = u.frame.node(Button::Playlist.into()).unwrap().rect;
    assert_eq!(u.popup.as_ref().unwrap().anchor, anchor);
    assert!(picker.bounds.y + picker.bounds.h < bar.bounds.y);
    assert!(picker.bounds.x < anchor.x && picker.bounds.x + picker.bounds.w > anchor.x);
    assert!(u.frame.node(Action::CloseMenu).is_none());
    let item = u.frame.node(Action::Item(25)).unwrap();
    assert!(item.selected && matches!(item.face, Face::Track));
    u.navigate(true);
    u.layout(900., 385.);
    assert_eq!(u.focus, Some(Action::Item(24)));
    assert_eq!(
        u.frame.node(Action::Item(24)).unwrap().label,
        "Series - 25.mkv"
    );
}

#[test]
fn desktop_appearance_hits_and_slider_round_trips() {
    let mut u = player();
    u.a = Appearance::fresh();
    u.open(Menu::Category(Page::Appearance), Rect::default(), true);
    for (w, h) in [(1060., 458.), (1672., 464.), (1230., 810.)] {
        u.layout(w, h);
        assert!(u.dashboard());
        for n in u.frame.focusables() {
            let r = n.rect;
            assert!(r.x >= 0. && r.y >= 0. && r.x + r.w <= w + 0.01 && r.y + r.h <= h + 0.01);
            assert_eq!(u.frame.hit((r.x + r.w / 2., r.y + r.h / 2.)), n.action);
        }
    }
    for k in [
        Key::Opacity,
        Key::Sigma,
        Key::Radius,
        Key::Timeout,
        Key::Pace,
    ] {
        let mut previous = 0.;
        for i in 0..=100 {
            u.a.adjust(k, i as f32 / 100.);
            let value = u.a.number(k);
            assert!(value >= previous);
            previous = value;
            u.a.adjust(k, u.a.level(k));
            assert_eq!(u.a.number(k), value);
        }
    }
    u.layout(490., 290.);
    assert!(!u.dashboard());
    assert!(u.frame.node(Action::Choice(Key::Theme)).is_some());
}
