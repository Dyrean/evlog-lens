mod branding;
mod controls;
mod explorer;
mod inspector;
mod sidebar;
mod theme;

pub(crate) use branding::export_logo;
pub(crate) use theme::apply_theme;

use self::{
    controls::*,
    explorer::{EventTableDelegate, HistogramBucket, build_histogram},
    theme::*,
};
use crate::{app::State, query::InspectorTab, shell::CloseInspector, workspace::Stats};
use gpui_kit::{
    Context, Entity, ExternalPaths, FocusHandle, Focusable, IntoElement, Render, Role,
    ScrollHandle, SharedString, Subscription, Task, TestSupportExt as _, Window,
    component::{
        Icon, IconName, ResizableState, h_flex, h_resizable,
        input::{InputEvent, InputState},
        resizable_panel,
        scroll::ScrollableElement as _,
        table::{TableEvent, TableState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use std::{path::PathBuf, time::Duration};

const HISTOGRAM_BUCKETS: usize = 28;

#[cfg(test)]
type ExportOverride = Box<dyn FnMut() -> Result<Option<PathBuf>, String>>;

pub struct EvlogLensView {
    pub(crate) state: State,
    pub(crate) cached_ids: Vec<usize>,
    pub(crate) cached_stats: Stats,
    pub(crate) cached_error: Option<String>,
    cached_histogram: Vec<HistogramBucket>,
    cached_time_range: Option<(i64, i64)>,
    last_query_identity: Option<(u64, crate::query::Query)>,
    suppressed_table_clear: bool,
    exporting_dialog: bool,
    focus_handle: FocusHandle,
    search_input: Entity<InputState>,
    start_input: Entity<InputState>,
    end_input: Entity<InputState>,
    view_name_input: Entity<InputState>,
    table_state: Entity<TableState<EventTableDelegate>>,
    split_state: Entity<ResizableState>,
    pub(crate) sidebar_scroll: ScrollHandle,
    pub(crate) filter_scroll: ScrollHandle,
    pub(crate) detail_scroll: ScrollHandle,
    pub(crate) errors_scroll: ScrollHandle,
    poll_task: Option<Task<()>>,
    #[cfg(test)]
    pub(crate) export_override: Option<ExportOverride>,
    _subscriptions: Vec<Subscription>,
}

impl EvlogLensView {
    pub fn new(state: State, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let search_text = state.search.clone();
        let start_text = state.start.clone();
        let end_text = state.end.clone();
        let view_name_text = state.view_name.clone();

        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search logs or status:503 duration>1000")
                .default_value(search_text)
        });
        let start_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Start · 2026-11-06T09:00:00Z")
                .default_value(start_text)
        });
        let end_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("End · 2026-11-06T10:00:00Z")
                .default_value(end_text)
        });
        let view_name_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("View name")
                .default_value(view_name_text)
        });

        let weak = cx.weak_entity();
        let table_state = cx.new(|cx| {
            TableState::new(EventTableDelegate::new(weak), window, cx)
                .col_movable(false)
                .col_resizable(true)
                .sortable(true)
                .row_selectable(true)
                .col_selectable(false)
                .cell_selectable(false)
        });
        let split_state = cx.new(|_| ResizableState::default());

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &search_input,
            window,
            |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = input.read(cx).value().to_string();
                    if this.state.search != value {
                        this.state.search = value;
                        this.refresh(window, cx);
                    }
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &start_input,
            window,
            |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = input.read(cx).value().to_string();
                    if this.state.start != value {
                        this.state.start = value;
                        this.refresh(window, cx);
                    }
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &end_input,
            window,
            |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = input.read(cx).value().to_string();
                    if this.state.end != value {
                        this.state.end = value;
                        this.refresh(window, cx);
                    }
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &view_name_input,
            window,
            |this, input, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    let value = input.read(cx).value().to_string();
                    if this.state.view_name != value {
                        this.state.view_name = value;
                        this.refresh(window, cx);
                    }
                }
                InputEvent::PressEnter { .. } => {
                    this.state.save_view();
                    this.refresh(window, cx);
                }
                _ => {}
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &table_state,
            window,
            |this, _, event: &TableEvent, window, cx| match event {
                TableEvent::SelectRow(row_ix) => {
                    if let Some(&event_id) = this.cached_ids.get(*row_ix)
                        && this.state.selected != Some(event_id)
                    {
                        this.state.selected = Some(event_id);
                        this.state.tab = InspectorTab::Fields;
                        this.refresh(window, cx);
                    }
                }
                TableEvent::ClearSelection => {
                    if this.suppressed_table_clear {
                        this.suppressed_table_clear = false;
                        return;
                    }
                    if this.state.selected.is_some() {
                        this.state.selected = None;
                        this.refresh(window, cx);
                    }
                }
                _ => {}
            },
        ));

        let mut view = Self {
            state,
            cached_ids: Vec::new(),
            cached_stats: Stats::default(),
            cached_error: None,
            cached_histogram: vec![HistogramBucket::default(); HISTOGRAM_BUCKETS],
            cached_time_range: None,
            last_query_identity: None,
            suppressed_table_clear: false,
            exporting_dialog: false,
            focus_handle,
            search_input,
            start_input,
            end_input,
            view_name_input,
            table_state,
            split_state,
            sidebar_scroll: ScrollHandle::new(),
            filter_scroll: ScrollHandle::new(),
            detail_scroll: ScrollHandle::new(),
            errors_scroll: ScrollHandle::new(),
            poll_task: None,
            #[cfg(test)]
            export_override: None,
            _subscriptions: subscriptions,
        };
        view.recompute_cache(cx);
        view
    }

    pub(crate) fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_inputs(window, cx);
        self.recompute_cache(cx);
        cx.notify();
    }

    fn sync_inputs(&self, window: &mut Window, cx: &mut Context<Self>) {
        let sync = |entity: &Entity<InputState>,
                    target: &str,
                    window: &mut Window,
                    cx: &mut Context<Self>| {
            if entity.read(cx).value().as_ref() != target {
                entity.update(cx, |input, cx| {
                    input.set_value(target.to_owned(), window, cx);
                });
            }
        };
        sync(&self.search_input, &self.state.search, window, cx);
        sync(&self.start_input, &self.state.start, window, cx);
        sync(&self.end_input, &self.state.end, window, cx);
        sync(&self.view_name_input, &self.state.view_name, window, cx);
    }

    fn recompute_cache(&mut self, cx: &mut Context<Self>) {
        let identity = (self.state.workspace().generation(), self.state.query());
        let query_changed = self.last_query_identity.as_ref() != Some(&identity);
        if query_changed {
            self.last_query_identity = Some(identity);
            match self.state.results() {
                Ok(result) => {
                    self.cached_ids = result.ids.clone();
                    self.cached_stats = result.stats.clone();
                    self.cached_error = None;
                }
                Err(error) => {
                    self.cached_ids.clear();
                    self.cached_stats = Stats::default();
                    self.cached_error = Some(error);
                }
            }
            let (buckets, range) = build_histogram(
                self.state.workspace().events(),
                &self.cached_ids,
                HISTOGRAM_BUCKETS,
            );
            self.cached_histogram = buckets;
            self.cached_time_range = range;
        }
        let ascending = self.state.ascending;
        let selected_row = self
            .state
            .selected
            .and_then(|event_id| self.cached_ids.iter().position(|&id| id == event_id));
        let has_rows = !self.cached_ids.is_empty();
        let mut cleared_programmatically = false;
        self.table_state.update(cx, |table, cx| {
            table.delegate_mut().set_ascending(ascending);
            if query_changed && has_rows {
                table.scroll_to_row(0, cx);
            }
            if table.selected_row() != selected_row {
                if let Some(row_ix) = selected_row {
                    table.set_selected_row(row_ix, cx);
                } else {
                    cleared_programmatically = true;
                    table.clear_selection(cx);
                }
            }
            table.refresh(cx);
        });
        if cleared_programmatically {
            self.suppressed_table_clear = true;
        }
    }

    pub(crate) fn choose_import_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.choose_import_files();
        self.poll_once(window, cx);
        self.ensure_polling(window, cx);
    }

    pub(crate) fn import_paths(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.import(paths);
        self.poll_once(window, cx);
        self.ensure_polling(window, cx);
    }

    #[cfg(test)]
    pub(crate) fn scroll_table_to_row(&self, row_ix: usize, cx: &mut Context<Self>) {
        self.table_state.update(cx, |table, cx| {
            table.scroll_to_row(row_ix, cx);
        });
    }

    pub(crate) fn poll_once(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let changed = self.state.poll();
        if changed {
            self.refresh(window, cx);
        } else {
            cx.notify();
        }
        changed
    }

    fn ensure_polling(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.poll_task.is_some()
            || (!self.state.choosing_import_files() && !self.state.importing())
        {
            return;
        }
        self.poll_task = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                let keep_going = this
                    .update_in(cx, |view, window, cx| {
                        view.poll_once(window, cx);
                        view.state.choosing_import_files() || view.state.importing()
                    })
                    .unwrap_or(false);
                if !keep_going {
                    let _ = this.update(cx, |view, _| {
                        view.poll_task = None;
                    });
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
            }
        }));
    }

    pub(crate) fn trigger_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self.state.results() {
            self.state.notice = format!("Could not export: {error}");
            self.refresh(window, cx);
            return;
        }
        #[cfg(test)]
        if let Some(mut hook) = self.export_override.take() {
            match hook() {
                Ok(Some(path)) => self.state.export(path),
                Ok(None) => {}
                Err(error) => self.state.notice = format!("Could not export: {error}"),
            }
            self.refresh(window, cx);
            return;
        }
        if self.exporting_dialog {
            return;
        }
        self.exporting_dialog = true;
        let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let receiver = cx.prompt_for_new_path(&dir, Some("events.ndjson"));
        cx.spawn_in(window, async move |this, cx| {
            let outcome = receiver.await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.exporting_dialog = false;
                if let Ok(result) = outcome {
                    match result {
                        Ok(Some(path)) => view.state.export(path),
                        Ok(None) => {}
                        Err(error) => view.state.notice = format!("Could not export: {error}"),
                    }
                    view.refresh(window, cx);
                }
            });
        })
        .detach();
    }
}

impl Focusable for EvlogLensView {
    fn focus_handle(&self, _: &gpui_kit::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for EvlogLensView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let has_events = !self.state.workspace().events().is_empty();
        let file_count = self.state.workspace().files().len();
        let event_count = self.state.workspace().events().len();
        let selected = self
            .state
            .selected
            .filter(|i| *i < self.state.workspace().events().len());

        let header = h_flex()
            .h(px(56.))
            .px(px(24.))
            .flex_none()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(line())
            .child(
                h_flex()
                    .gap(px(12.))
                    .items_center()
                    .child(heading("Event explorer", 16.))
                    .when(has_events, |this| {
                        this.child(mono(
                            format!(
                                "{event_count} {} · {file_count} {}",
                                if event_count == 1 { "event" } else { "events" },
                                if file_count == 1 { "file" } else { "files" },
                            ),
                            12.,
                            muted(),
                            cx,
                        ))
                    }),
            )
            .child(
                h_flex()
                    .gap(px(8.))
                    .when(has_events, |this| {
                        this.child(
                            secondary_button("save-session", "Save session", false, cx).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.state.save_session();
                                    this.refresh(window, cx);
                                }),
                            ),
                        )
                        .child(
                            secondary_button("clear", "Clear logs", false, cx).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.state.clear();
                                    this.refresh(window, cx);
                                }),
                            ),
                        )
                    })
                    .child(if has_events {
                        primary_button("import", "Import files", cx)
                            .icon(Icon::new(IconName::Plus).size(px(14.)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.choose_import_files(window, cx);
                            }))
                    } else {
                        secondary_button("import", "Import files", false, cx)
                            .icon(Icon::new(IconName::Plus).size(px(14.)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.choose_import_files(window, cx);
                            }))
                    }),
            );

        let mut content = v_flex().flex_1().min_w_0().min_h_0().h_full().child(header);

        if self.state.importing() {
            let progress = format!("Importing {}", self.state.import_progress());
            content = content.child(
                h_flex()
                    .px(px(24.))
                    .py(px(8.))
                    .gap(px(12.))
                    .flex_none()
                    .items_center()
                    .bg(panel())
                    .border_b_1()
                    .border_color(line())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(secondary_ink())
                            .child(progress),
                    )
                    .child(
                        secondary_button("cancel-import", "Cancel import", false, cx).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.state.cancel_import();
                                this.state.notice =
                                    "Import cancelled; loaded events retained".into();
                                this.refresh(window, cx);
                            }),
                        ),
                    ),
            );
        }

        if !has_events {
            content = content.child(explorer::render_welcome(self, cx));
        } else {
            // Keep overview + toolbar bounded so the event table always retains comfortable space.
            content = content.child(
                v_flex()
                    .id("filter-scroll")
                    .test_support()
                    .relative()
                    .w_full()
                    .max_h(px(460.))
                    .min_h_0()
                    .flex_shrink(1.)
                    .overflow_hidden()
                    .child(
                        div()
                            .id("filter-scroll-inner")
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.filter_scroll)
                            .child(
                                v_flex()
                                    .w_full()
                                    .child(explorer::render_overview(self, cx))
                                    .child(explorer::render_toolbar(self, cx)),
                            ),
                    )
                    .vertical_scrollbar(&self.filter_scroll),
            );

            let body = if let Some(i) = selected {
                h_resizable("workspace-split")
                    .with_state(&self.split_state)
                    .child(
                        resizable_panel()
                            .size_range(px(360.)..px(10_000.))
                            .child(explorer::render_table_panel(self, cx)),
                    )
                    .child(
                        resizable_panel()
                            .size(px(400.))
                            .size_range(px(320.)..px(720.))
                            .child(inspector::render_inspector(self, i, cx)),
                    )
                    .into_any_element()
            } else {
                explorer::render_table_panel(self, cx).into_any_element()
            };

            content = content.child(
                div()
                    .flex_1()
                    .min_h(px(184.))
                    .w_full()
                    .overflow_hidden()
                    .child(body),
            );
        }

        if !self.state.workspace().errors().is_empty() {
            let error_count = self.state.workspace().errors().len();
            let toggle_label = format!(
                "{error_count} import {} · {}",
                if error_count == 1 { "issue" } else { "issues" },
                if self.state.show_errors {
                    "Hide"
                } else {
                    "Show details"
                }
            );
            content = content.child(
                div()
                    .px(px(24.))
                    .py(px(8.))
                    .flex_none()
                    .border_t_1()
                    .border_color(line())
                    .child(
                        secondary_button("import-issues", toggle_label, false, cx)
                            .icon(Icon::new(IconName::TriangleAlert).size(px(14.)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.state.show_errors = !this.state.show_errors;
                                this.refresh(window, cx);
                            })),
                    ),
            );
            if self.state.show_errors {
                let items: Vec<String> = self
                    .state
                    .workspace()
                    .errors()
                    .iter()
                    .map(|e| {
                        format!(
                            "{}:{}  {}",
                            e.file,
                            e.line.map(|n| n.to_string()).unwrap_or_default(),
                            e.message
                        )
                    })
                    .collect();
                content = content.child(
                    div()
                        .id("errors-scroll")
                        .test_support()
                        .relative()
                        .h(px(104.))
                        .flex_none()
                        .w_full()
                        .border_t_1()
                        .border_color(line())
                        .overflow_hidden()
                        .child(
                            div()
                                .id("errors-scroll-inner")
                                .size_full()
                                .overflow_y_scroll()
                                .track_scroll(&self.errors_scroll)
                                .child(v_flex().px(px(24.)).py(px(12.)).gap(px(4.)).children(
                                    items.into_iter().enumerate().map(|(idx, line_text)| {
                                        div()
                                            .id(SharedString::from(format!("import-issue-{idx}")))
                                            .test_support()
                                            .aria_label(line_text.clone())
                                            .text_size(px(12.))
                                            .text_color(warning_color())
                                            .child(line_text)
                                    }),
                                )),
                        )
                        .vertical_scrollbar(&self.errors_scroll),
                );
            }
        }

        if !self.state.notice.is_empty() {
            let notice_text = self.state.notice.clone();
            content = content.child(
                h_flex()
                    .px(px(24.))
                    .h(px(36.))
                    .gap(px(8.))
                    .flex_none()
                    .items_center()
                    .bg(panel())
                    .border_t_1()
                    .border_color(line())
                    .child(
                        div()
                            .id("notice")
                            .test_support()
                            .role(Role::Status)
                            .aria_label(notice_text.clone())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(secondary_ink())
                            .child(notice_text),
                    )
                    .child(
                        icon_button("dismiss-notice", IconName::Close, "Dismiss notice", cx)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.state.notice.clear();
                                this.refresh(window, cx);
                            })),
                    ),
            );
        }

        content = content.child(
            h_flex()
                .h(px(32.))
                .px(px(24.))
                .flex_none()
                .items_center()
                .justify_between()
                .border_t_1()
                .border_color(line())
                .child(
                    h_flex()
                        .gap(px(8.))
                        .items_center()
                        .child(div().w(px(6.)).h(px(6.)).rounded(px(3.)).bg(ok_color()))
                        .child(label(
                            "Local only · data stays on this device",
                            12.,
                            muted(),
                        )),
                )
                .child(if self.state.has_saved_session() {
                    keycap_button("delete-session", "Delete saved session", false, cx)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.state.delete_session();
                            this.refresh(window, cx);
                        }))
                        .into_any_element()
                } else {
                    label("Sessions saved on demand", 12., muted()).into_any_element()
                }),
        );

        h_flex()
            .id("app")
            .test_support()
            .key_context("EvlogLens")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &CloseInspector, window, cx| {
                if this.state.selected.is_some() {
                    this.state.selected = None;
                    this.refresh(window, cx);
                }
            }))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.import_paths(paths.0.iter().cloned().collect(), window, cx);
            }))
            .size_full()
            .bg(bg())
            .text_color(ink())
            .child(sidebar::render_sidebar(self, cx))
            .child(content)
    }
}
