use super::{DesignApp, Tokens, json};

pub fn start_screen(app: &mut DesignApp, ui: &mut egui::Ui) {
    framework::start_screen(app, ui);
}

/// Recent files shown on the start screen (File › Open Recent has them all).
const START_SCREEN_RECENT: usize = 8;

/// How often a recent file is looked up on disk again, in ms: the start screen and the Open Recent
/// menu draw every frame and must not touch the file system each time.
pub(super) const RECENT_STAT_MS: f64 = 3000.0;

/// A recent file as last seen on disk.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RecentStat {
    pub exists: bool,
    pub modified: Option<std::time::SystemTime>,
    checked: f64,
}

/// Whether recent file `path` is there and when it last changed, looked up again at most every
/// [`RECENT_STAT_MS`].
pub(crate) fn recent_file_stat(ctx: &egui::Context, path: &str) -> RecentStat {
    recent_file_stat_at(ctx, path, crate::now_ms())
}

pub(super) fn recent_file_stat_at(ctx: &egui::Context, path: &str, now: f64) -> RecentStat {
    let key = egui::Id::unique(("recent_stat", path));
    if let Some(st) = ctx.data(|d| d.get_temp::<RecentStat>(key))
        && (0.0..RECENT_STAT_MS).contains(&(now - st.checked))
    {
        return st;
    }
    let meta = designcraft_engine::io::metadata(path).ok().filter(designcraft_engine::io::Metadata::is_file);
    let st = RecentStat { exists: meta.is_some(), modified: meta.and_then(|m| m.modified().ok()), checked: now };
    ctx.data_mut(|d| d.insert_temp(key, st.clone()));
    st
}

/// The texture of a recent file's saved first-page picture, decoded once per file version.
fn recent_preview_texture(ctx: &egui::Context, path: &str, modified: Option<std::time::SystemTime>) -> Option<egui::TextureHandle> {
    type Cached = (Option<std::time::SystemTime>, Option<egui::TextureHandle>);
    let key = egui::Id::unique(("recent_preview", path));
    if let Some((m, tex)) = ctx.data(|d| d.get_temp::<Cached>(key))
        && m == modified
    {
        return tex;
    }
    let tex = designcraft_engine::cmd::recent_preview(path).and_then(|p| {
        let size = [usize::try_from(p.width).ok()?, usize::try_from(p.height).ok()?];
        (size[0].checked_mul(size[1])?.checked_mul(4)? == p.rgba.len()).then(|| {
            ctx.load_texture(format!("recent_preview:{path}"), egui::ColorImage::from_rgba_unmultiplied(size, &p.rgba), egui::TextureOptions::LINEAR)
        })
    });
    ctx.data_mut(|d| d.insert_temp::<Cached>(key, (modified, tex.clone())));
    tex
}

/// The start screen on the framework's components: editorial masthead, recent files, categorized
/// document presets with clipped typography and human-readable units, and a compact publisher strip.
mod framework {
    use super::{DesignApp, START_SCREEN_RECENT, Tokens, json, recent_file_stat, recent_preview_texture};
    use craft_behavior::{Metrics, NavShape, Roving, Sense};
    use craft_ui_widgets::buttons::{Button, Link};
    use craft_ui_widgets::choice::Segmented;
    use craft_ui_widgets::contract::{
        BodyLayout, Common, Component, Container, ContainerProps, Cx, MeasureCx, PaintUi, Pointer as _, Props as _, Role, Scroll, Show as _,
        ShowContainer as _, Sizing, clicked,
    };
    use craft_ui_widgets::display::{Divider, Picture, PictureSize, Shade, Text};
    use craft_ui_widgets::layout_components::{Row, Stack};
    use craft_ui_widgets::list::{ThumbAspect, ThumbSize};
    use craft_ui_widgets::runtime::env::Label;
    use craft_ui_widgets::style::{ComponentStyle, FocusLook, StyleCx, TypeRole, Variant};
    use designcraft_doc::build::Preset;
    use designcraft_geom::Unit;

    /// Preset category tabs on the Start Screen.
    pub(super) const CATEGORIES: [(u8, &str); 5] = [(0, "Standard"), (1, "ISO"), (2, "Japanese"), (3, "Cards"), (4, "Web & Mobile")];

    /// Whether preset `p` belongs to Start Screen category `cat`.
    pub(super) fn preset_in_category(p: &Preset, cat: u8) -> bool {
        let is_japanese = matches!(
            p.name,
            "Bunko (105 × 148 mm)"
                | "Shinsho (103 × 182 mm)"
                | "Shiroku (127 × 188 mm)"
                | "Kiku (152 × 227 mm)"
                | "AB (210 × 257 mm)"
                | "Japanese Postcard (100 × 148 mm)"
                | "Japanese Double Postcard (148 × 200 mm)"
                | "B6 (JIS 128 × 182 mm)"
                | "Japanese Business Card (91 × 55 mm)"
        );
        let is_iso = matches!(p.name, "A0" | "A1" | "A2" | "A3" | "A4" | "A5" | "A6" | "B5");
        let is_card = matches!(
            p.name,
            "Business Card"
                | "Postcard"
                | "Japanese Business Card (91 × 55 mm)"
                | "Japanese Postcard (100 × 148 mm)"
                | "Japanese Double Postcard (148 × 200 mm)"
        );
        match cat {
            // Standard: 7 core presets on one balanced row (US Print + A4 + Business Card & Postcard).
            0 => matches!(p.name, "Letter" | "Legal" | "Tabloid" | "Letter - Half" | "A4" | "Business Card" | "Postcard"),
            1 => is_iso,
            2 => is_japanese,
            3 => is_card,
            4 => p.intent != designcraft_doc::Intent::Print,
            _ => p.intent == designcraft_doc::Intent::Print,
        }
    }

    /// Clean short display title for a preset card (strips redundant embedded dimensions already shown underneath).
    fn preset_card_title(name: &str) -> String {
        if name.starts_with("B6 (JIS ") {
            return "B6 (JIS)".to_owned();
        }
        if let Some((head, tail)) = name.split_once(" (")
            && tail.ends_with("mm)")
        {
            return head.trim().to_owned();
        }
        name.to_owned()
    }

    /// Human-readable dimension subtitle for a preset card: US pica presets display cleanly in inches (`8.5 × 11 in`).
    fn preset_card_size(p: &Preset) -> String {
        let display_unit = if p.units == Unit::Picas { Unit::Inches } else { p.units };
        format!(
            "{} × {}",
            designcraft_geom::format_measure(p.width, display_unit),
            designcraft_geom::format_measure(p.height, display_unit)
        )
    }

    #[derive(Clone, Debug, PartialEq)]
    struct TileStyle(Option<FocusLook>);

    impl ComponentStyle for TileStyle {
        fn focus(&self) -> Option<&FocusLook> {
            self.0.as_ref()
        }

        fn metrics(&self) -> Metrics {
            Metrics::new()
        }
    }

    /// A plain wrapping row, like `Row`, with one Tab stop and arrow navigation in tile order.
    #[derive(craft_ui_widgets::contract::Component, craft_ui_widgets::contract::Props)]
    #[component(container, unregistered)]
    struct TileRow {
        #[common]
        common: Common,
        #[container]
        props: ContainerProps,
    }

    impl TileRow {
        fn new() -> Self {
            Self { common: Common::new(), props: ContainerProps::new().layout(BodyLayout::row().wrap(true)).roving(Roving::new(NavShape::Flat)) }
        }
    }

    impl Component for TileRow {
        const ROLE: Role = Role::None;
        type Style = TileStyle;
        type Output = egui::Response;

        fn style(_: &StyleCx<'_>, _: TileRowStyleKey) -> TileStyle {
            TileStyle(None)
        }

        fn sense(&self) -> Sense {
            Sense::empty()
        }

        fn finish(self, cx: Cx<'_, Self>) -> egui::Response {
            cx.response.clone()
        }
    }

    impl Container for TileRow {}

    /// The framework owns the button's hit target, name, real focus and activation. The app paints the card face.
    #[derive(craft_ui_widgets::contract::Component, craft_ui_widgets::contract::Props)]
    #[component(content_painter, unregistered)]
    struct Tile<'a> {
        #[common]
        common: Common,
        face: &'a dyn Fn(&egui::Painter, egui::Rect),
    }

    impl<'a> Tile<'a> {
        fn new(label: impl Into<Label>, face: &'a dyn Fn(&egui::Painter, egui::Rect)) -> Self {
            Self { common: Common::new(), face }.label(label)
        }
    }

    impl Component for Tile<'_> {
        const ROLE: Role = Role::BUTTON;
        const PARTS: bool = false;
        type Style = TileStyle;
        type Output = egui::Response;

        fn style(cx: &StyleCx<'_>, _: TileStyleKey) -> TileStyle {
            TileStyle(Some(cx.focus_look()))
        }

        fn measure(&mut self, _: &MeasureCx<'_, Self>) -> egui::Vec2 {
            egui::vec2(136.0, 156.0)
        }

        fn sense(&self) -> Sense {
            Sense::CLICK | Sense::FOCUS
        }

        fn update(&mut self, cx: &mut Cx<'_, Self>) {
            cx.join_roving();
        }

        fn paint(&mut self, ui: &mut PaintUi<'_>, cx: &Cx<'_, Self>) {
            let content = ui.content_painter(cx);
            let t = Tokens::get(content.painter.ctx());
            let fill = if cx.hit() { t.hover } else { t.panel };
            let stroke_col = if cx.hit() { t.accent } else { t.border };
            content.painter.rect_filled(cx.rect, 6.0, fill);
            content.painter.rect_stroke(cx.rect, 6.0, egui::Stroke::new(1.0, stroke_col), egui::StrokeKind::Inside);
            let clipped = content.painter.with_clip_rect(cx.rect.shrink(4.0));
            (self.face)(&clipped, cx.rect);
        }

        fn finish(self, cx: Cx<'_, Self>) -> egui::Response {
            cx.response.clone()
        }
    }

    /// What a click on the screen asks for.
    enum Ask {
        Run(&'static str, serde_json::Value),
        Recent(usize),
        Preset(&'static str),
        Category(u8),
    }

    /// A button label from a key that the catalogue spells with padding spaces.
    fn padded(lang: &str, key: &str) -> String {
        crate::i18n::tr(lang, key).trim().to_owned()
    }

    /// Paint a miniature editorial page preview with subtle elevation shadow and margin guide hairlines.
    fn paint_page_sheet(painter: &egui::Painter, page: egui::Rect, t: &Tokens, is_web: bool) {
        let shadow_rect = page.translate(egui::vec2(0.0, 2.0)).expand(1.0);
        let shadow_alpha = if t.dark { 72 } else { 32 };
        painter.rect_filled(shadow_rect, 1.5, egui::Color32::from_black_alpha(shadow_alpha));
        let paper = if is_web { egui::Color32::from_rgb(0xF0, 0xF3, 0xF8) } else { egui::Color32::from_rgb(0xFA, 0xF9, 0xF6) };
        painter.rect_filled(page, 1.0, paper);
        painter.rect_stroke(page, 1.0, egui::Stroke::new(0.75, egui::Color32::from_black_alpha(36)), egui::StrokeKind::Inside);
        // Subtle inner editorial margin guide (signature pressroom craft touch).
        let inset = (page.width().min(page.height()) * 0.14).clamp(4.0, 9.0);
        let guide_rect = page.shrink(inset);
        if guide_rect.width() > 8.0 && guide_rect.height() > 8.0 {
            let guide = egui::Color32::from_rgba_unmultiplied(t.accent.r(), t.accent.g(), t.accent.b(), if t.dark { 85 } else { 70 });
            painter.rect_stroke(guide_rect, 0.0, egui::Stroke::new(0.75, guide), egui::StrokeKind::Inside);
        }
    }

    pub(super) fn start_screen(app: &mut DesignApp, ui: &mut egui::Ui) {
        let t = Tokens::get(ui.ctx());
        let r = ui.available_rect_before_wrap();
        ui.painter().rect_filled(r, 0.0, t.panel_darker);
        let lang = app.ui.language.clone();
        let tr = |s: &str| crate::i18n::tr(&lang, s).to_string();
        let rows: Vec<(usize, String)> = app.session.prefs.recent_files.iter().take(START_SCREEN_RECENT).cloned().enumerate().collect();
        let active_cat = app.ui.start_preset_category.min((CATEGORIES.len() - 1) as u8);
        let mut asks: Vec<Ask> = Vec::new();
        let ctx = ui.ctx().clone();
        // Centered max-width layout on wide monitors, adaptive margin on compact viewports (1024x768).
        let pad_x = if r.width() < 1100.0 { 28.0 } else { 44.0 };
        let pad_y = if r.height() < 780.0 { 24.0 } else { 36.0 };
        let content_w = (r.width() - pad_x * 2.0).clamp(320.0, 1080.0);
        let left = r.center().x - content_w / 2.0;
        let area = egui::Rect::from_min_size(egui::pos2(left, r.min.y + pad_y), egui::vec2(content_w, (r.height() - pad_y * 2.0).max(120.0)));
        let room = area.height();
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            Stack::new().id_salt("start_screen").fill_width().scroll(Scroll::vertical()).room_height(room).show(ui, |ui, _| {
                // Hero masthead: first-party DesignStrike mark + title + primary action row.
                Row::new().id_salt("start_hero").fill_width().show(ui, |ui, _| {
                    Picture::painter("", ThumbAspect::SQUARE, move |cx, rect| {
                        crate::brand::paint_app_mark_in(cx.painter.ctx(), &cx.painter, rect);
                    })
                    .id_salt("start_app_mark")
                    .extent(PictureSize::Thumb(ThumbSize::Large))
                    .show(ui);
                    Stack::new().id_salt("start_hero_copy").fill_width().show(ui, |ui, _| {
                        Text::new(tr("Welcome to DesignStrike")).role(TypeRole::Title).sizing(Sizing::FillWidth).show(ui);
                        Text::new(tr("Page layout for print and screen — fast, open and scriptable."))
                            .shade(Shade::Muted)
                            .sizing(Sizing::FillWidth)
                            .show(ui);
                    });
                });
                ui.add_space(4.0);
                Row::new().id_salt("start_actions").wrap(true).show(ui, |ui, _| {
                    if Button::new(padded(&lang, "  New file  ")).id_salt("start_new").variant(Variant::PRIMARY).show(ui).clicked() {
                        asks.push(Ask::Run("app.newDocumentDialog", json!({})));
                    }
                    if Button::new(padded(&lang, "  Open  ")).id_salt("start_open").variant(Variant::SECONDARY).show(ui).clicked() {
                        asks.push(Ask::Run("app.openDialog", json!({})));
                    }
                    if Button::new(padded(&lang, "  Open sample magazine  ")).id_salt("start_sample").variant(Variant::SECONDARY).show(ui).clicked()
                    {
                        asks.push(Ask::Run("file.newSample", json!({})));
                    }
                    if Button::new(tr("Keyboard Shortcuts…")).id_salt("start_shortcuts").variant(Variant::GHOST).show(ui).clicked() {
                        asks.push(Ask::Run("app.keyboardShortcuts", json!({})));
                    }
                });
                if !rows.is_empty() {
                    ui.add_space(10.0);
                    Text::new(tr("Recent files")).role(TypeRole::BodyStrong).sizing(Sizing::FillWidth).show(ui);
                    TileRow::new().id_salt("start_recent").show(ui, |ui, _| {
                        for (i, path) in &rows {
                            let stat = recent_file_stat(&ctx, path);
                            let modified = stat.exists.then_some(stat.modified).flatten();
                            let tex = modified.and_then(|m| recent_preview_texture(&ctx, path, Some(m)));
                            let there = stat.exists;
                            // The name without `.designcraft`.
                            let label = crate::menus::recent_label(path);
                            let name = label.strip_suffix(".designcraft").unwrap_or(&label).to_string();
                            let face = |painter: &egui::Painter, cr: egui::Rect| {
                                let page = egui::Rect::from_center_size(cr.center() - egui::vec2(0.0, 16.0), egui::vec2(82.0, 102.0));
                                if let Some(tex) = &tex {
                                    let size = tex.size_vec2();
                                    let k = (page.width() / size.x).min(page.height() / size.y);
                                    let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
                                    painter.image(tex.id(), egui::Rect::from_center_size(page.center(), size * k), uv, egui::Color32::WHITE);
                                } else {
                                    let blank = if there { egui::Color32::from_rgb(0xFA, 0xF9, 0xF6) } else { t.hover };
                                    painter.rect_filled(page, 1.0, blank);
                                    painter.rect_stroke(page, 1.0, egui::Stroke::new(0.75, t.border), egui::StrokeKind::Inside);
                                }
                                let galley =
                                    crate::rtl::truncated(painter.ctx(), &name, crate::theme::semibold(11.5), t.text_strong, cr.width() - 16.0);
                                painter.galley(egui::pos2(cr.center().x - galley.size().x / 2.0, cr.max.y - 22.0), galley, t.text_strong);
                            };
                            let resp = Tile::new(name.clone(), &face).id_salt(path).tooltip(path.clone()).show(ui);
                            if clicked(&resp) {
                                asks.push(Ask::Recent(*i));
                            }
                        }
                    });
                }
                ui.add_space(12.0);
                Row::new().id_salt("start_presets_header").fill_width().wrap(true).show(ui, |ui, _| {
                    Text::new(tr("Start a new document")).role(TypeRole::BodyStrong).show(ui);
                    let cat_entries: Vec<craft_ui_widgets::contract::Entry<u8>> =
                        CATEGORIES.iter().map(|&(k, lbl)| craft_ui_widgets::contract::Entry::new(k, tr(lbl))).collect();
                    let cat_out = Segmented::new(tr("Preset Category"), craft_ui_widgets::contract::Bind::given(active_cat), &cat_entries)
                        .id_salt("start_preset_category")
                        .show(ui);
                    if let Some(&picked) = cat_out.events.committed() {
                        asks.push(Ask::Category(picked));
                    }
                });
                TileRow::new().id_salt(("start_presets", active_cat)).show(ui, |ui, _| {
                    for p in designcraft_doc::build::PRESETS.iter().filter(|p| preset_in_category(p, active_cat)) {
                        let title = preset_card_title(p.name);
                        let size = preset_card_size(p);
                        let is_web = p.intent != designcraft_doc::Intent::Print;
                        let face = |painter: &egui::Painter, cr: egui::Rect| {
                            let k = (80.0 / p.width.max(p.height)) as f32;
                            let page = egui::Rect::from_center_size(
                                cr.center() - egui::vec2(0.0, 17.0),
                                egui::vec2((p.width as f32 * k).max(20.0), (p.height as f32 * k).max(20.0)),
                            );
                            paint_page_sheet(painter, page, &t, is_web);
                            let max_w = cr.width() - 16.0;
                            let title_galley = crate::rtl::truncated(painter.ctx(), &title, crate::theme::semibold(12.0), t.text_strong, max_w);
                            painter.galley(
                                egui::pos2(cr.center().x - title_galley.size().x / 2.0, cr.max.y - 36.0),
                                title_galley,
                                t.text_strong,
                            );
                            let size_galley =
                                crate::rtl::truncated(painter.ctx(), &size, egui::FontId::proportional(10.5), t.text_dim, max_w);
                            painter.galley(egui::pos2(cr.center().x - size_galley.size().x / 2.0, cr.max.y - 19.0), size_galley, t.text_dim);
                        };
                        let tip = format!("{} ({})", p.name, size);
                        if clicked(&Tile::new(p.name, &face).id_salt(p.name).tooltip(tip).show(ui)) {
                            asks.push(Ask::Preset(p.name));
                        }
                    }
                });
                ui.add_space(16.0);
                Divider::horizontal().show(ui);
                ui.add_space(6.0);
                // Compact publisher strip: integrated dark-safe PWDS mark, AA links, and demoted secondary About button.
                Row::new().id_salt("start_community_row").fill_width().wrap(true).show(ui, |ui, _| {
                    Picture::painter("", ThumbAspect::SQUARE, move |cx, rect| {
                        crate::brand::paint_pwds_mark_in(cx.painter.ctx(), &cx.painter, rect);
                    })
                    .id_salt("start_mark")
                    .extent(PictureSize::Thumb(ThumbSize::Large))
                    .show(ui);
                    Stack::new().id_salt("start_community_text").show(ui, |ui, _| {
                        Text::new(tr("DesignStrike · Published by PWDS")).role(TypeRole::BodyStrong).show(ui);
                        Row::new().id_salt("start_links").wrap(true).show(ui, |ui, _| {
                            Text::new(tr("Open-source page layout, built from DesignCraft.")).shade(Shade::Muted).show(ui);
                            for (idx, (text, id)) in [("Source", "help.github"), ("Issues", "help.issues"), ("PWDS Strike Suite", "help.website")].into_iter().enumerate() {
                                if idx > 0 {
                                    Text::new("·").shade(Shade::Faint).show(ui);
                                }
                                let url = designcraft_engine::links::get(&id[5..]).unwrap_or_default();
                                if Link::new(text).url(url.to_string()).id_salt(id).show(ui).clicked() {
                                    asks.push(Ask::Run(id, json!({})));
                                }
                            }
                        });
                    });
                    if Button::new(tr("About DesignStrike")).id_salt("start_about").variant(Variant::SECONDARY).show(ui).clicked() {
                        asks.push(Ask::Run("help.about", json!({})));
                    }
                });
            });
        });
        for ask in asks {
            match ask {
                Ask::Run(id, params) => {
                    let _ = app.run(id, params);
                }
                Ask::Recent(i) => {
                    let _ = app.run("app.openRecent", json!({"index": i}));
                }
                Ask::Preset(name) => {
                    let _ = app.run("file.new", json!({"preset": name}));
                }
                Ask::Category(cat) => {
                    app.ui.start_preset_category = cat;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers};
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    #[test]
    fn start_screen_tiles_are_reachable_and_activatable_from_the_keyboard() {
        for activate in [Key::Space, Key::Enter] {
            let mut app = DesignApp::new(designcraft_engine::Session::new(), crate::Services::default());
            for file in ["last-recent", "missing-preview", "first-recent"] {
                app.session.prefs.note_recent_file(&format!("/nonexistent/designcraft-start-test/{file}.designcraft"));
            }
            let ctx = crate::test_window::context();
            crate::theme::install_fonts(&ctx, "");
            app.install_framework(&ctx);
            app.raw_input_hook(&ctx, &mut egui::RawInput::default());
            let mut h = egui_kittest::Harness::builder().with_context(ctx.clone()).with_size(egui::vec2(1440.0, 950.0)).build_ui_state(
                |ui, app: &mut DesignApp| {
                    app.logic(&ui.ctx().clone());
                    app.ui(ui);
                },
                app,
            );
            let step = |h: &mut egui_kittest::Harness<'_, DesignApp>, event: Option<Event>| {
                let mut raw = std::mem::take(h.input_mut());
                raw.events.extend(event);
                h.state_mut().raw_input_hook(&ctx, &mut raw);
                *h.input_mut() = raw;
                h.step();
            };
            let key = |h: &mut egui_kittest::Harness<'_, DesignApp>, key| {
                for pressed in [true, false] {
                    step(h, Some(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }));
                }
                step(h, None);
            };
            for _ in 0..3 {
                step(&mut h, None);
            }
            let focused = |h: &egui_kittest::Harness<'_, DesignApp>, label| {
                h.query_by_role_and_label(egui::accesskit::Role::Button, label).is_some_and(|n| n.accesskit_node().is_focused())
            };
            let mut visited = Vec::new();
            for _ in 0..80 {
                if focused(&h, "first-recent") {
                    break;
                }
                let root = h.queryable_node();
                let names: Vec<_> = root
                    .children_recursive()
                    .filter(|node| node.accesskit_node().is_focused())
                    .filter_map(|node| node.accesskit_node().label().as_deref().map(str::to_owned))
                    .collect();
                visited.push(names);
                key(&mut h, Key::Tab);
            }
            assert!(focused(&h, "first-recent"), "Tab enters the recent tiles on the first file; visited {visited:?}");

            if activate == Key::Space {
                key(&mut h, Key::ArrowRight);
                assert!(focused(&h, "missing-preview"), "Right focuses the next recent file");
                key(&mut h, activate);
                let dialog = h.state().ui.dialog.as_ref().expect("Space opens the recent-file error");
                assert_eq!(dialog.fields["file"], "missing-preview.designcraft");
            } else {
                // Tab past the preset category segmented control into the preset tile row.
                for _ in 0..10 {
                    if focused(&h, "Letter") {
                        break;
                    }
                    key(&mut h, Key::Tab);
                }
                assert!(focused(&h, "Letter"), "Tab reaches the first preset tile (Letter)");
                key(&mut h, Key::End);
                assert!(focused(&h, "Postcard"), "End focuses the last preset in Standard");
                for label in ["Business Card", "A4", "Letter - Half"] {
                    key(&mut h, Key::ArrowLeft);
                    assert!(focused(&h, label), "Left focuses the adjacent preset, {label}");
                }
                key(&mut h, activate);
                let doc = &h.state().session.active().expect("Enter opens a preset document").doc;
                let p = designcraft_doc::build::PRESETS.iter().find(|p| p.name == "Letter - Half").unwrap();
                assert!((doc.settings.page_width - p.width).abs() < 0.01, "Enter opens the named preset");
            }
        }
    }

    #[test]
    fn start_screen_categories_cover_every_builtin_preset() {
        for p in designcraft_doc::build::PRESETS {
            let covered = framework::CATEGORIES.iter().any(|&(cat, _)| framework::preset_in_category(p, cat));
            assert!(covered, "preset {} is unreachable from Start Screen categories", p.name);
        }
    }
}
