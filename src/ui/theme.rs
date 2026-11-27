use gpui_kit::{
    App, Hsla,
    component::{Theme, ThemeMode},
    rgb,
};

// Keep the existing brand mark hex constants for SVG export parity.
pub(super) const ACCENT_HEX: &str = "#b5afff";
pub(super) const MINT_HEX: &str = "#71e1d0";
pub(super) const LOGO_TILE_HEX: &str = "#202541";

pub(super) fn hex_color(hex: &str) -> Hsla {
    let raw = hex.strip_prefix('#').unwrap_or(hex);
    let value = u32::from_str_radix(raw, 16).expect("valid 6-digit hex palette color");
    rgb(value).into()
}

// Neutral Graphite surface ramp (unslop dark graphite tokens).
pub(super) fn bg() -> Hsla {
    hex_color("#0e0f12")
}

pub(super) fn sidebar_surface() -> Hsla {
    hex_color("#111216")
}

pub(super) fn panel() -> Hsla {
    hex_color("#15161a")
}

pub(super) fn raised() -> Hsla {
    hex_color("#1c1e24")
}

pub(super) fn active_surface() -> Hsla {
    hex_color("#22252d")
}

pub(super) fn selected_surface() -> Hsla {
    hex_color("#1e2029")
}

// Quiet hairlines derived from primary ink at 8% and 14% opacity.
pub(super) fn line() -> Hsla {
    ink().opacity(0.08)
}

pub(super) fn line_strong() -> Hsla {
    ink().opacity(0.14)
}

// Three text roles on the graphite ramp.
pub(super) fn ink() -> Hsla {
    hex_color("#ededef")
}

pub(super) fn secondary_ink() -> Hsla {
    hex_color("#a1a4ad")
}

pub(super) fn muted() -> Hsla {
    hex_color("#767a86")
}

// Single restrained brand accent (used sparingly for active selection and key readouts).
pub(super) fn accent() -> Hsla {
    hex_color("#a9a2ff")
}

pub(super) fn accent_border() -> Hsla {
    accent().opacity(0.36)
}

// Semantic signal colors, toned to sit calmly on graphite.
pub(super) fn error_color() -> Hsla {
    hex_color("#f06c71")
}

pub(super) fn error_bar() -> Hsla {
    hex_color("#e5484d")
}

pub(super) fn warning_color() -> Hsla {
    hex_color("#e5a54b")
}

pub(super) fn info_color() -> Hsla {
    hex_color("#7da6f5")
}

pub(super) fn ok_color() -> Hsla {
    hex_color("#4cc38a")
}

pub(super) fn histogram_neutral() -> Hsla {
    hex_color("#303440")
}

pub(super) fn hover_tint() -> Hsla {
    ink().opacity(0.05)
}

pub(super) fn level_color(level: &str) -> Hsla {
    match level {
        "error" | "fatal" => error_color(),
        "warn" => warning_color(),
        "info" => info_color(),
        _ => secondary_ink(),
    }
}

pub(crate) fn apply_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        theme.font_family = "Inter".into();
        theme.mono_font_family = "IBM Plex Mono".into();

        let c = &mut theme.colors;
        c.background = bg();
        c.foreground = ink();
        c.border = line();
        c.input = line_strong();
        c.ring = accent();
        c.caret = ink();
        c.selection = active_surface();

        // Off-white primary action on dark graphite.
        c.primary = ink();
        c.primary_hover = hex_color("#ffffff");
        c.primary_active = hex_color("#dcdce0");
        c.primary_foreground = bg();

        c.secondary = raised();
        c.secondary_hover = active_surface();
        c.secondary_active = hex_color("#282b34");
        c.secondary_foreground = ink();

        c.accent = active_surface();
        c.accent_foreground = ink();
        c.muted = panel();
        c.muted_foreground = muted();

        c.popover = panel();
        c.popover_foreground = ink();
        c.group_box = panel();
        c.group_box_foreground = ink();

        c.sidebar = sidebar_surface();
        c.sidebar_foreground = ink();
        c.sidebar_border = line();
        c.sidebar_accent = active_surface();
        c.sidebar_accent_foreground = ink();
        c.sidebar_primary = active_surface();
        c.sidebar_primary_foreground = ink();

        c.table = bg();
        c.table_even = bg();
        c.table_head = sidebar_surface();
        c.table_head_foreground = muted();
        c.table_foot = sidebar_surface();
        c.table_foot_foreground = muted();
        c.table_hover = hex_color("#16181e");
        c.table_active = selected_surface();
        c.table_active_border = accent_border();
        c.table_row_border = line();

        c.list = sidebar_surface();
        c.list_head = panel();
        c.list_even = sidebar_surface();
        c.list_hover = hover_tint();
        c.list_active = active_surface();
        c.list_active_border = line_strong();

        c.tab_bar = sidebar_surface();
        c.tab_bar_segmented = bg();
        c.tab = panel();
        c.tab_foreground = secondary_ink();
        c.tab_active = raised();
        c.tab_active_foreground = ink();

        c.title_bar = bg();
        c.title_bar_border = line();
        c.status_bar = bg();
        c.status_bar_border = line();

        c.danger = error_bar();
        c.danger_foreground = ink();
        c.warning = warning_color();
        c.warning_foreground = bg();
        c.info = info_color();
        c.info_foreground = bg();
        c.success = ok_color();
        c.success_foreground = bg();
        c.link = accent();
        c.link_hover = ink();
        c.link_active = accent();
        c.drag_border = accent();
        c.drop_target = active_surface().opacity(0.6);

        c.scrollbar = bg().opacity(0.0);
        c.scrollbar_thumb = ink().opacity(0.14);
        c.scrollbar_thumb_hover = ink().opacity(0.26);
    });
}
