use super::{EvlogLensView, branding::logo, controls::*, theme::*};
use crate::{log, query::SLOW_THRESHOLD_MS};
use gpui_kit::{
    App, Context, Div, ExternalPaths, FontWeight, Hsla, IntoElement, MouseButton, Role,
    SharedString, Stateful, TestSupportExt as _, TextAlign, WeakEntity, Window,
    component::{
        ActiveTheme as _, Icon, IconName, Sizable as _, Size, h_flex,
        input::Input,
        table::{Column, ColumnSort, DataTable, TableDelegate, TableState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};

pub(super) struct EventTableDelegate {
    view: WeakEntity<EvlogLensView>,
    columns: Vec<Column>,
}

impl EventTableDelegate {
    pub(super) fn new(view: WeakEntity<EvlogLensView>) -> Self {
        Self {
            view,
            columns: vec![
                Column::new("time", "Time")
                    .width(px(112.))
                    .min_width(px(96.))
                    .descending()
                    .movable(false),
                Column::new("level", "Level")
                    .width(px(72.))
                    .min_width(px(64.))
                    .movable(false),
                Column::new("method", "Method")
                    .width(px(64.))
                    .min_width(px(56.))
                    .movable(false),
                Column::new("event", "Event")
                    .width(px(416.))
                    .min_width(px(192.))
                    .movable(false),
                Column::new("status", "Status")
                    .width(px(64.))
                    .min_width(px(56.))
                    .text_right()
                    .movable(false),
                Column::new("duration", "Duration")
                    .width(px(80.))
                    .min_width(px(68.))
                    .text_right()
                    .movable(false),
            ],
        }
    }

    pub(super) fn set_ascending(&mut self, ascending: bool) {
        if let Some(col) = self.columns.first_mut() {
            col.sort = Some(if ascending {
                ColumnSort::Ascending
            } else {
                ColumnSort::Descending
            });
        }
    }

    fn event_id(&self, row_ix: usize, cx: &App) -> Option<usize> {
        self.view
            .upgrade()
            .and_then(|v| v.read(cx).cached_ids.get(row_ix).copied())
    }
}

impl TableDelegate for EventTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, cx: &App) -> usize {
        self.view
            .upgrade()
            .map(|v| v.read(cx).cached_ids.len())
            .unwrap_or(0)
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        if col_ix == 0 {
            let current = matches!(self.columns[0].sort, Some(ColumnSort::Ascending));
            let ascending = match sort {
                ColumnSort::Ascending => true,
                ColumnSort::Descending => false,
                ColumnSort::Default => !current,
            };
            self.set_ascending(ascending);
            if let Some(view) = self.view.upgrade() {
                view.update(cx, |view, cx| {
                    view.state.ascending = ascending;
                    view.refresh(window, cx);
                });
            }
        }
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let col = &self.columns[col_ix];
        let mut cell = div()
            .w_full()
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted())
            .child(col.name.clone());
        if col.align == TextAlign::Right {
            cell = cell.text_right();
        }
        cell
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        let Some(view) = self.view.upgrade() else {
            return div().id(("event-row", row_ix));
        };
        let state = &view.read(cx).state;
        let Some(event_id) = view.read(cx).cached_ids.get(row_ix).copied() else {
            return div().id(("event-row", row_ix));
        };
        let selected = state.selected == Some(event_id);
        let e = &state.workspace().events()[event_id];
        let row_label = format!("{} {} {}", e.time(state.utc), e.level(), e.field("message"));

        div()
            .id(SharedString::from(format!("event-{event_id}")))
            .aria_label(row_label)
            .when(selected, |this| this.bg(selected_surface()))
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        let view = self.view.upgrade()?;
        let event_id = view.read(cx).cached_ids.get(row_ix).copied()?;
        let state = &view.read(cx).state;
        let e = &state.workspace().events()[event_id];
        let text = match col_ix {
            0 => e.time(state.utc),
            1 => e.level().to_owned(),
            2 => e.field("method"),
            3 => {
                let path = e.field("path");
                if path.is_empty() {
                    e.field("message")
                } else {
                    format!("{path} {}", e.field("message"))
                }
            }
            4 => e
                .status()
                .map(|n| n.to_string())
                .unwrap_or_else(|| "—".into()),
            5 => log::duration_label(e.duration()),
            _ => return None,
        };
        Some(text.into())
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let Some(view) = self.view.upgrade() else {
            return div().into_any_element();
        };
        let Some(event_id) = self.event_id(row_ix, cx) else {
            return div().into_any_element();
        };
        let (time, level, method, path, message, status, duration, selected) = {
            let state = &view.read(cx).state;
            let e = &state.workspace().events()[event_id];
            (
                e.time(state.utc),
                e.level().to_owned(),
                e.field("method"),
                e.field("path"),
                e.field("message"),
                e.status(),
                e.duration(),
                state.selected == Some(event_id),
            )
        };
        let mono_font = cx.theme().mono_font_family.clone();

        match col_ix {
            0 => h_flex()
                .size_full()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(2.))
                        .h(px(24.))
                        .flex_none()
                        .rounded(px(1.))
                        .when(selected, |this| this.bg(accent())),
                )
                .child(mono(time, 12., if selected { ink() } else { muted() }, cx).truncate())
                .into_any_element(),
            1 => {
                let filter_level = level.clone();
                let view_handle = self.view.clone();
                h_flex()
                    .size_full()
                    .items_center()
                    .child(clickable_severity_badge(
                        SharedString::from(format!("filter-level-{event_id}")),
                        level.clone(),
                        format!("Filter level {level}"),
                        level_color(&level),
                        move |_, window, cx| {
                            cx.stop_propagation();
                            if let Some(view) = view_handle.upgrade() {
                                let level = filter_level.clone();
                                view.update(cx, |view, cx| {
                                    view.state.filters.level = level;
                                    view.refresh(window, cx);
                                });
                            }
                        },
                        cx,
                    ))
                    .into_any_element()
            }
            2 => h_flex()
                .size_full()
                .items_center()
                .child(
                    mono(
                        if method.is_empty() {
                            "—".into()
                        } else {
                            method
                        },
                        12.,
                        secondary_ink(),
                        cx,
                    )
                    .truncate(),
                )
                .into_any_element(),
            3 => {
                if path.is_empty() {
                    h_flex()
                        .size_full()
                        .items_center()
                        .min_w_0()
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(ink())
                                .child(message),
                        )
                        .into_any_element()
                } else {
                    v_flex()
                        .size_full()
                        .justify_center()
                        .min_w_0()
                        .gap(px(2.))
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .font_family(mono_font)
                                .text_size(px(12.))
                                .text_color(ink())
                                .child(path),
                        )
                        .when(!message.is_empty(), |this| {
                            this.child(
                                div()
                                    .w_full()
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(secondary_ink())
                                    .child(message),
                            )
                        })
                        .into_any_element()
                }
            }
            4 => {
                let text = status
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "—".to_string());
                let color = if status.is_some_and(|n| n >= 500) {
                    error_color()
                } else if status.is_some_and(|n| n >= 400) {
                    warning_color()
                } else {
                    secondary_ink()
                };
                if let Some(code) = status {
                    let view_handle = self.view.clone();
                    h_flex()
                        .size_full()
                        .items_center()
                        .justify_end()
                        .child(
                            div()
                                .id(SharedString::from(format!("filter-status-{event_id}")))
                                .test_support()
                                .role(Role::Button)
                                .aria_label(format!("Filter status {code}"))
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(px(6.))
                                .cursor_pointer()
                                .hover(|this| this.bg(active_surface()))
                                .font_family(mono_font)
                                .text_size(px(12.))
                                .text_color(color)
                                .child(text)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    if let Some(view) = view_handle.upgrade() {
                                        view.update(cx, |view, cx| {
                                            view.state.filters.status = code;
                                            view.refresh(window, cx);
                                        });
                                    }
                                }),
                        )
                        .into_any_element()
                } else {
                    h_flex()
                        .size_full()
                        .items_center()
                        .justify_end()
                        .child(mono(text, 12., muted(), cx))
                        .into_any_element()
                }
            }
            5 => {
                let color = if duration.is_some_and(|d| d >= SLOW_THRESHOLD_MS) {
                    warning_color()
                } else if duration.is_some() {
                    secondary_ink()
                } else {
                    muted()
                };
                h_flex()
                    .size_full()
                    .items_center()
                    .justify_end()
                    .child(mono(log::duration_label(duration), 12., color, cx))
                    .into_any_element()
            }
            _ => div().into_any_element(),
        }
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let view_handle = self.view.clone();
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .py(px(48.))
            .child(heading("No matching events", 16.))
            .child(label(
                "Adjust the query or clear active filters to show all imported logs",
                13.,
                secondary_ink(),
            ))
            .child(
                secondary_button("empty-reset", "Clear filters", false, cx).on_click(
                    move |_, window, cx| {
                        if let Some(view) = view_handle.upgrade() {
                            view.update(cx, |view, cx| {
                                view.state.reset();
                                view.refresh(window, cx);
                            });
                        }
                    },
                ),
            )
    }
}

fn preview_json_line(key: &str, value: &str, value_color: Hsla, cx: &App) -> Div {
    h_flex()
        .gap(px(8.))
        .child(mono(format!("  \"{key}\":"), 12., muted(), cx))
        .child(mono(value.to_string(), 12., value_color, cx))
}

pub(super) fn render_welcome(
    view: &EvlogLensView,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let s = &view.state;

    let left_column = v_flex()
        .flex_1()
        .min_w(px(320.))
        .gap(px(20.))
        .child(
            h_flex()
                .gap(px(12.))
                .items_center()
                .child(logo("welcome-logo", 40.))
                .child(mono("JSON · JSONL · NDJSON", 12., muted(), cx)),
        )
        .child(
            v_flex()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(32.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ink())
                        .child("Inspect structured logs locally"),
                )
                .child(
                    div()
                        .max_w(px(420.))
                        .text_size(px(14.))
                        .text_color(secondary_ink())
                        .child("Search requests, isolate failed responses, and trace sessions on this machine"),
                ),
        )
        .child(
            h_flex()
                .gap(px(12.))
                .items_center()
                .child(
                    primary_button("import-welcome", "Import files", cx)
                        .h(px(36.))
                        .px(px(16.))
                        .icon(Icon::new(IconName::Plus).size(px(14.)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.choose_import_files(window, cx);
                        })),
                )
                .child(
                    secondary_button("sample", "Open sample incident", false, cx)
                        .h(px(36.))
                        .px(px(16.))
                        .icon(Icon::new(IconName::SquareTerminal).size(px(14.)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state.sample();
                            this.refresh(window, cx);
                        })),
                ),
        )
        .when(s.has_saved_session(), |this| {
            this.child(
                h_flex()
                    .gap(px(8.))
                    .pt(px(4.))
                    .child(
                        secondary_button("restore", "Restore saved session", false, cx).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.state.restore();
                                this.refresh(window, cx);
                            }),
                        ),
                    )
                    .child(
                        secondary_button("delete-session-welcome", "Delete saved session", false, cx)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.state.delete_session();
                                this.refresh(window, cx);
                            })),
                    ),
            )
        });

    let right_capture_sheet = v_flex()
        .id("drop-zone")
        .test_support()
        .flex_1()
        .min_w(px(360.))
        .max_w(px(520.))
        .rounded(px(12.))
        .bg(panel())
        .border_1()
        .border_color(line_strong())
        .p(px(20.))
        .gap(px(16.))
        .drag_over::<ExternalPaths>(|style, _, _, _| {
            style.bg(active_surface()).border_color(accent())
        })
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    h_flex()
                        .gap(px(8.))
                        .items_center()
                        .child(
                            div()
                                .text_color(secondary_ink())
                                .child(Icon::new(IconName::FolderOpen).size(px(16.))),
                        )
                        .child(heading("Drop log files here", 14.)),
                )
                .child(label("Multiple files", 12., muted())),
        )
        .child(rule())
        .child(
            v_flex()
                .p(px(12.))
                .gap(px(4.))
                .rounded(px(8.))
                .bg(bg())
                .border_1()
                .border_color(line())
                .child(mono("{", 12., muted(), cx))
                .child(preview_json_line(
                    "timestamp",
                    "\"2026-11-06T10:20:03.200Z\",",
                    secondary_ink(),
                    cx,
                ))
                .child(preview_json_line("level", "\"error\",", error_color(), cx))
                .child(preview_json_line("method", "\"POST\",", ink(), cx))
                .child(preview_json_line("path", "\"/api/checkout\",", ink(), cx))
                .child(preview_json_line("status", "503,", error_color(), cx))
                .child(preview_json_line("duration", "3200,", warning_color(), cx))
                .child(preview_json_line("requestId", "\"req-011\"", accent(), cx))
                .child(mono("}", 12., muted(), cx)),
        )
        .child(
            v_flex()
                .gap(px(8.))
                .child(label("Filter with query predicates", 12., muted()))
                .child(
                    h_flex()
                        .gap(px(8.))
                        .flex_wrap()
                        .child(keycap("status:503", cx))
                        .child(keycap("duration>1000", cx))
                        .child(keycap("request:req-011", cx))
                        .child(keycap("\"connection refused\"", cx)),
                ),
        );

    h_flex()
        .flex_1()
        .size_full()
        .items_center()
        .justify_center()
        .px(px(48.))
        .py(px(32.))
        .child(
            h_flex()
                .w_full()
                .max_w(px(1024.))
                .gap(px(48.))
                .items_center()
                .child(left_column)
                .child(right_capture_sheet),
        )
}

#[derive(Clone, Copy, Default)]
pub(super) struct HistogramBucket {
    pub(super) total: usize,
    pub(super) warnings: usize,
    pub(super) errors: usize,
}

pub(super) fn build_histogram(
    events: &[crate::log::Event],
    ids: &[usize],
    bucket_count: usize,
) -> (Vec<HistogramBucket>, Option<(i64, i64)>) {
    let mut min_ts: Option<i64> = None;
    let mut max_ts: Option<i64> = None;
    for &id in ids {
        if let Some(ts) = events[id].timestamp() {
            min_ts = Some(min_ts.map_or(ts, |m| m.min(ts)));
            max_ts = Some(max_ts.map_or(ts, |m| m.max(ts)));
        }
    }
    let Some((start, end)) = min_ts.zip(max_ts) else {
        return (vec![HistogramBucket::default(); bucket_count], None);
    };
    let mut buckets = vec![HistogramBucket::default(); bucket_count];
    let span = (end as f64 - start as f64).max(1.0);
    for &id in ids {
        let e = &events[id];
        let Some(ts) = e.timestamp() else {
            continue;
        };
        let ratio = ((ts as f64 - start as f64) / span).clamp(0.0, 1.0);
        let idx = ((ratio * (bucket_count - 1) as f64).round() as usize).min(bucket_count - 1);
        let bucket = &mut buckets[idx];
        bucket.total += 1;
        if e.is_error() {
            bucket.errors += 1;
        } else if e.level() == "warn" {
            bucket.warnings += 1;
        }
    }
    (buckets, Some((start, end)))
}

fn format_short_time(ms: i64, utc: bool) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|time| {
            if utc {
                time.format("%H:%M:%S UTC").to_string()
            } else {
                time.with_timezone(&chrono::Local)
                    .format("%H:%M:%S")
                    .to_string()
            }
        })
        .unwrap_or_else(|| "—".into())
}

fn telemetry_cell(title: &str, value: String, color: Hsla, cx: &App) -> Div {
    v_flex()
        .flex_1()
        .min_w(px(96.))
        .gap(px(4.))
        .child(label(title.to_string(), 12., muted()))
        .child(
            mono(value, 18., color, cx)
                .font_weight(FontWeight::MEDIUM)
                .truncate(),
        )
}

pub(super) fn render_overview(
    view: &EvlogLensView,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let s = &view.state;
    let stats = &view.cached_stats;
    let buckets = &view.cached_histogram;
    let range = view.cached_time_range;
    let max_total = buckets.iter().map(|b| b.total).max().unwrap_or(0).max(1);
    let max_bar_h = 44.0_f32;

    let bars = h_flex()
        .w_full()
        .h(px(max_bar_h))
        .gap(px(4.))
        .items_end()
        .children(buckets.iter().copied().map(|bucket| {
            if bucket.total == 0 {
                return div().flex_1().h(px(2.)).rounded_t(px(1.)).bg(line());
            }
            let min_stack = match (bucket.errors > 0, bucket.warnings > 0) {
                (true, true) => 6.0,
                _ => 4.0,
            };
            let total_h = ((bucket.total as f32 / max_total as f32) * max_bar_h).max(min_stack);
            let err_h = if bucket.errors > 0 {
                ((bucket.errors as f32 / bucket.total as f32) * total_h)
                    .max(3.0)
                    .min(total_h)
            } else {
                0.0
            };
            let warn_h = if bucket.warnings > 0 {
                ((bucket.warnings as f32 / bucket.total as f32) * total_h)
                    .max(3.0)
                    .min((total_h - err_h).max(0.0))
            } else {
                0.0
            };
            let neutral_h = (total_h - err_h - warn_h).max(0.0);

            v_flex()
                .flex_1()
                .h(px(total_h))
                .justify_end()
                .rounded_t(px(2.))
                .overflow_hidden()
                .when(err_h > 0.0, |this| {
                    this.child(div().w_full().h(px(err_h)).bg(error_bar()))
                })
                .when(warn_h > 0.0, |this| {
                    this.child(div().w_full().h(px(warn_h)).bg(warning_color()))
                })
                .when(neutral_h > 0.0, |this| {
                    this.child(div().w_full().h(px(neutral_h)).bg(histogram_neutral()))
                })
        }));

    let (start_label, end_label) = match range {
        Some((start, end)) if start == end => (format_short_time(start, s.utc), String::new()),
        Some((start, end)) => (
            format_short_time(start, s.utc),
            format_short_time(end, s.utc),
        ),
        None => ("No dated events".to_string(), String::new()),
    };

    let histogram_panel = v_flex()
        .id("activity-histogram")
        .test_support()
        .flex_1()
        .min_w(px(280.))
        .p(px(16.))
        .gap(px(8.))
        .rounded(px(12.))
        .bg(panel())
        .border_1()
        .border_color(line())
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(label("Event activity", 12., secondary_ink()))
                .child(
                    h_flex()
                        .gap(px(12.))
                        .items_center()
                        .child(
                            h_flex()
                                .gap(px(4.))
                                .items_center()
                                .child(div().w(px(6.)).h(px(6.)).rounded(px(3.)).bg(error_bar()))
                                .child(label("Errors", 12., muted())),
                        )
                        .child(
                            h_flex()
                                .gap(px(4.))
                                .items_center()
                                .child(
                                    div()
                                        .w(px(6.))
                                        .h(px(6.))
                                        .rounded(px(3.))
                                        .bg(warning_color()),
                                )
                                .child(label("Warnings", 12., muted())),
                        )
                        .child(
                            h_flex()
                                .gap(px(4.))
                                .items_center()
                                .child(
                                    div()
                                        .w(px(6.))
                                        .h(px(6.))
                                        .rounded(px(3.))
                                        .bg(histogram_neutral()),
                                )
                                .child(label("Other", 12., muted())),
                        ),
                ),
        )
        .child(bars)
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(mono(start_label, 11., muted(), cx))
                .child(mono(end_label, 11., muted(), cx)),
        );

    let telemetry_panel = v_flex()
        .w(px(352.))
        .flex_none()
        .p(px(16.))
        .gap(px(12.))
        .rounded(px(12.))
        .bg(panel())
        .border_1()
        .border_color(line())
        .child(
            h_flex()
                .gap(px(12.))
                .child(telemetry_cell(
                    "Matching",
                    view.cached_ids.len().to_string(),
                    ink(),
                    cx,
                ))
                .child(
                    telemetry_cell(
                        "Errors",
                        stats.errors.to_string(),
                        if stats.errors > 0 {
                            error_color()
                        } else {
                            ink()
                        },
                        cx,
                    )
                    .id("metric-errors")
                    .test_support()
                    .role(Role::Button)
                    .aria_label(format!("Errors {}", stats.errors))
                    .rounded(px(6.))
                    .px(px(6.))
                    .mx(px(-6.))
                    .cursor_pointer()
                    .hover(|this| this.bg(hover_tint()))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.reset();
                        this.state.filters.level = "errors".into();
                        this.refresh(window, cx);
                    })),
                )
                .child(telemetry_cell(
                    "Warnings",
                    stats.warnings.to_string(),
                    if stats.warnings > 0 {
                        warning_color()
                    } else {
                        ink()
                    },
                    cx,
                )),
        )
        .child(rule())
        .child(
            h_flex()
                .gap(px(12.))
                .child(telemetry_cell(
                    "Requests",
                    stats.requests.to_string(),
                    ink(),
                    cx,
                ))
                .child(telemetry_cell(
                    &format!("Slow ≥ {}", log::duration_label(Some(SLOW_THRESHOLD_MS))),
                    stats.slow.to_string(),
                    if stats.slow > 0 {
                        warning_color()
                    } else {
                        ink()
                    },
                    cx,
                ))
                .child(telemetry_cell(
                    "Request p95",
                    log::duration_label(stats.p95),
                    accent(),
                    cx,
                )),
        );

    h_flex()
        .px(px(24.))
        .pt(px(16.))
        .pb(px(12.))
        .gap(px(16.))
        .items_stretch()
        .child(histogram_panel)
        .child(telemetry_panel)
}

fn render_advanced(view: &EvlogLensView, cx: &mut Context<EvlogLensView>) -> impl IntoElement {
    let s = &view.state;

    let mut levels = h_flex()
        .gap(px(8.))
        .items_center()
        .flex_wrap()
        .child(label("Level", 12., muted()).w(px(72.)));
    for level in [
        "", "trace", "debug", "info", "warn", "error", "fatal", "unknown",
    ] {
        levels = levels.child(
            keycap_button(
                SharedString::from(format!("level-{level}")),
                if level.is_empty() { "All" } else { level },
                s.filters.level == level,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.filters.level = level.into();
                this.refresh(window, cx);
            })),
        );
    }

    let mut methods = h_flex()
        .gap(px(8.))
        .items_center()
        .flex_wrap()
        .child(label("Method", 12., muted()).w(px(72.)));
    for method in ["", "GET", "POST", "PUT", "PATCH", "DELETE"] {
        methods = methods.child(
            keycap_button(
                SharedString::from(format!("method-{method}")),
                if method.is_empty() { "All" } else { method },
                s.filters.method == method,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.filters.method = method.into();
                this.refresh(window, cx);
            })),
        );
    }

    let mut statuses = h_flex()
        .gap(px(8.))
        .items_center()
        .flex_wrap()
        .child(label("HTTP status", 12., muted()).w(px(72.)));
    for status in [0u16, 2, 3, 4, 5] {
        statuses = statuses.child(
            keycap_button(
                SharedString::from(format!("status-{status}")),
                if status == 0 {
                    "All".to_string()
                } else {
                    format!("{status}xx")
                },
                s.filters.status == status,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.state.filters.status = status;
                this.refresh(window, cx);
            })),
        );
    }

    v_flex()
        .gap(px(12.))
        .p(px(16.))
        .bg(panel())
        .border_1()
        .border_color(line())
        .rounded(px(12.))
        .child(levels)
        .child(methods)
        .child(statuses)
        .child(
            h_flex()
                .gap(px(8.))
                .items_center()
                .child(label("Interval", 12., muted()).w(px(72.)))
                .child(
                    div().flex_1().min_w_0().child(
                        Input::new(&view.start_input)
                            .id("start")
                            .aria_label("Start timestamp (ISO 8601)")
                            .small(),
                    ),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        Input::new(&view.end_input)
                            .id("end")
                            .aria_label("End timestamp (ISO 8601)")
                            .small(),
                    ),
                ),
        )
        .child(
            h_flex()
                .gap(px(8.))
                .items_center()
                .child(label("Saved view", 12., muted()).w(px(72.)))
                .child(
                    div().w(px(240.)).child(
                        Input::new(&view.view_name_input)
                            .id("view-name")
                            .aria_label("View name")
                            .small(),
                    ),
                )
                .child(
                    secondary_button("save-view", "Save view", false, cx).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.state.save_view();
                            this.refresh(window, cx);
                        },
                    )),
                )
                .child(label("Stored on this device", 12., muted())),
        )
}

pub(super) fn render_toolbar(
    view: &EvlogLensView,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let s = &view.state;
    let time = match s.filters.minutes {
        15 => "Last 15 min",
        60 => "Last hour",
        1440 => "Last 24 hours",
        _ => "All time",
    };

    let mut out = v_flex()
        .px(px(24.))
        .pb(px(12.))
        .gap(px(8.))
        .child(
            h_flex()
                .gap(px(8.))
                .items_center()
                .child(
                    div().flex_1().min_w_0().child(
                        Input::new(&view.search_input)
                            .id("search")
                            .aria_label("Search logs or status:503 duration>1000")
                            .prefix(
                                div()
                                    .text_color(muted())
                                    .child(Icon::new(IconName::Search).size(px(14.))),
                            )
                            .small()
                            .cleanable(true),
                    ),
                )
                .child(
                    secondary_button("time-range", time, s.filters.minutes != 0, cx)
                        .icon(Icon::new(IconName::Calendar).size(px(14.)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state.filters.minutes = match this.state.filters.minutes {
                                0 => 15,
                                15 => 60,
                                60 => 1440,
                                _ => 0,
                            };
                            this.refresh(window, cx);
                        })),
                )
                .child(
                    secondary_button("filters", "Filters & views", s.advanced, cx)
                        .icon(Icon::new(IconName::Settings2).size(px(14.)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state.advanced = !this.state.advanced;
                            this.refresh(window, cx);
                        })),
                ),
        )
        .child(
            h_flex()
                .gap(px(8.))
                .flex_wrap()
                .items_center()
                .justify_between()
                .child(
                    h_flex()
                        .gap(px(8.))
                        .flex_wrap()
                        .items_center()
                        .child(label("Examples", 12., muted()))
                        .children(
                            [
                                ("search-errors", "status:503"),
                                ("search-slow", "duration>1000"),
                                ("search-phrase", "\"connection refused\""),
                            ]
                            .into_iter()
                            .map(|(key, query)| {
                                keycap_button(key, query, false, cx)
                                    .tooltip(
                                        "Replace search with this example; other filters stay active",
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.state.search = query.into();
                                        this.refresh(window, cx);
                                    }))
                            }),
                        ),
                )
                .child(
                    keycap_button("utc", if s.utc { "UTC" } else { "Local time" }, false, cx)
                        .icon(Icon::new(IconName::Globe).size(px(12.)))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state.utc = !this.state.utc;
                            this.refresh(window, cx);
                        })),
                ),
        );

    if s.advanced {
        out = out.child(render_advanced(view, cx));
    }

    if s.query_active() {
        let mut chips = Vec::new();
        type ClearFn = fn(&mut crate::app::State);
        let mut add_chip = |key: &'static str, title: String, clear: ClearFn| {
            chips.push(
                keycap_button(key, format!("{title} ×"), true, cx)
                    .max_w(px(260.))
                    .accessibility_label(format!("Remove filter: {title}"))
                    .tooltip(title)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        clear(&mut this.state);
                        this.refresh(window, cx);
                    })),
            );
        };

        if !s.search.is_empty() {
            add_chip("chip-search", format!("Search: {}", s.search), |s| {
                s.search.clear()
            });
        }
        if let Some(file) = s.filters.file.and_then(|i| s.workspace().files().get(i)) {
            add_chip("chip-file", format!("File: {file}"), |s| {
                s.filters.file = None
            });
        }
        if !s.filters.level.is_empty() {
            add_chip("chip-level", format!("Level: {}", s.filters.level), |s| {
                s.filters.level.clear()
            });
        }
        if !s.filters.method.is_empty() {
            add_chip(
                "chip-method",
                format!("Method: {}", s.filters.method),
                |s| s.filters.method.clear(),
            );
        }
        if s.filters.status != 0 {
            add_chip(
                "chip-status",
                format!(
                    "Status: {}{}",
                    s.filters.status,
                    if s.filters.status < 100 { "xx" } else { "" }
                ),
                |s| s.filters.status = 0,
            );
        }
        if s.filters.slow {
            add_chip("chip-slow", "Slow requests".into(), |s| {
                s.filters.slow = false
            });
        }
        if s.filters.minutes != 0 {
            add_chip("chip-time", time.into(), |s| s.filters.minutes = 0);
        }
        if !s.start.is_empty() {
            add_chip("chip-start", format!("From: {}", s.start), |s| {
                s.start.clear()
            });
        }
        if !s.end.is_empty() {
            add_chip("chip-end", format!("To: {}", s.end), |s| s.end.clear());
        }
        if let Some(correlation) = &s.correlation {
            add_chip(
                "chip-correlation",
                format!("{}: {}", correlation.field, correlation.value),
                |s| s.correlation = None,
            );
        }

        out = out.child(
            h_flex()
                .id("active-filters")
                .test_support()
                .gap(px(8.))
                .flex_wrap()
                .items_center()
                .children(chips)
                .child(
                    keycap_button("clear-filters", "Clear filters", false, cx).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.state.reset();
                            this.refresh(window, cx);
                        }),
                    ),
                ),
        );
    }

    if let Some(error) = &view.cached_error {
        out = out.child(
            div()
                .id("search-error")
                .test_support()
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_size(px(12.))
                .text_color(error_color())
                .child(error.clone()),
        );
    }

    out
}

pub(super) fn render_table_panel(
    view: &EvlogLensView,
    cx: &mut Context<EvlogLensView>,
) -> impl IntoElement {
    let count = view.cached_ids.len();
    let count_text = format!(
        "{count} matching {}",
        if count == 1 { "event" } else { "events" }
    );

    v_flex()
        .size_full()
        .min_w_0()
        .min_h_0()
        .child(
            h_flex()
                .h(px(44.))
                .px(px(24.))
                .flex_none()
                .items_center()
                .justify_between()
                .border_t_1()
                .border_b_1()
                .border_color(line())
                .child(
                    div()
                        .id("matching-count")
                        .test_support()
                        .role(Role::Status)
                        .aria_label(count_text.clone())
                        .font_family(cx.theme().mono_font_family.clone())
                        .text_size(px(12.))
                        .text_color(secondary_ink())
                        .child(count_text),
                )
                .child(
                    h_flex()
                        .gap(px(8.))
                        .child(
                            secondary_button(
                                "sort",
                                if view.state.ascending {
                                    "Oldest first"
                                } else {
                                    "Newest first"
                                },
                                false,
                                cx,
                            )
                            .icon(
                                Icon::new(if view.state.ascending {
                                    IconName::SortAscending
                                } else {
                                    IconName::SortDescending
                                })
                                .size(px(14.)),
                            )
                            .on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.state.ascending = !this.state.ascending;
                                    this.refresh(window, cx);
                                },
                            )),
                        )
                        .child(
                            secondary_button("export", "Export NDJSON", false, cx).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.trigger_export(window, cx);
                                }),
                            ),
                        ),
                ),
        )
        .child(
            div()
                .id("event-table-container")
                .test_support()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .child(
                    DataTable::new(&view.table_state)
                        .with_size(Size::Size(px(56.)))
                        .header_row_height(px(36.))
                        .bordered(false)
                        .accessibility_label("Events"),
                ),
        )
}
