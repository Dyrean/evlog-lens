use super::theme::*;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, Hsla, IntoElement, MouseButton, Role,
    SharedString, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Icon, IconName, Sizable as _,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        h_flex,
    },
    div,
    prelude::*,
    px,
};

/// Off-white high-contrast primary action (used once per screen).
pub(super) fn primary_button(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let variant = ButtonCustomVariant::new(cx)
        .color(ink())
        .foreground(bg())
        .hover(hex_color("#ffffff"))
        .active(hex_color("#dcdce0"))
        .shadow(false);
    Button::new(id)
        .small()
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .custom(variant)
        .label(title)
}

/// Quiet secondary control on the raised graphite surface with an 8% hairline.
pub(super) fn secondary_button(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    active: bool,
    cx: &App,
) -> Button {
    let variant = if active {
        ButtonCustomVariant::new(cx)
            .color(active_surface())
            .foreground(accent())
            .hover(hex_color("#282b35"))
            .active(hex_color("#2d313d"))
            .shadow(false)
    } else {
        ButtonCustomVariant::new(cx)
            .color(raised())
            .foreground(ink())
            .hover(active_surface())
            .active(hex_color("#282b34"))
            .shadow(false)
    };
    Button::new(id)
        .small()
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .custom(variant)
        .label(title)
        .border_1()
        .border_color(if active { accent_border() } else { line() })
}

/// Compact ghost icon button for close, remove, and dismiss controls.
pub(super) fn icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    aria_label: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let variant = ButtonCustomVariant::new(cx)
        .color(bg().opacity(0.0))
        .foreground(muted())
        .hover(hover_tint())
        .active(active_surface())
        .shadow(false);
    Button::new(id)
        .small()
        .w(px(28.))
        .h(px(28.))
        .rounded(px(6.))
        .custom(variant)
        .icon(Icon::new(icon).size(px(14.)))
        .accessibility_label(aria_label)
}

/// Keycap-style interactive query token (Evlog Lens signature detail).
pub(super) fn keycap_button(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    active: bool,
    cx: &App,
) -> Button {
    let variant = if active {
        ButtonCustomVariant::new(cx)
            .color(active_surface())
            .foreground(accent())
            .hover(hex_color("#282b35"))
            .active(hex_color("#2d313d"))
            .shadow(false)
    } else {
        ButtonCustomVariant::new(cx)
            .color(panel())
            .foreground(secondary_ink())
            .hover(raised())
            .active(active_surface())
            .shadow(false)
    };
    let mono_font = cx.theme().mono_font_family.clone();
    Button::new(id)
        .xsmall()
        .h(px(24.))
        .px(px(8.))
        .rounded(px(6.))
        .font_family(mono_font)
        .custom(variant)
        .label(title)
        .border_1()
        .border_color(if active { accent_border() } else { line() })
}

/// Non-interactive keyboard hint keycap (e.g. `Esc`).
pub(super) fn keycap(value: impl Into<SharedString>, cx: &App) -> Div {
    let mono_font = cx.theme().mono_font_family.clone();
    div()
        .h(px(20.))
        .px(px(6.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(raised())
        .border_1()
        .border_color(line())
        .font_family(mono_font)
        .text_size(px(11.))
        .text_color(muted())
        .child(value.into())
}

/// Aligned sidebar navigation row: fixed 16px icon column, 8px gap, right-aligned mono count.
pub(super) fn nav_item(
    id: impl Into<ElementId>,
    icon: IconName,
    title: impl Into<SharedString>,
    count: impl Into<SharedString>,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let title = title.into();
    let count = count.into();
    let mono_font = cx.theme().mono_font_family.clone();

    h_flex()
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(title.clone())
        .w_full()
        .h(px(32.))
        .px(px(8.))
        .gap(px(8.))
        .items_center()
        .rounded(px(8.))
        .cursor_pointer()
        .border_1()
        .border_color(if active {
            line_strong()
        } else {
            bg().opacity(0.0)
        })
        .when(active, |this| this.bg(active_surface()))
        .hover(|this| {
            this.bg(if active {
                active_surface()
            } else {
                hover_tint()
            })
        })
        .child(
            div()
                .w(px(16.))
                .h(px(16.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .text_color(if active { ink() } else { muted() })
                .child(Icon::new(icon).size(px(14.))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(13.))
                .font_weight(if active {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active { ink() } else { secondary_ink() })
                .child(title),
        )
        .when(!count.is_empty(), |this| {
            this.child(
                div()
                    .flex_none()
                    .font_family(mono_font)
                    .text_size(px(12.))
                    .text_color(if active { secondary_ink() } else { muted() })
                    .child(count),
            )
        })
        .on_click(on_click)
}

/// Quiet semantic severity tag (sentence-style mono, 6px radius, 12% tint).
pub(super) fn severity_badge(value: impl Into<SharedString>, color: Hsla, cx: &App) -> Div {
    let mono_font = cx.theme().mono_font_family.clone();
    div()
        .h(px(20.))
        .px(px(6.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(color.opacity(0.12))
        .font_family(mono_font)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .child(value.into())
}

pub(super) fn clickable_severity_badge(
    id: impl Into<ElementId>,
    value: impl Into<SharedString>,
    aria_label: impl Into<SharedString>,
    color: Hsla,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let mono_font = cx.theme().mono_font_family.clone();
    div()
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(aria_label.into())
        .h(px(20.))
        .px(px(6.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .bg(color.opacity(0.12))
        .hover(|this| this.bg(color.opacity(0.20)))
        .cursor_pointer()
        .font_family(mono_font)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .child(value.into())
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(on_click)
}

pub(super) fn heading(value: impl Into<SharedString>, size: f32) -> Div {
    div()
        .text_size(px(size))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink())
        .child(value.into())
}

pub(super) fn section_heading(value: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(muted())
        .child(value.into())
}

pub(super) fn label(value: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    div()
        .text_size(px(size))
        .text_color(color)
        .child(value.into())
}

pub(super) fn mono(value: impl Into<SharedString>, size: f32, color: Hsla, cx: &App) -> Div {
    let mono_font = cx.theme().mono_font_family.clone();
    div()
        .font_family(mono_font)
        .text_size(px(size))
        .text_color(color)
        .child(value.into())
}

pub(super) fn rule() -> Div {
    div().w_full().h(px(1.)).flex_none().bg(line())
}
