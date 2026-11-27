use super::{EvlogLensView, controls::*, theme::*};
use crate::{
    log::{self, Event},
    query::{CorrelationField, InspectorTab, TimelineKind},
};
use gpui_kit::{
    App, ClipboardItem, Context, Div, IntoElement, Role, SharedString, TestSupportExt as _,
    component::{
        ActiveTheme as _, Icon, IconName, h_flex,
        scroll::ScrollableElement as _,
        tab::{Tab, TabBar},
        v_flex,
    },
    div,
    prelude::*,
    px,
};

fn pair(title: &str, value: impl Into<SharedString>, cx: &App) -> Div {
    let mono_font = cx.theme().mono_font_family.clone();
    h_flex()
        .gap(px(12.))
        .py(px(4.))
        .items_start()
        .child(
            label(title.to_string(), 12., muted())
                .w(px(88.))
                .flex_none(),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(mono_font)
                .text_size(px(12.))
                .text_color(ink())
                .child(value.into()),
        )
}

fn render_fields(e: &Event, cx: &mut Context<EvlogLensView>) -> impl IntoElement {
    let mut out = v_flex()
        .gap(px(4.))
        .child(pair("Timestamp", e.field("timestamp"), cx))
        .child(pair(
            "Source",
            format!(
                "{}{}",
                e.file(),
                e.line().map(|n| format!(":{n}")).unwrap_or_default()
            ),
            cx,
        ))
        .child(pair("Message", e.field("message"), cx))
        .child(pair("Method", e.field("method"), cx))
        .child(pair("Path", e.field("path"), cx))
        .child(pair(
            "Status",
            e.status()
                .map(|n| n.to_string())
                .unwrap_or_else(|| "—".into()),
            cx,
        ))
        .child(pair("Duration", log::duration_label(e.duration()), cx));

    for field in [
        CorrelationField::Request,
        CorrelationField::Trace,
        CorrelationField::Session,
        CorrelationField::User,
    ] {
        let value = e.field(field.key());
        if value.is_empty() {
            continue;
        }
        let title = match field {
            CorrelationField::Request => "Request ID",
            CorrelationField::Trace => "Trace ID",
            CorrelationField::Session => "Session ID",
            CorrelationField::User => "User ID",
        };
        let v = value.clone();
        let mono_font = cx.theme().mono_font_family.clone();
        out = out.child(
            h_flex()
                .id(SharedString::from(format!("follow-{field}")))
                .test_support()
                .role(Role::Button)
                .aria_label(format!("Follow {field} {value}"))
                .gap(px(12.))
                .py(px(4.))
                .px(px(8.))
                .mx(px(-8.))
                .items_center()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|this| this.bg(hover_tint()))
                .child(label(title, 12., muted()).w(px(88.)).flex_none())
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.))
                        .items_center()
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_family(mono_font)
                                .text_size(px(12.))
                                .text_color(accent())
                                .child(value),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_color(muted())
                                .child(Icon::new(IconName::ExternalLink).size(px(12.))),
                        ),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.state.follow(field, v.clone());
                    this.refresh(window, cx);
                })),
        );
    }

    for (field, title, color) in [
        ("why", "Why it happened", warning_color()),
        ("fix", "Suggested fix", accent()),
    ] {
        if let Some(value) = e.value(field) {
            out = out.child(
                h_flex()
                    .mt(px(8.))
                    .rounded(px(8.))
                    .bg(raised())
                    .border_1()
                    .border_color(line())
                    .overflow_hidden()
                    .child(div().w(px(2.)).flex_none().bg(color.opacity(0.75)))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .p(px(12.))
                            .gap(px(4.))
                            .child(label(title, 12., color))
                            .child(label(
                                log::scalar(value).unwrap_or_else(|| value.to_string()),
                                13.,
                                ink(),
                            )),
                    ),
            );
        }
    }

    out
}

fn render_json_tree(
    view: &EvlogLensView,
    value: &serde_json::Value,
    prefix: &str,
    cx: &mut Context<EvlogLensView>,
) -> gpui_kit::AnyElement {
    let key = SharedString::from(format!("json-{prefix}"));
    let entries: Vec<(String, &serde_json::Value)> = match value {
        serde_json::Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v)).collect(),
        serde_json::Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v))
            .collect(),
        _ => {
            return mono(value.to_string(), 12., ink(), cx)
                .id(key)
                .test_support()
                .w_full()
                .into_any_element();
        }
    };

    let mono_font = cx.theme().mono_font_family.clone();
    let mut out = v_flex().id(key).test_support().gap(px(8.));

    for (name, v) in entries {
        let path = format!("{prefix}/{}", name.replace('~', "~0").replace('/', "~1"));
        if v.is_object() || v.is_array() {
            let collapsed = view.state.collapsed.contains(&path);
            let toggle_path = path.clone();
            let count = v
                .as_object()
                .map(|m| m.len())
                .or_else(|| v.as_array().map(|a| a.len()))
                .unwrap_or(0);
            let summary = format!(
                "{} {count} {}",
                if v.is_array() { "[" } else { "{" },
                if v.is_array() { "]" } else { "}" }
            );
            let mut group = v_flex().gap(px(4.)).child(
                h_flex()
                    .id(SharedString::from(format!("toggle-json-{path}")))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(format!("Toggle {name}"))
                    .w_full()
                    .py(px(2.))
                    .px(px(4.))
                    .mx(px(-4.))
                    .gap(px(8.))
                    .items_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|this| this.bg(hover_tint()))
                    .child(
                        div().flex_none().text_color(muted()).child(
                            Icon::new(if collapsed {
                                IconName::ChevronRight
                            } else {
                                IconName::ChevronDown
                            })
                            .size(px(12.)),
                        ),
                    )
                    .child(
                        div()
                            .font_family(mono_font.clone())
                            .text_size(px(12.))
                            .text_color(secondary_ink())
                            .child(name),
                    )
                    .child(
                        div()
                            .font_family(mono_font.clone())
                            .text_size(px(12.))
                            .text_color(muted())
                            .child(summary),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !this.state.collapsed.remove(&toggle_path) {
                            this.state.collapsed.insert(toggle_path.clone());
                        }
                        this.refresh(window, cx);
                    })),
            );
            if !collapsed {
                group = group.child(
                    div()
                        .pl(px(16.))
                        .border_l_1()
                        .border_color(line())
                        .child(render_json_tree(view, v, &path, cx)),
                );
            }
            out = out.child(group);
        } else {
            out = out.child(
                v_flex()
                    .gap(px(2.))
                    .child(mono(format!("{name}:"), 12., secondary_ink(), cx))
                    .child(
                        mono(
                            v.to_string(),
                            12.,
                            if v.is_string() { ink() } else { accent() },
                            cx,
                        )
                        .pl(px(12.)),
                    ),
            );
        }
    }

    out.into_any_element()
}

fn render_timeline(
    view: &EvlogLensView,
    i: usize,
    kind: TimelineKind,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let s = &view.state;
    let groups = s.workspace().timeline(i, kind);
    let subtitle = match kind {
        TimelineKind::Related => "Request / trace events · chronological",
        TimelineKind::Session => "Requests in this session · chronological",
    };

    let mut out = v_flex().gap(px(12.)).child(
        div()
            .id("timeline-subtitle")
            .test_support()
            .aria_label(subtitle)
            .text_size(px(12.))
            .text_color(muted())
            .child(subtitle),
    );

    for item in groups {
        let mut group = v_flex()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(bg())
            .border_1()
            .border_color(line());
        if let Some(group_label) = item.label {
            group = group.child(mono(group_label, 12., accent(), cx));
        }
        for j in item.events {
            let e = &s.workspace().events()[j];
            let message = e.field("message");
            let path = e.field("path");
            let is_current = s.selected == Some(j);
            group = group.child(
                v_flex()
                    .id(SharedString::from(format!("timeline-{j}")))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(format!("Inspect {message}"))
                    .gap(px(4.))
                    .p(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .border_1()
                    .border_color(if is_current {
                        accent_border()
                    } else {
                        bg().opacity(0.0)
                    })
                    .when(is_current, |this| this.bg(selected_surface()))
                    .hover(|this| this.bg(hover_tint()))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .items_center()
                            .child(mono(e.time(s.utc), 12., muted(), cx))
                            .child(severity_badge(
                                e.level().to_owned(),
                                level_color(e.level()),
                                cx,
                            )),
                    )
                    .child(label(message, 13., ink()))
                    .when(!path.is_empty(), |this| {
                        this.child(mono(path, 12., secondary_ink(), cx).truncate())
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.state.selected = Some(j);
                        this.refresh(window, cx);
                    })),
            );
        }
        out = out.child(group);
    }

    out
}

pub(super) fn render_inspector(
    view: &EvlogLensView,
    i: usize,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let s = &view.state;
    let e = &s.workspace().events()[i];
    let selected_tab_ix = InspectorTab::ALL
        .iter()
        .position(|&tab| tab == s.tab)
        .unwrap_or(0);

    let tabs = TabBar::new("inspector-tabs")
        .segmented()
        .selected_index(selected_tab_ix)
        .children(
            InspectorTab::ALL
                .into_iter()
                .map(|tab| Tab::new().label(tab.label()).aria_label(tab.label())),
        )
        .on_click(cx.listener(|this, ix: &usize, window, cx| {
            if let Some(&tab) = InspectorTab::ALL.get(*ix) {
                this.state.tab = tab;
                this.refresh(window, cx);
            }
        }));

    let body = match s.tab {
        InspectorTab::Json => render_json_tree(view, e.raw(), "", cx),
        InspectorTab::Timeline => {
            render_timeline(view, i, TimelineKind::Related, cx).into_any_element()
        }
        InspectorTab::Session => {
            render_timeline(view, i, TimelineKind::Session, cx).into_any_element()
        }
        InspectorTab::Fields => render_fields(e, cx).into_any_element(),
    };

    v_flex()
        .id("inspector")
        .test_support()
        .size_full()
        .min_h_0()
        .bg(panel())
        .border_l_1()
        .border_color(line())
        .child(
            h_flex()
                .h(px(48.))
                .px(px(16.))
                .flex_none()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(line())
                .child(heading("Event inspector", 14.))
                .child(
                    h_flex()
                        .gap(px(8.))
                        .items_center()
                        .child(
                            secondary_button("copy-json", "Copy", false, cx)
                                .h(px(28.))
                                .icon(Icon::new(IconName::Copy).size(px(14.)))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if let Some(event) = this.state.workspace().events().get(i) {
                                        let text = serde_json::to_string_pretty(event.raw())
                                            .expect("JSON values are serializable");
                                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                                        this.state.notice = "Event JSON copied".into();
                                        this.refresh(window, cx);
                                    }
                                })),
                        )
                        .child(keycap("Esc", cx))
                        .child(
                            icon_button("close-inspector", IconName::Close, "Close inspector", cx)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.state.selected = None;
                                    this.refresh(window, cx);
                                })),
                        ),
                ),
        )
        .child(
            v_flex()
                .p(px(16.))
                .gap(px(12.))
                .flex_none()
                .child(
                    h_flex()
                        .gap(px(8.))
                        .items_center()
                        .child(severity_badge(
                            e.level().to_owned(),
                            level_color(e.level()),
                            cx,
                        ))
                        .child(mono(e.time(s.utc), 12., muted(), cx)),
                )
                .child(heading(e.field("message"), 15.))
                .child(tabs),
        )
        .child(rule())
        .child(
            div()
                .id("detail-scroll")
                .test_support()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .child(
                    div()
                        .id("detail-scroll-inner")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&view.detail_scroll)
                        .child(div().p(px(16.)).child(body)),
                )
                .vertical_scrollbar(&view.detail_scroll),
        )
}
