use super::{EvlogLensView, branding::logo, controls::*, theme::*};
use crate::{log, query::SLOW_THRESHOLD_MS};
use gpui_kit::{
    Context, FontWeight, IntoElement, SharedString, TestSupportExt as _,
    component::{Icon, IconName, h_flex, scroll::ScrollableElement as _, v_flex},
    div,
    prelude::*,
    px,
};

pub(super) fn render_sidebar(
    view: &EvlogLensView,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let s = &view.state;
    let summaries = s.workspace().file_summaries();
    let utc = s.utc;
    let date = |value: Option<i64>| {
        value
            .and_then(chrono::DateTime::from_timestamp_millis)
            .map(|time| {
                if utc {
                    time.format("%Y-%m-%d %H:%M:%S").to_string()
                } else {
                    time.with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M:%S")
                        .to_string()
                }
            })
            .unwrap_or_else(|| "—".into())
    };

    let mut files = v_flex().gap(px(8.));
    for (i, name) in s.workspace().files().iter().enumerate() {
        let summary = &summaries[i];
        let summary_text = format!(
            "{} {} · {} import {}",
            summary.events,
            if summary.events == 1 {
                "event"
            } else {
                "events"
            },
            summary.issues,
            if summary.issues == 1 {
                "issue"
            } else {
                "issues"
            }
        );
        let from_text = if summary.first.is_some() {
            format!("From {}", date(summary.first))
        } else {
            "No dated events".into()
        };
        let to_text = if summary.last.is_some() {
            format!(
                "To {}{}",
                date(summary.last),
                if utc { " UTC" } else { " local" }
            )
        } else {
            String::new()
        };

        files = files.child(
            v_flex()
                .gap(px(4.))
                .child(
                    h_flex()
                        .gap(px(4.))
                        .items_center()
                        .child(div().flex_1().min_w_0().child(nav_item(
                            SharedString::from(format!("file-{i}")),
                            IconName::FileText,
                            name.clone(),
                            summary.events.to_string(),
                            s.filters.file == Some(i),
                            cx.listener(move |this, _, window, cx| {
                                this.state.filters.file = if this.state.filters.file == Some(i) {
                                    None
                                } else {
                                    Some(i)
                                };
                                this.refresh(window, cx);
                            }),
                            cx,
                        )))
                        .child(
                            icon_button(
                                SharedString::from(format!("remove-file-{i}")),
                                IconName::Close,
                                format!("Remove {name} from workspace"),
                                cx,
                            )
                            .tooltip("Remove from workspace only; original file stays on disk")
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.state.remove_file(i);
                                    this.refresh(window, cx);
                                },
                            )),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("file-summary-{i}")))
                        .test_support()
                        .aria_label(summary_text.clone())
                        .pl(px(32.))
                        .pr(px(8.))
                        .text_size(px(12.))
                        .text_color(if summary.issues > 0 {
                            warning_color()
                        } else {
                            muted()
                        })
                        .child(summary_text),
                )
                .child(
                    v_flex()
                        .pl(px(32.))
                        .pr(px(8.))
                        .gap(px(2.))
                        .child(
                            div()
                                .id(SharedString::from(format!("file-from-{i}")))
                                .test_support()
                                .aria_label(from_text.clone())
                                .text_size(px(12.))
                                .text_color(muted())
                                .child(from_text),
                        )
                        .when(!to_text.is_empty(), |this| {
                            this.child(label(to_text, 12., muted()))
                        }),
                ),
        );
    }

    let mut views = v_flex().gap(px(4.));
    for (i, v) in s.views.iter().enumerate() {
        views = views.child(
            h_flex()
                .gap(px(4.))
                .items_center()
                .child(div().flex_1().min_w_0().child(nav_item(
                    SharedString::from(format!("view-{i}")),
                    IconName::BookOpen,
                    v.name.clone(),
                    "",
                    false,
                    cx.listener(move |this, _, window, cx| {
                        this.state.load_view(i);
                        this.refresh(window, cx);
                    }),
                    cx,
                )))
                .child(
                    icon_button(
                        SharedString::from(format!("delete-view-{i}")),
                        IconName::Close,
                        format!("Delete view {}", v.name),
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.state.delete_view(i);
                        this.refresh(window, cx);
                    })),
                ),
        );
    }

    let totals = s.workspace().totals();
    let files_footer = if s.workspace().files().is_empty() {
        "No files imported".to_string()
    } else {
        format!(
            "{} local {}",
            s.workspace().files().len(),
            if s.workspace().files().len() == 1 {
                "source"
            } else {
                "sources"
            }
        )
    };

    let sections = v_flex()
        .pb(px(16.))
        .child(section_heading("Workspace").px(px(8.)).mb(px(8.)))
        .child(
            v_flex()
                .gap(px(4.))
                .child(nav_item(
                    "all-events",
                    IconName::Inbox,
                    "All events",
                    s.workspace().events().len().to_string(),
                    !s.query_active(),
                    cx.listener(|this, _, window, cx| {
                        this.state.reset();
                        this.refresh(window, cx);
                    }),
                    cx,
                ))
                .child(nav_item(
                    "errors",
                    IconName::CircleAlert,
                    "Errors & fatal",
                    totals.errors.to_string(),
                    s.filters.level == "errors",
                    cx.listener(|this, _, window, cx| {
                        this.state.reset();
                        this.state.filters.level = "errors".into();
                        this.refresh(window, cx);
                    }),
                    cx,
                ))
                .child(nav_item(
                    "warnings",
                    IconName::TriangleAlert,
                    "Warnings",
                    totals.warnings.to_string(),
                    s.filters.level == "warn",
                    cx.listener(|this, _, window, cx| {
                        this.state.reset();
                        this.state.filters.level = "warn".into();
                        this.refresh(window, cx);
                    }),
                    cx,
                ))
                .child(nav_item(
                    "slow",
                    IconName::Loader,
                    "Slow requests",
                    format!("≥ {}", log::duration_label(Some(SLOW_THRESHOLD_MS))),
                    s.filters.slow,
                    cx.listener(|this, _, window, cx| {
                        this.state.reset();
                        this.state.filters.slow = true;
                        this.refresh(window, cx);
                    }),
                    cx,
                ))
                .child(nav_item(
                    "server-errors",
                    IconName::Network,
                    "Server errors",
                    "5xx",
                    s.filters.status == 5,
                    cx.listener(|this, _, window, cx| {
                        this.state.reset();
                        this.state.filters.status = 5;
                        this.refresh(window, cx);
                    }),
                    cx,
                )),
        )
        .child(
            section_heading("Source files")
                .px(px(8.))
                .mt(px(24.))
                .mb(px(8.)),
        )
        .child(files)
        .child(label(files_footer, 12., muted()).px(px(8.)).mt(px(4.)))
        .child(
            section_heading("Saved views")
                .px(px(8.))
                .mt(px(24.))
                .mb(px(8.)),
        )
        .child(views)
        .when(s.views.is_empty(), |this| {
            this.child(label("Save a filter to reuse it", 12., muted()).px(px(8.)))
        });

    v_flex()
        .id("sidebar")
        .w(px(256.))
        .h_full()
        .min_h_0()
        .flex_none()
        .bg(sidebar_surface())
        .border_r_1()
        .border_color(line())
        .p(px(16.))
        .gap(px(16.))
        .child(
            h_flex()
                .h(px(40.))
                .gap(px(12.))
                .items_center()
                .child(logo("sidebar-logo", 32.))
                .child(
                    v_flex()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ink())
                                .child("Evlog Lens"),
                        )
                        .child(label("Local log workspace", 12., muted())),
                ),
        )
        .child(rule())
        .child(
            div()
                .id("sidebar-scroll")
                .test_support()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .child(
                    div()
                        .id("sidebar-scroll-inner")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&view.sidebar_scroll)
                        .child(sections),
                )
                .vertical_scrollbar(&view.sidebar_scroll),
        )
        .when(!s.workspace().events().is_empty(), |this| {
            this.child(rule()).child(
                secondary_button("sample-sidebar", "Reload sample incident", false, cx)
                    .icon(Icon::new(IconName::SquareTerminal).size(px(14.)))
                    .w_full()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.sample();
                        this.refresh(window, cx);
                    })),
            )
        })
}
