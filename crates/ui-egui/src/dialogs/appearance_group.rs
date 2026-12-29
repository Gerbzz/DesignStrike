//! DesignStrike-branded Appearance section for Preferences › Interface.
//!
//! Operates directly over the shared [`SuiteView`], [`AppearanceDraft`], and [`AppearanceAction`]
//! types (preserving `StoreScope` compatibility with `ui.json` and the suite store) while naming
//! the application **DesignStrike** across the scope selector, status copy, and per-app badges.

use std::borrow::Cow;

use craft_behavior::{DisplayOrder, IconId, ItemSource};
use craft_theme::{
    ContrastChoice, Mode, ModeChoice, MotionChoice, SUITE_DEFAULT, Size, SuiteChoice, SystemAppearance, TextSize, ThemeDef, ThemeId, Variants,
    builtins,
};
use craft_theme_store::{AppearanceAction, AppearanceDraft, SelectionChange, SuiteView, Target};
use craft_ui_widgets::buttons::Button;
use craft_ui_widgets::choice::{Segmented, SegmentedLayout};
use craft_ui_widgets::contract::{
    ActivateOn, Bind, CollectionEvent, Entry, LabelKind, Pad, Props as _, SelectMode, Show as _, ShowCollection as _, ShowContainer as _, SideLabel,
    WrapWidth, clicked,
};
use craft_ui_widgets::display::{Shade, Text};
use craft_ui_widgets::form::Field;
use craft_ui_widgets::layout_components::{Row, Stack};
use craft_ui_widgets::list::{List, ListRow, RowEvent, RowInk, ThumbSize, TrailingFace, TrailingPart};
use craft_ui_widgets::menu::Menu;
use craft_ui_widgets::pickers::Select;
use craft_ui_widgets::runtime::env::{Label, system_appearance};
use craft_ui_widgets::style::{SurfaceKind, TypeRole};
use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

const APP_DISPLAY_NAME: &str = "DesignStrike";
const MAX_THEME_ROWS: u16 = 9;
const STAR: TrailingPart = TrailingPart::new(0);

pub(super) struct Output {
    pub(super) changed: bool,
    pub(super) action: Option<AppearanceAction>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ThemeKey {
    Heading(bool),
    NoneInstalled,
    Theme(ThemeId),
}

struct ThemeRows<'a> {
    keys: Vec<ThemeKey>,
    themes: Vec<&'a ThemeDef>,
}

impl ThemeRows<'_> {
    fn theme(&self, id: &ThemeId) -> Option<&ThemeDef> {
        self.themes.iter().copied().find(|t| t.id == *id)
    }
}

impl DisplayOrder<ThemeKey> for ThemeRows<'_> {
    fn len(&self) -> usize {
        self.keys.len()
    }

    fn key(&self, at: usize) -> ThemeKey {
        self.keys[at].clone()
    }

    fn is_section(&self, at: usize) -> bool {
        matches!(self.keys[at], ThemeKey::Heading(_))
    }

    fn enabled(&self, at: usize) -> bool {
        !matches!(self.keys[at], ThemeKey::NoneInstalled)
    }

    fn text(&self, at: usize) -> Option<Cow<'_, str>> {
        match &self.keys[at] {
            ThemeKey::Theme(id) => self.theme(id).map(|t| Cow::Borrowed(t.name.as_str())),
            ThemeKey::Heading(_) | ThemeKey::NoneInstalled => None,
        }
    }
}

impl ItemSource<ThemeKey> for ThemeRows<'_> {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuPick {
    LightOnly,
    DarkOnly,
    Favorite(bool),
    Remove,
}

pub(super) fn show(ui: &mut Ui, suite: &SuiteView, draft: &mut AppearanceDraft, lang: &str) -> Output {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_owned();
    let system_dark = system_appearance(ui.ctx()).appearance.mode == Some(Mode::Dark);
    let before = draft.clone();
    let mut now = before.clone();
    let mut action = None;

    Stack::new().id_salt("ds_appearance_group").show(ui, |ui, _| {
        apply_to_row(ui, suite, &mut now, &tr);
        let this_app = now.target == Target::ThisApp;
        let base = if this_app && !now.same_as_all_apps { &suite.shown } else { &suite.suite };
        let edited = now.change.applied_to(base);
        let empty = SuiteChoice::default();
        let own = this_app.then(|| now.change.applied_to(if now.same_as_all_apps { &empty } else { &suite.own }));
        let only = |set: fn(&SuiteChoice) -> bool| own.as_ref().is_some_and(set).then(|| format!("{APP_DISPLAY_NAME} only"));

        let mode = edited.mode.unwrap_or(ModeChoice::System);
        let now_caption = (mode == ModeChoice::System).then(|| if system_dark { tr("Dark now") } else { tr("Light now") });
        let modes = [
            Entry::new(ModeChoice::System, tr("Sync with system")),
            Entry::new(ModeChoice::Light, tr("Light")),
            Entry::new(ModeChoice::Dark, tr("Dark")),
        ];
        if let Some(m) = pick_row(ui, &tr("Mode"), "mode", mode, &modes, now_caption, only(|o| o.mode.is_some())) {
            now.change.mode = Some(m);
        }

        let dark = match mode {
            ModeChoice::Light => false,
            ModeChoice::Dark => true,
            _ => system_dark,
        };
        Field::new(tr("Theme")).id_salt("theme").show(ui, |ui, _| {
            action = action.take().or(theme_list_row(ui, suite, &mut now, &edited, dark, &tr));
        });
        if import_row(ui, suite, &tr) {
            action = Some(AppearanceAction::Import);
        }

        let sizes = [Entry::new(Size::Compact, tr("Compact")), Entry::new(Size::Comfortable, tr("Comfortable"))];
        if let Some(size) = pick_row(ui, &tr("Size"), "size", edited.size.unwrap_or_default(), &sizes, None, only(|o| o.size.is_some())) {
            now.change.size = Some(size);
        }

        let text_sizes = [
            Entry::new(TextSize::Tiny, tr("Tiny")),
            Entry::new(TextSize::Small, tr("Small")),
            Entry::new(TextSize::Medium, tr("Medium")),
            Entry::new(TextSize::Large, tr("Large")),
        ];
        if let Some(step) =
            pick_row(ui, &tr("UI Font Size"), "text_size", edited.text_size.unwrap_or_default(), &text_sizes, None, only(|o| o.text_size.is_some()))
        {
            now.change.text_size = Some(step);
        }

        let contrasts = [
            Entry::new(ContrastChoice::System, tr("Sync with system")),
            Entry::new(ContrastChoice::Standard, tr("Standard")),
            Entry::new(ContrastChoice::High, tr("High")),
        ];
        if let Some(c) =
            pick_row(ui, &tr("Contrast"), "contrast", edited.contrast.unwrap_or_default(), &contrasts, None, only(|o| o.contrast.is_some()))
        {
            now.change.contrast = Some(c);
        }

        let motions = [
            Entry::new(MotionChoice::System, tr("Sync with system")),
            Entry::new(MotionChoice::Full, tr("Full")),
            Entry::new(MotionChoice::Reduced, tr("Reduced")),
        ];
        if let Some(m) =
            pick_row(ui, &tr("Motion"), "motion", edited.motion.unwrap_or_default(), &motions, None, only(|o| o.motion.is_some()))
        {
            now.change.motion = Some(m);
        }
    });

    let changed = now != before;
    if changed {
        *draft = now;
    }
    Output { changed, action }
}

fn apply_to_row(ui: &mut Ui, suite: &SuiteView, now: &mut AppearanceDraft, tr: &dyn Fn(&str) -> String) {
    let targets = [Entry::new(Target::ThisApp, APP_DISPLAY_NAME.to_owned()), Entry::new(Target::AllApps, tr("All Apps"))];
    let has_own = suite.own != SuiteChoice::default();
    let pressed = now.same_as_all_apps;
    let status = match (now.target, has_own, pressed) {
        (Target::ThisApp, false, _) => tr("Same as all apps."),
        (Target::ThisApp, true, true) => format!("{APP_DISPLAY_NAME} will use the same as all apps."),
        (Target::ThisApp, true, false) => format!("{APP_DISPLAY_NAME} uses its own {}.", fields_summary(&suite.own)),
        (Target::AllApps, _, _) => {
            let kept = if pressed { SuiteChoice::default() } else { untouched_fields(&suite.own, &now.change) };
            if kept == SuiteChoice::default() {
                tr("Changes apply to all shared apps.")
            } else {
                format!("{} {APP_DISPLAY_NAME} keeps its own {}.", tr("Changes apply to all shared apps."), fields_summary(&kept))
            }
        }
    };
    Field::new(tr("Apply to")).id_salt("apply_to").show(ui, |ui, _| {
        if let Some(target) =
            Segmented::new(tr("Apply to"), Bind::given(now.target), &targets).layout(SegmentedLayout::Row).show(ui).value().copied()
        {
            now.target = target;
        }
    });
    Field::new(status.clone()).side(SideLabel::new().kind(LabelKind::Hidden)).id_salt("status").show(ui, |ui, _| {
        Row::new().wrap(true).wrap_width(WrapWidth::Room).show(ui, |ui, _| {
            Text::new(status.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
            if has_own {
                let label = if pressed { format!("Keep {APP_DISPLAY_NAME}'s Own") } else { tr("Use the Same as All Apps") };
                if clicked(&Button::new(label).id_salt("same_as_all").show(ui)) {
                    now.same_as_all_apps = !pressed;
                }
            }
        });
    });
}

fn import_row(ui: &mut Ui, suite: &SuiteView, tr: &dyn Fn(&str) -> String) -> bool {
    let mut clicked_import = false;
    Field::new(tr("Import Theme…")).side(SideLabel::new().kind(LabelKind::Hidden)).id_salt("import_theme_row").show(ui, |ui, _| {
        Row::new().wrap(true).wrap_width(WrapWidth::Room).show(ui, |ui, _| {
            let btn = Button::new(tr("Import Theme…")).id_salt("import_theme").enabled(!suite.importing).show(ui);
            if clicked(&btn) {
                clicked_import = true;
            }
            Text::new(tr("You can also drop a .crafttheme file on any window.")).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
        });
    });
    clicked_import
}

fn theme_list_row(
    ui: &mut Ui,
    suite: &SuiteView,
    now: &mut AppearanceDraft,
    edited: &SuiteChoice,
    dark: bool,
    tr: &dyn Fn(&str) -> String,
) -> Option<AppearanceAction> {
    let snapshot = &suite.snapshot;
    let built_in = builtins();
    let app_themes = snapshot.app_themes();
    let installed = &app_themes[built_in.len().min(app_themes.len())..];
    let mut keys = vec![ThemeKey::Heading(false)];
    keys.extend(built_in.iter().map(|t| ThemeKey::Theme(t.id.clone())));
    if snapshot.listed || !installed.is_empty() {
        keys.push(ThemeKey::Heading(true));
        keys.extend(installed.iter().map(|t| ThemeKey::Theme(t.id.clone())));
        if installed.is_empty() {
            keys.push(ThemeKey::NoneInstalled);
        }
    }
    let rows = ThemeRows { keys, themes: built_in.iter().chain(installed).collect() };

    let default = ThemeId::parse(SUITE_DEFAULT).ok();
    let (light_slot, dark_slot) = (edited.theme_light.clone().or_else(|| default.clone()), edited.theme_dark.clone().or(default));
    let shown_now = if dark { dark_slot.clone() } else { light_slot.clone() };
    let accepted = &snapshot.accepted;
    let list = List::<ThemeKey>::new(tr("Theme"))
        .select(SelectMode::None)
        .activate(ActivateOn::Click)
        .row_menu()
        .surface(SurfaceKind::Sunken)
        .pad(Pad::Control)
        .max_rows(MAX_THEME_ROWS);

    let out = list.show_items(ui, &rows, &mut |key, _| {
        let id = match key {
            ThemeKey::Heading(inst) => return ListRow::new(if *inst { tr("Installed") } else { tr("Built-in") }).caption_head(),
            ThemeKey::NoneInstalled => return ListRow::new(tr("None installed.")).check(false).ink(RowInk::Dimmed),
            ThemeKey::Theme(id) => id,
        };
        let Some(theme) = rows.theme(id) else {
            return ListRow::new(id.as_str().to_owned());
        };
        let preview = theme_preview_colors(theme, dark);
        let row = ListRow::new(theme.name.clone())
            .check(shown_now.as_ref() == Some(id))
            .thumb(ThumbSize::Medium, move |cx, rect| paint_theme_thumb(&cx.painter, rect, preview));
        let favorite = accepted.favorites.contains(id);
        let row = if favorite {
            row.trailing_part(STAR, TrailingFace::Icon(IconId::new("star_filled").into()), tr("Remove from Favorites"))
        } else {
            row.trailing_part_revealed(STAR, TrailingFace::Icon(IconId::new("star").into()), tr("Add to Favorites"))
        };
        let row = if dark_slot.as_ref() == Some(id) {
            row.trailing_short(tr("Dark"), IconId::new("moon"), tr("Dark"), dark)
        } else {
            row
        };
        if light_slot.as_ref() == Some(id) {
            row.trailing_short(tr("Light"), IconId::new("sun"), tr("Light"), !dark)
        } else {
            row
        }
    });

    let mut action = None;
    let mode = edited.mode.unwrap_or(ModeChoice::System);
    for event in &out.events {
        match event {
            CollectionEvent::Activate(ThemeKey::Theme(id)) => {
                if let Some(theme) = rows.theme(id) {
                    now.change = now.change.clone().then(SelectionChange::pick_theme(theme).showing(mode));
                }
            }
            CollectionEvent::Item(ThemeKey::Theme(id), RowEvent::Trailing { part, .. }) if *part == STAR => {
                action = Some(AppearanceAction::Favorite(id.clone(), !accepted.favorites.contains(id)));
            }
            _ => {}
        }
    }
    if let Some(request) = &out.menu
        && let ThemeKey::Theme(id) = &request.key
        && let Some(theme) = rows.theme(id)
    {
        let favorite = accepted.favorites.contains(id);
        let mut entries = Vec::new();
        if theme.variants == Variants::Both {
            entries.push(Entry::new(MenuPick::LightOnly, tr("Use for Light Mode Only")));
            entries.push(Entry::new(MenuPick::DarkOnly, tr("Use for Dark Mode Only")));
        }
        entries.push(Entry::new(MenuPick::Favorite(!favorite), tr(if favorite { "Remove from Favorites" } else { "Add to Favorites" })));
        if !id.is_builtin() {
            let in_use = !accepted.users(id).is_empty()
                || now.change.theme_light.as_ref() == Some(id)
                || now.change.theme_dark.as_ref() == Some(id);
            entries.push(Entry::separator());
            entries.push(Entry::new(MenuPick::Remove, tr("Remove…")).enabled(!in_use));
        }
        match Menu::context(tr("Theme"), &out.response).pick(ui, &entries).picked {
            Some(MenuPick::LightOnly) => now.change.theme_light = Some(id.clone()),
            Some(MenuPick::DarkOnly) => now.change.theme_dark = Some(id.clone()),
            Some(MenuPick::Favorite(on)) => action = Some(AppearanceAction::Favorite(id.clone(), on)),
            Some(MenuPick::Remove) => action = Some(AppearanceAction::Remove(id.clone())),
            None => {}
        }
    }
    action
}

#[derive(Clone, Copy)]
struct ThumbColors {
    panel: Color32,
    chrome: Color32,
    accent: Color32,
    text: Color32,
    border: Color32,
}

fn theme_preview_colors(def: &ThemeDef, prefer_dark: bool) -> ThumbColors {
    let mode = def.variants.mode_for(if prefer_dark { Mode::Dark } else { Mode::Light });
    let choice = SuiteChoice {
        theme_light: Some(def.id.clone()),
        theme_dark: Some(def.id.clone()),
        mode: Some(ModeChoice::from(mode)),
        ..SuiteChoice::default()
    };
    let sel = choice.with_defaults(&crate::appearance::defaults());
    let look = crate::appearance::resolve_look(&sel, SystemAppearance::default(), &mut |id| (id == &def.id).then(|| def.clone()));
    let t = look.tokens;
    ThumbColors { panel: t.panel, chrome: t.app_bar, accent: t.accent, text: t.text, border: t.border }
}

fn paint_theme_thumb(painter: &egui::Painter, rect: Rect, c: ThumbColors) {
    let r = CornerRadius::same(3);
    painter.rect_filled(rect, r, c.panel);
    let top = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + (rect.height() * 0.34).round()));
    painter.rect_filled(top, CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, c.chrome);
    let dot = pos2(rect.min.x + 5.0, rect.max.y - 6.0);
    painter.circle_filled(dot, 2.5, c.accent);
    let bar = Rect::from_min_size(pos2(rect.min.x + 10.0, rect.max.y - 7.5), vec2((rect.width() - 14.0).max(4.0), 3.0));
    painter.rect_filled(bar, 1.5, c.text);
    painter.rect_stroke(rect, r, Stroke::new(1.0, c.border), StrokeKind::Inside);
}

fn pick_row<T: craft_behavior::Value + 'static>(
    ui: &mut Ui,
    label: &str,
    key: &'static str,
    current: T,
    entries: &[Entry<T>],
    after: Option<String>,
    only: Option<String>,
) -> Option<T> {
    let mut picked = None;
    let field = Field::new(label.to_owned()).id_salt(key);
    let field = match only {
        Some(only) => field.trailing(move |ui, _| {
            Text::new(only.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
        }),
        None => field,
    };
    field.show(ui, |ui, _| {
        Row::new().show(ui, |ui, _| {
            picked = Select::new(Label::from(label.to_owned()), Bind::given(current.clone()), entries).id_salt(key).show(ui).value().cloned();
            if let Some(after) = &after {
                Text::new(after.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
            }
        });
    });
    picked
}

fn untouched_fields(own: &SuiteChoice, change: &SelectionChange) -> SuiteChoice {
    fn keep<T: Clone>(changed: &Option<T>, value: &Option<T>) -> Option<T> {
        if changed.is_some() { None } else { value.clone() }
    }
    SuiteChoice {
        theme_light: keep(&change.theme_light, &own.theme_light),
        theme_dark: keep(&change.theme_dark, &own.theme_dark),
        mode: keep(&change.mode, &own.mode),
        contrast: keep(&change.contrast, &own.contrast),
        motion: keep(&change.motion, &own.motion),
        size: keep(&change.size, &own.size),
        text_size: keep(&change.text_size, &own.text_size),
    }
}

fn fields_summary(choice: &SuiteChoice) -> String {
    let parts: Vec<&str> = [
        (choice.theme_light.is_some() || choice.theme_dark.is_some(), "theme"),
        (choice.mode.is_some(), "mode"),
        (choice.size.is_some(), "size"),
        (choice.text_size.is_some(), "text size"),
        (choice.contrast.is_some(), "contrast"),
        (choice.motion.is_some(), "motion"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect();
    match parts.as_slice() {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
