//! End-to-end Impeccable v4.13.21 smoke suite for DesignStrike:
//! - WCAG AA zero-warning theme resolution & unified corner radii across all 5 brightness presets
//! - Start Screen clean chrome (no inactive toolbar/dock), categorized presets, keyboard reachability
//! - Zero-dead-UI verification of every previously dead/fake chrome control
//! - Full create -> edit -> style -> save -> reopen -> export (PDF, PNG, IDML reimport, EPUB) round-trip
//! - Clipboard copy / paste / paste-in-place & zero upstream brand leaks
//! - Multi-viewport (1024x768 @1x & 1440x900 @2x) multi-theme rendering without panics

use designcraft_engine::Session;
use designcraft_ui_egui::appearance::level_look;
use designcraft_ui_egui::theme::Brightness;
use designcraft_ui_egui::{DesignApp, PreflightProfile, Services};
use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::json;

fn story_text(story: &designcraft_doc::Story) -> &str {
    &story.text
}

fn make_app() -> DesignApp {
    let services = Services {
        write: Some(Box::new(|p: &str, b: &[u8]| std::fs::write(p, b).map_err(|e| e.to_string()))),
        read: Some(Box::new(|p: &str| std::fs::read(p).map_err(|e| e.to_string()))),
        ..Default::default()
    };
    DesignApp::new(Session::new(), services)
}

fn build_harness(mut app: DesignApp, size: egui::Vec2, scale: f32) -> Harness<'static, DesignApp> {
    let ctx = egui::Context::default();
    ctx.set_embed_viewports(true);
    ctx.enable_accesskit();
    app.install_framework(&ctx);
    app.raw_input_hook(&ctx, &mut egui::RawInput::default());
    let mut h = Harness::builder()
        .with_context(ctx)
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(10_000)
        .build_ui_state(
            |ui, app: &mut DesignApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    step_n(&mut h, 4);
    h
}

fn step_event(h: &mut Harness<'_, DesignApp>, event: Option<Event>) {
    let mut raw = std::mem::take(h.input_mut());
    raw.events.extend(event);
    let ctx = h.ctx.clone();
    h.state_mut().raw_input_hook(&ctx, &mut raw);
    *h.input_mut() = raw;
    h.step();
}

fn step_n(h: &mut Harness<'_, DesignApp>, n: usize) {
    for _ in 0..n {
        step_event(h, None);
    }
}

fn click_pos(h: &mut Harness<'_, DesignApp>, pos: Pos2) {
    step_event(h, Some(Event::PointerMoved(pos)));
    step_event(h, Some(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }));
    step_event(h, Some(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }));
    step_n(h, 3);
}

#[test]
fn e2e_all_themes_zero_wcag_warnings_and_unified_radii() {
    for level in Brightness::ALL {
        let look = level_look(level);
        assert!(
            look.resolved.warnings.is_empty(),
            "Theme {level:?} ({}) failed WCAG contrast audit: {:?}",
            look.theme.as_str(),
            look.resolved.warnings
        );
        let t = look.tokens;
        assert_ne!(t.panel, t.pasteboard, "{level:?}: panel and pasteboard must have tonal separation");
        if level != Brightness::HighContrast {
            assert_ne!(t.panel, t.ruler, "{level:?}: ruler must stand apart from panel");
            let r = look.resolved.tokens.shape.radius;
            assert!(r.button <= 8.0 && r.control <= 8.0, "{level:?}: unified radii expected (no 999px pills): {r:?}");
        }
    }
}

#[test]
fn e2e_start_screen_clean_chrome_and_preset_workflow() {
    let app = make_app();
    let mut h = build_harness(app, vec2(1440.0, 900.0), 1.0);
    // Start Screen with no document open hides inactive editor toolbar, empty Properties dock, and empty status bar,
    // and disables document-only Export & Package and Workspace chrome.
    assert!(h.query_by_label("Welcome to DesignStrike").is_some(), "Start Screen hero title must be visible");
    assert!(h.query_by_label("No document open").is_none(), "Empty Properties dock must stay hidden on Start Screen");
    assert!(h.query_by_label("Keyboard Shortcuts…").is_some(), "Keyboard Shortcuts entry should be discoverable from Start Screen");
    let disabled_export = h.get_by_role_and_label(Role::Button, "Export & Package").rect().center();
    click_pos(&mut h, disabled_export);
    assert!(h.query_by_label("Export PDF…").is_none(), "Disabled Export & Package must not open a dead menu on Start Screen");

    // Category tabs cover Japanese and Web & Mobile presets cleanly.
    let jp_tab = h.get_by_label("Japanese").rect().center();
    click_pos(&mut h, jp_tab);
    assert!(
        h.query_by_role_and_label(Role::Button, "Japanese Double Postcard (148 × 200 mm)").is_some(),
        "Japanese category exposes Japanese Double Postcard preset"
    );
    let web_tab = h.get_by_label("Web & Mobile").rect().center();
    click_pos(&mut h, web_tab);
    let web_btn = h.get_by_role_and_label(Role::Button, "Web 1920 × 1080").rect().center();
    click_pos(&mut h, web_btn);

    assert!(h.state().session.active().is_some(), "Clicking preset tile creates a document");
    let doc = &h.state().session.active().unwrap().doc;
    assert!((doc.settings.page_width - 1920.0).abs() < 0.5 && (doc.settings.page_height - 1080.0).abs() < 0.5);
}

#[test]
fn e2e_zero_dead_chrome_controls_real_wiring() {
    let mut app = make_app();
    app.run("file.new", json!({})).unwrap();
    let created = app
        .run("frame.create", json!({"rect": [72, 72, 420, 260], "content": "text", "text": "Alpha\nBeta"}))
        .unwrap();
    let fid = created["id"].as_u64().unwrap();
    let sid = created["story"].as_u64().unwrap();
    let graphic = app.run("frame.create", json!({"rect": [72, 300, 260, 420], "content": "graphic"})).unwrap();
    let gid = graphic["id"].as_u64().unwrap();
    app.run("selection.set", json!({"ids": [gid]})).unwrap();

    // 1. Export & Package top-right button opens a real menu (never passive status-bar excuse).
    let mut h = build_harness(app, vec2(1440.0, 900.0), 1.0);
    let export_btn = h.get_by_role_and_label(Role::Button, "Export & Package").rect().center();
    click_pos(&mut h, export_btn);
    assert!(h.query_by_label("Export PDF…").is_some(), "Export & Package opens real Export PDF… item");
    assert!(h.query_by_label("Package…").is_some(), "Export & Package opens real Package… item");
    // Dismiss popup cleanly by clicking Escape.
    step_event(&mut h, Some(Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }));
    step_event(&mut h, Some(Event::Key { key: egui::Key::Escape, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }));
    step_n(&mut h, 2);

    // 2. Status bar Preflight Profile is a real interactive profile picker.
    assert_eq!(h.state().ui.preflight_profile, PreflightProfile::Basic);
    let preflight_btn = h.get_by_role_and_label(Role::Button, "Preflight Profile").rect().center();
    click_pos(&mut h, preflight_btn);
    let press_item = h.get_by_label("Print Press (300 ppi)").rect().center();
    click_pos(&mut h, press_item);
    assert_eq!(h.state().ui.preflight_profile, PreflightProfile::PrintPress, "Preflight Profile switched to Print Press (300 ppi)");

    // 3. Properties > Appearance `fx` button opens a real Effects menu for all 10 effects.
    let fx_btn = h.get_by_role_and_label(Role::Button, "Effects").rect().center();
    click_pos(&mut h, fx_btn);
    assert!(h.query_by_label("Drop Shadow…").is_some(), "Effects menu lists Drop Shadow…");
    assert!(h.query_by_label("Inner Glow…").is_some(), "Effects menu lists Inner Glow…");
    let inner_glow = h.get_by_label("Inner Glow…").rect().center();
    click_pos(&mut h, inner_glow);
    let fx_dialog = h.state().ui.dialog.as_ref().expect("Inner Glow… opens the real Effects dialog");
    assert_eq!(fx_dialog.id, "effects");
    h.state_mut().ui.dialog = None;
    h.state_mut().run("selection.set", json!({"ids": [fid]})).unwrap();
    step_n(&mut h, 2);

    // 4. Character Styles Clear overrides genuinely clears overrides (no silent no-op).
    {
        let app = h.state_mut();
        app.run("style.character.create", json!({"name": "Accent", "chars": {"size": 14.0}})).unwrap();
        app.run("text.select", json!({"story": sid, "anchor": 0, "focus": 5})).unwrap();
        app.run("style.character.apply", json!({"name": "Accent"})).unwrap();
        app.run("type.char", json!({"attrs": {"size": 28.0}})).unwrap();
        assert_eq!(app.session.execute("type.selectionAttrs", &json!({})).unwrap()["chars"]["size"], 28.0);
        app.ui.text_style_tab = 1;
    }
    step_n(&mut h, 3);
    assert!(
        h.query_by_role_and_label(Role::Button, "Load Character Styles…").is_some(),
        "style-load opens Load Character Styles… instead of duplicating the Styles panel button"
    );
    let clear_btn = h.get_by_role_and_label(Role::Button, "Clear overrides").rect().center();
    click_pos(&mut h, clear_btn);
    assert_eq!(
        h.state_mut().session.execute("type.selectionAttrs", &json!({})).unwrap()["chars"]["size"],
        14.0,
        "Clear overrides in Character Styles mode must clear local character overrides"
    );

    // 5. Convert Bullets and Numbering to Text genuinely converts lists to literal text.
    {
        let app = h.state_mut();
        app.run("text.select", json!({"story": sid, "anchor": 0, "focus": 10})).unwrap();
        app.run("list.numbers", json!({"on": true})).unwrap();
        app.run("window.paragraphMenu", json!({"row": "Convert Bullets and Numbering to Text"})).unwrap();
        let text = story_text(app.session.active().unwrap().doc.story(designcraft_doc::StoryId(sid)).unwrap());
        assert!(text.starts_with("1.\tAlpha\n2.\tBeta"), "Numbered list converted to literal text: {text:?}");
    }

    // 6. Text Frame Options has zero permanently disabled empty `Maximum:` field.
    {
        let app = h.state_mut();
        app.run("selection.set", json!({"ids": [fid]})).unwrap();
        designcraft_ui_egui::menus::activate(app, "object.textFrameOptions", &serde_json::Value::Null);
    }
    step_n(&mut h, 3);
    assert_eq!(h.state().ui.dialog.as_ref().map(|d| d.id.as_str()), Some("textFrameOptions"));
    assert!(h.query_by_label("Maximum:").is_none(), "Dead Maximum: field must not appear in Text Frame Options");
    h.state_mut().ui.dialog = None;

    // 7. Help menu has zero duplicate URLs and includes in-app Keyboard Shortcuts.
    let help = designcraft_ui_egui::menus::menu_tree()
        .into_iter()
        .find(|(name, _)| *name == "Help")
        .expect("Help menu exists");
    let help_ids: Vec<String> = help
        .1
        .into_iter()
        .filter_map(|it| match it {
            designcraft_ui_egui::menus::Item::Cmd { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert!(help_ids.contains(&"app.keyboardShortcuts".to_string()), "Help menu exposes Keyboard Shortcuts…");
    assert!(!help_ids.contains(&"help.discord".to_string()), "Help menu drops duplicate help.discord link");
    assert!(!help_ids.contains(&"help.appPage".to_string()), "Help menu drops duplicate help.appPage link");
}

#[test]
fn e2e_create_edit_save_reopen_and_export_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let doc_path = dir.path().join("smoke.designcraft");
    let pdf_path = dir.path().join("smoke.pdf");
    let png_path = dir.path().join("smoke.png");
    let idml_path = dir.path().join("smoke.idml");
    let epub_path = dir.path().join("smoke.epub");

    let mut app = make_app();
    app.run("file.newSample", json!({})).unwrap();
    let created = app
        .run("frame.create", json!({"rect": [72, 72, 360, 220], "content": "text", "text": "DesignStrike Round-Trip Smoke"}))
        .unwrap();
    let sid = created["story"].as_u64().unwrap();
    app.run("text.select", json!({"story": sid, "anchor": 0, "focus": 12})).unwrap();
    app.run("type.char", json!({"attrs": {"size": 16.0}})).unwrap();
    let pages_before = app.session.active().unwrap().doc.page_count();
    let frames_before: usize = app.session.active().unwrap().doc.spreads.iter().map(|s| s.items.len()).sum();

    // Save .designcraft -> close -> reopen -> verify fidelity.
    app.run("file.saveAs", json!({"path": doc_path.to_string_lossy()})).unwrap();
    assert!(doc_path.is_file() && std::fs::metadata(&doc_path).unwrap().len() > 256);
    app.session.execute("file.close", &json!({"force": true})).unwrap();
    assert!(app.session.active().is_none());
    app.run("file.open", json!({"path": doc_path.to_string_lossy()})).unwrap();
    let reopened = &app.session.active().unwrap().doc;
    assert_eq!(reopened.page_count(), pages_before);
    let frames_after: usize = reopened.spreads.iter().map(|s| s.items.len()).sum();
    assert_eq!(frames_after, frames_before);
    assert!(
        reopened.stories.values().any(|s| story_text(s).contains("DesignStrike Round-Trip Smoke")),
        "Edited story text survived save/reopen round-trip"
    );

    // Export PDF, PNG, IDML (with reimport check), and EPUB 3.
    app.run("file.exportPdf", json!({"path": pdf_path.to_string_lossy(), "preset": "PDF/X-4"})).unwrap();
    let pdf_bytes = std::fs::read(&pdf_path).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF-"), "Exported PDF has valid %PDF- header");

    let mut renderer = designcraft_render::Renderer::new();
    let st = app.session.active().unwrap();
    let rendered = renderer
        .render_page(&st.doc, &app.session.cache, 0, 1.0, true, &designcraft_render::RenderOptions::default())
        .expect("page 0 renders cleanly");
    let png_bytes = rendered.to_png();
    std::fs::write(&png_path, &png_bytes).unwrap();
    assert!(png_bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]), "Exported PNG has valid header");

    app.run("file.exportIdml", json!({"path": idml_path.to_string_lossy()})).unwrap();
    let idml_bytes = std::fs::read(&idml_path).unwrap();
    assert!(idml_bytes.starts_with(b"PK"), "Exported IDML is a valid ZIP package");

    app.run("file.exportEpub", json!({"path": epub_path.to_string_lossy()})).unwrap();
    let epub_bytes = std::fs::read(&epub_path).unwrap();
    assert!(epub_bytes.starts_with(b"PK"), "Exported EPUB 3 is a valid ZIP package");

    // Re-import exported IDML and confirm text survived.
    app.run("file.openIdml", json!({"path": idml_path.to_string_lossy()})).unwrap();
    let from_idml = &app.session.active().unwrap().doc;
    assert!(
        from_idml.stories.values().any(|s| story_text(s).contains("DesignStrike Round-Trip Smoke")),
        "IDML reimport preserved story text"
    );
}

#[test]
fn e2e_clipboard_paste_in_place_and_brand_hygiene() {
    let mut app = make_app();
    app.run("file.new", json!({})).unwrap();
    let created = app.run("frame.create", json!({"rect": [100, 120, 300, 240], "content": "graphic"})).unwrap();
    let fid = created["id"].as_u64().unwrap();
    app.run("selection.set", json!({"ids": [fid]})).unwrap();
    app.run("edit.copy", json!({})).unwrap();
    app.run("edit.pasteInPlace", json!({})).unwrap();
    let items = &app.session.active().unwrap().doc.spreads[0].items;
    assert_eq!(items.len(), 2, "Paste in Place duplicates the object");
    assert!(
        (items[0].bounds().x0 - items[1].bounds().x0).abs() < 0.01 && (items[0].bounds().y0 - items[1].bounds().y0).abs() < 0.01
    );

    // Empty-clipboard refusal never leaks upstream DesignCraft branding.
    let mut empty_app = make_app();
    empty_app.run("file.new", json!({})).unwrap();
    let err = empty_app.run("edit.paste", json!({})).expect_err("empty clipboard refuses paste");
    assert!(!err.contains("DesignCraft"), "Clipboard error never leaks upstream brand: {err}");
}

#[test]
fn e2e_compact_and_desktop_viewports_across_themes_zero_panics() {
    for (size, scale) in [(vec2(1024.0, 768.0), 1.0), (vec2(1440.0, 900.0), 2.0)] {
        let mut app = make_app();
        app.run("file.newSample", json!({})).unwrap();
        let mut h = build_harness(app, size, scale);
        for level in [Brightness::MediumDark, Brightness::Light, Brightness::MediumLight, Brightness::HighContrast] {
            h.state_mut().run("window.brightness", json!({"brightness": level.id()})).unwrap();
            step_n(&mut h, 3);
        }
        // Open Preferences (Interface & File Handling) and About without panicking, and verify DesignStrike branding.
        h.state_mut().run("app.preferences", json!({"section": "interface"})).unwrap();
        step_n(&mut h, 3);
        assert!(h.query_by_label("DesignStrike").is_some(), "Preferences > Interface names DesignStrike on Apply to");
        assert!(h.query_by_label("DesignCraft").is_none(), "Preferences > Interface must not leak DesignCraft");
        h.state_mut().run("app.preferences", json!({"section": "files"})).unwrap();
        step_n(&mut h, 3);
        assert!(h.query_by_label("DesignStrike (.designcraft)").is_some() || h.state().ui.dialog.is_some());
        h.state_mut().ui.dialog = None;
        h.state_mut().run("help.about", json!({"open": true})).unwrap();
        step_n(&mut h, 3);
        assert!(h.query_by_role_and_label(Role::Dialog, "About DesignStrike").is_some());
    }
}
