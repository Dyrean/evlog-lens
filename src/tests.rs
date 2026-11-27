use crate::{
    app::State,
    query::{Correlation, CorrelationField, Filters, Query, SavedView},
    shell,
    storage::Store,
    test_support::TempDir,
    ui::EvlogLensView,
};
use gpui_kit::{
    AppContext as _, Bounds, ElementId, Entity, Pixels, Point, Role, Size, TestAppContext,
    WindowBounds, WindowHandle, WindowOptions,
    base::Root,
    point, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use std::time::{Duration, Instant};

fn open_app(
    cx: &mut TestAppContext,
    viewport: Size<Pixels>,
) -> (WindowHandle<Root>, Entity<EvlogLensView>, TempDir) {
    cx.update(shell::init_app);
    let directory = TempDir::new();
    let root = directory.path().to_owned();
    let (handle, view) = cx.update(|cx| {
        let bounds = Bounds {
            origin: Point::default(),
            size: viewport,
        };
        let (window, view) = gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            move |window, cx| {
                let state = State::new(Store::new(root));
                cx.new(|cx| EvlogLensView::new(state, window, cx))
            },
        )
        .expect("open Evlog Lens test window");
        (window.downcast::<Root>().expect("Base Root"), view)
    });
    render(cx, handle);
    (handle, view, directory)
}

fn open_default(cx: &mut TestAppContext) -> (WindowHandle<Root>, Entity<EvlogLensView>, TempDir) {
    open_app(cx, size(px(1480.), px(940.)))
}

fn render(cx: &mut TestAppContext, handle: WindowHandle<Root>) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
}

fn click(cx: &mut TestAppContext, handle: WindowHandle<Root>, id: impl Into<ElementId>) {
    let id = id.into();
    cx.update_window(handle.into(), |_, window, cx| {
        window.click(id, cx);
    })
    .unwrap();
    // Re-render after GPUI flushes pending `cx.emit` subscriptions from the click.
    render(cx, handle);
}

fn click_tab(cx: &mut TestAppContext, handle: WindowHandle<Root>, label: &str) {
    cx.update_window(handle.into(), |_, window, cx| {
        let tab = window.find_by_label(label);
        let offset = tab.bounds().center() - window.find("inspector").bounds().origin;
        window.click_at("inspector", offset, cx);
    })
    .unwrap();
    render(cx, handle);
}

fn type_text(cx: &mut TestAppContext, handle: WindowHandle<Root>, text: &str) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.input(text, cx);
    })
    .unwrap();
    render(cx, handle);
}

fn press(cx: &mut TestAppContext, handle: WindowHandle<Root>, key: &str) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.press(key, cx);
    })
    .unwrap();
    render(cx, handle);
}

fn update_view(
    cx: &mut TestAppContext,
    handle: WindowHandle<Root>,
    view: &Entity<EvlogLensView>,
    f: impl FnOnce(&mut EvlogLensView, &mut gpui_kit::Window, &mut gpui_kit::Context<EvlogLensView>),
) {
    cx.update_window(handle.into(), |_, window, cx| {
        view.update(cx, |view, cx| {
            f(view, window, cx);
            view.refresh(window, cx);
        });
    })
    .unwrap();
    render(cx, handle);
}

#[gpui_kit::test]
fn sample_filters_inspector_and_timelines_work_through_production_hooks(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);

    cx.update_window(handle.into(), |_, window, _| {
        assert!(window.try_find("sample").is_some());
        assert!(window.try_find("drop-zone").is_some());
    })
    .unwrap();

    click(cx, handle, "sample");
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("50 matching events")
        );
    })
    .unwrap();

    click(cx, handle, "errors");
    let first_id = cx
        .update_window(handle.into(), |_, window, cx| {
            assert_eq!(
                window.find("matching-count").label(),
                Some("3 matching events")
            );
            view.read(cx).cached_ids[0]
        })
        .unwrap();

    click(cx, handle, format!("event-{first_id}"));
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(view.read(cx).state.selected, Some(first_id));
        assert!(window.find("inspector").visible());
    })
    .unwrap();

    click_tab(cx, handle, "JSON");
    cx.update_window(handle.into(), |_, window, cx| {
        assert!(window.try_find("json-/error").is_some());
        let scroll = window.find("detail-scroll").bounds();
        let target = window.find("toggle-json-/error").bounds();
        if target.bottom() > scroll.bottom() {
            let delta = target.bottom() - scroll.bottom() + px(24.);
            view.read(cx)
                .detail_scroll
                .set_offset(point(px(0.), -delta));
        }
    })
    .unwrap();
    render(cx, handle);

    click(cx, handle, "toggle-json-/error");
    cx.update_window(handle.into(), |_, window, _| {
        assert!(window.try_find("json-/error").is_none());
    })
    .unwrap();

    click_tab(cx, handle, "Timeline");
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("timeline-subtitle").label(),
            Some("Request / trace events · chronological")
        );
    })
    .unwrap();

    click_tab(cx, handle, "Session");
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("timeline-subtitle").label(),
            Some("Requests in this session · chronological")
        );
    })
    .unwrap();

    press(cx, handle, "escape");
    cx.update_window(handle.into(), |_, window, _| {
        assert!(window.try_find("inspector").is_none());
    })
    .unwrap();

    click(cx, handle, "clear-filters");
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("50 matching events")
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn native_text_input_matches_queries_and_reports_invalid_queries(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);

    click(cx, handle, "sample");
    click(cx, handle, "search");
    type_text(cx, handle, "status:503 duration>1000");

    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("1 matching event")
        );
        let ids = &view.read(cx).cached_ids;
        assert!(
            ids.iter()
                .all(|i| view.read(cx).state.workspace().events()[*i].status() == Some(503))
        );
    })
    .unwrap();

    update_view(cx, handle, &view, |v, _, _| {
        v.state.search = "duration>oops".into();
    });

    cx.update_window(handle.into(), |_, window, _| {
        let alert = window.find("search-error");
        assert_eq!(alert.role(), Some(Role::Alert));
        assert!(alert.visible());
    })
    .unwrap();
}

#[gpui_kit::test]
fn multi_file_import_and_export_dialogs_use_the_real_poll_hook(cx: &mut TestAppContext) {
    let (handle, view, directory) = open_default(cx);
    let fixture = directory.write(
        "events.ndjson",
        include_str!("../examples/sample-evlog.ndjson"),
    );
    let second = directory.write("worker.jsonl", "{\"message\":\"worker event\"}\n");
    let output = directory.path().join("matching.ndjson");

    update_view(cx, handle, &view, move |v, _, _| {
        let paths = vec![fixture, second];
        v.state.import_picker =
            Box::new(move || Box::pin(std::future::ready(Ok(Some(paths.clone())))));
    });

    click(cx, handle, "import");

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let done = cx
            .update_window(handle.into(), |_, window, cx| {
                view.update(cx, |v, cx| v.poll_once(window, cx));
                let state = &view.read(cx).state;
                !state.importing() && !state.workspace().events().is_empty()
            })
            .unwrap();
        render(cx, handle);
        if done {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Production poll hook did not commit the import"
        );
        std::thread::sleep(Duration::from_millis(2));
    }

    let export_target = output.clone();
    update_view(cx, handle, &view, move |v, _, _| {
        let target = export_target.clone();
        v.export_override = Some(Box::new(move || Ok(Some(target.clone()))));
    });

    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("51 matching events")
        );
        assert_eq!(view.read(cx).state.workspace().files().len(), 2);
        assert_eq!(view.read(cx).state.workspace().events()[50].source(), 1);
    })
    .unwrap();

    click(cx, handle, "export");
    assert_eq!(std::fs::read_to_string(output).unwrap().lines().count(), 51);
}

#[gpui_kit::test]
fn cancelling_or_failing_the_import_picker_keeps_loaded_logs(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    click(cx, handle, "sample");

    for selection in [Ok(None), Ok(Some(vec![])), Err("portal unavailable".into())] {
        update_view(cx, handle, &view, move |v, _, _| {
            v.state.import_picker =
                Box::new(move || Box::pin(std::future::ready(selection.clone())));
        });
        click(cx, handle, "import");
        cx.update(|cx| {
            let state = &view.read(cx).state;
            assert!(!state.choosing_import_files());
            assert!(!state.importing());
            assert_eq!(state.workspace().events().len(), 50);
        });
    }

    cx.update(|cx| {
        assert!(view.read(cx).state.notice.contains("portal unavailable"));
    });
}

#[gpui_kit::test]
fn repeated_import_clicks_do_not_open_more_pickers(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    let opened = std::rc::Rc::new(std::cell::Cell::new(0));
    let counter = opened.clone();

    update_view(cx, handle, &view, move |v, _, _| {
        v.state.import_picker = Box::new(move || {
            counter.set(counter.get() + 1);
            Box::pin(std::future::pending())
        });
    });

    click(cx, handle, "import");
    click(cx, handle, "import");
    cx.update(|cx| {
        assert!(view.read(cx).state.choosing_import_files());
    });
    assert_eq!(opened.get(), 1);
}

#[gpui_kit::test]
fn clicking_event_values_filters_without_opening_the_inspector(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    click(cx, handle, "sample");

    let index = cx
        .update_window(handle.into(), |_, _, cx| {
            let index = view
                .read(cx)
                .state
                .workspace()
                .events()
                .iter()
                .position(|e| e.status() == Some(503))
                .unwrap();
            let row_ix = view
                .read(cx)
                .cached_ids
                .iter()
                .position(|&id| id == index)
                .unwrap();
            view.update(cx, |v, cx| v.scroll_table_to_row(row_ix, cx));
            index
        })
        .unwrap();
    render(cx, handle);

    click(cx, handle, format!("filter-status-{index}"));
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(view.read(cx).state.filters.status, 503);
        assert_eq!(view.read(cx).state.selected, None);
        assert_eq!(
            window.find("matching-count").label(),
            Some("1 matching event")
        );
    })
    .unwrap();

    click(cx, handle, format!("filter-level-{index}"));
    cx.update(|cx| {
        assert_eq!(view.read(cx).state.filters.level, "error");
        assert_eq!(view.read(cx).state.filters.status, 503);
    });

    click(cx, handle, "chip-status");
    cx.update(|cx| {
        assert_eq!(view.read(cx).state.filters.status, 0);
        assert_eq!(view.read(cx).state.filters.level, "error");
    });

    click(cx, handle, "chip-level");
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("50 matching events")
        );
    })
    .unwrap();

    click(cx, handle, "search-errors");
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(view.read(cx).state.search, "status:503");
        assert_eq!(
            window.find("matching-count").label(),
            Some("1 matching event")
        );
    })
    .unwrap();

    click(cx, handle, "chip-search");
    click(cx, handle, "search-slow");
    cx.update(|cx| {
        assert_eq!(view.read(cx).state.search, "duration>1000");
        assert!(!view.read(cx).cached_ids.is_empty());
    });
}

#[gpui_kit::test]
fn every_filter_chip_clears_only_its_own_filter(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    click(cx, handle, "sample");

    update_view(cx, handle, &view, |v, _, _| {
        v.state.search = "status:503".into();
        v.state.filters = Filters {
            file: Some(0),
            level: "error".into(),
            method: "POST".into(),
            status: 5,
            slow: true,
            minutes: 60,
        };
        v.state.start = "2026-11-06T09:00:00Z".into();
        v.state.end = "2026-11-06T10:00:00Z".into();
        v.state.correlation = Some(Correlation {
            field: CorrelationField::Session,
            value: "sess-local-001".into(),
        });
    });

    type RemoveFilter = fn(&mut Query);
    let removals: [(&str, RemoveFilter); 10] = [
        ("chip-search", |q| q.query.clear()),
        ("chip-file", |q| q.filters.file = None),
        ("chip-level", |q| q.filters.level.clear()),
        ("chip-method", |q| q.filters.method.clear()),
        ("chip-status", |q| q.filters.status = 0),
        ("chip-slow", |q| q.filters.slow = false),
        ("chip-time", |q| q.filters.minutes = 0),
        ("chip-start", |q| q.start.clear()),
        ("chip-end", |q| q.end.clear()),
        ("chip-correlation", |q| q.correlation = None),
    ];

    for (key, remove) in removals {
        let mut expected = cx.update(|cx| view.read(cx).state.query());
        remove(&mut expected);
        click(cx, handle, key);
        cx.update_window(handle.into(), |_, window, cx| {
            assert_eq!(view.read(cx).state.query(), expected, "{key}");
            assert!(window.try_find(key).is_none());
        })
        .unwrap();
    }

    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("50 matching events")
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn expanded_filters_leave_room_for_events_in_a_compact_window(cx: &mut TestAppContext) {
    let (handle, view, directory) = open_app(cx, size(px(1180.), px(720.)));
    let path = directory.write("bad.ndjson", "bad\n");

    update_view(cx, handle, &view, move |v, _, _| {
        v.state.sample();
        v.state.load_files(&[path]);
        v.state.advanced = true;
        v.state.show_errors = true;
        v.state.selected = Some(0);
        v.state.search = "status:503".into();
        v.state.filters = Filters {
            file: Some(0),
            level: "error".into(),
            method: "POST".into(),
            status: 5,
            slow: true,
            minutes: 60,
        };
        v.state.start = "2026-11-06T09:00:00Z".into();
        v.state.end = "2026-11-06T10:00:00Z".into();
    });

    cx.update_window(handle.into(), |_, window, cx| {
        let table_bounds = window.find("event-table-container").bounds();
        assert!(
            table_bounds.size.height >= px(100.),
            "Not enough room for events: {table_bounds:?}"
        );
        assert!(table_bounds.bottom() <= px(720.));

        let inspector_bounds = window.find("inspector").bounds();
        assert!(inspector_bounds.right() <= px(1181.));

        let max_y = view.read(cx).filter_scroll.max_offset().y;
        view.read(cx)
            .filter_scroll
            .set_offset(point(px(0.), -max_y));
    })
    .unwrap();
    render(cx, handle);

    cx.update_window(handle.into(), |_, window, _| {
        let filters = window.find("filter-scroll").bounds();
        let clear = window.find("clear-filters").bounds();
        assert!(clear.top() >= filters.top() && clear.bottom() <= filters.bottom());
    })
    .unwrap();

    click(cx, handle, "clear-filters");
    cx.update(|cx| {
        assert_eq!(view.read(cx).state.query(), Query::default());
    });
}

#[gpui_kit::test]
fn source_details_and_removal_work_through_sidebar_controls(cx: &mut TestAppContext) {
    let (handle, view, directory) = open_default(cx);
    let first = directory.write(
        "first.ndjson",
        "{\"message\":\"first\",\"timestamp\":1}\nbad\n",
    );
    let second = directory.write("second.ndjson", "{\"message\":\"second\"}\nbad\n");

    update_view(cx, handle, &view, move |v, _, _| {
        v.state.load_files(&[first, second]);
    });

    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("file-summary-0").label(),
            Some("1 event · 1 import issue")
        );
        assert_eq!(
            window.find("file-from-0").label(),
            Some("From 1970-01-01 00:00:01")
        );
        assert_eq!(window.find("file-from-1").label(), Some("No dated events"));
    })
    .unwrap();

    click(cx, handle, "file-1");
    click(cx, handle, "remove-file-0");
    cx.update(|cx| {
        assert_eq!(view.read(cx).state.filters.file, Some(0));
        assert_eq!(view.read(cx).state.workspace().files(), ["second.ndjson"]);
        assert_eq!(view.read(cx).state.workspace().errors().len(), 1);
        assert!(directory.path().join("first.ndjson").is_file());
    });

    click(cx, handle, "remove-file-0");
    cx.update_window(handle.into(), |_, window, cx| {
        assert!(view.read(cx).state.workspace().events().is_empty());
        assert!(view.read(cx).state.workspace().errors().is_empty());
        assert_eq!(view.read(cx).state.filters.file, None);
        assert!(window.try_find("import-welcome").is_some());
    })
    .unwrap();
}

#[gpui_kit::test]
fn overflowing_sidebar_sources_and_views_remain_reachable(cx: &mut TestAppContext) {
    let (handle, view, directory) = open_default(cx);
    let paths: Vec<_> = (0..30)
        .map(|i| directory.write(&format!("source-{i}.ndjson"), "{\"message\":\"event\"}\n"))
        .collect();

    update_view(cx, handle, &view, move |v, _, _| {
        v.state.load_files(&paths);
        v.state.views = vec![SavedView {
            name: "Saved incident".into(),
            filters: Query::default(),
        }];
    });

    cx.update_window(handle.into(), |_, _, cx| {
        let max_y = view.read(cx).sidebar_scroll.max_offset().y;
        view.read(cx)
            .sidebar_scroll
            .set_offset(point(px(0.), -max_y));
    })
    .unwrap();
    render(cx, handle);

    cx.update_window(handle.into(), |_, window, _| {
        let scroll = window.find("sidebar-scroll").bounds();
        let file = window.find("file-29").bounds();
        assert!(file.top() >= scroll.top() && file.bottom() <= scroll.bottom());
    })
    .unwrap();

    click(cx, handle, "file-29");
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("1 matching event")
        );
    })
    .unwrap();

    click(cx, handle, "view-0");
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(
            window.find("matching-count").label(),
            Some("30 matching events")
        );
        assert_eq!(view.read(cx).state.filters, Filters::default());
    })
    .unwrap();
}

#[gpui_kit::test]
fn import_diagnostics_do_not_hide_entries_after_one_hundred(cx: &mut TestAppContext) {
    let (handle, view, directory) = open_default(cx);
    let file = directory.write("broken.ndjson", "bad\n".repeat(105));

    update_view(cx, handle, &view, move |v, _, _| {
        v.state.load_files(&[file]);
        v.state.show_errors = true;
    });

    cx.update_window(handle.into(), |_, window, _| {
        let last = window.find("import-issue-104");
        assert!(
            last.label()
                .is_some_and(|label| label.contains("broken.ndjson:105"))
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn scenes_and_clipboard_copy_work_end_to_end(cx: &mut TestAppContext) {
    for scene in ["sample", "incident", "json", "session", "errors"] {
        let (handle, view, _directory) = open_default(cx);
        update_view(cx, handle, &view, |v, _, _| {
            shell::apply_scene(&mut v.state, scene);
        });

        cx.update_window(handle.into(), |_, window, _| {
            let expected = if scene == "errors" {
                "3 matching events"
            } else {
                "50 matching events"
            };
            assert_eq!(window.find("matching-count").label(), Some(expected));
            assert!(window.find("activity-histogram").visible());
            assert!(window.find("event-table-container").bounds().size.height > px(100.));

            if matches!(scene, "incident" | "json" | "session") {
                assert!(window.find("inspector").visible());
            }
            if scene == "json" {
                assert!(window.try_find("json-").is_some());
                assert!(window.try_find("toggle-json-/error").is_some());
            }
        })
        .unwrap();

        if scene == "incident" {
            click(cx, handle, "copy-json");
            cx.update_window(handle.into(), |_, window, _| {
                assert_eq!(window.find("notice").label(), Some("Event JSON copied"));
            })
            .unwrap();
        }
    }

    cx.update(|cx| {
        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("copied JSON in clipboard");
        let parsed: serde_json::Value = serde_json::from_str(&copied).expect("valid JSON");
        assert_eq!(parsed.get("status").and_then(|v| v.as_u64()), Some(503));
    });
}

#[gpui_kit::test]
fn filtering_or_selecting_out_of_filter_timeline_events_keeps_inspector_open(
    cx: &mut TestAppContext,
) {
    let (handle, view, _directory) = open_default(cx);
    update_view(cx, handle, &view, |v, _, _| {
        shell::apply_scene(&mut v.state, "incident");
    });
    let initial_selected = cx.update(|cx| view.read(cx).state.selected.unwrap());

    // Filter table to warnings only so the selected 503 error is excluded from the table.
    click(cx, handle, "warnings");
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(view.read(cx).state.selected, Some(initial_selected));
        assert!(window.find("inspector").visible());
        assert!(!view.read(cx).cached_ids.contains(&initial_selected));
    })
    .unwrap();

    // Switch to Timeline and select a related event that is also outside the current table filter.
    click_tab(cx, handle, "Timeline");
    let other_related = cx.update(|cx| {
        let v = view.read(cx);
        let groups = v
            .state
            .workspace()
            .timeline(initial_selected, crate::query::TimelineKind::Related);
        groups
            .into_iter()
            .flat_map(|g| g.events)
            .find(|id| *id != initial_selected && !v.cached_ids.contains(id))
            .expect("related event outside warnings filter")
    });

    click(cx, handle, format!("timeline-{other_related}"));
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(view.read(cx).state.selected, Some(other_related));
        assert!(window.find("inspector").visible());
    })
    .unwrap();
}

#[gpui_kit::test]
fn escape_closes_inspector_immediately_on_scene_launch(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    update_view(cx, handle, &view, |v, _, _| {
        shell::apply_scene(&mut v.state, "incident");
    });

    cx.update_window(handle.into(), |_, window, _| {
        assert!(window.find("inspector").visible());
    })
    .unwrap();

    press(cx, handle, "escape");
    cx.update_window(handle.into(), |_, window, cx| {
        assert_eq!(view.read(cx).state.selected, None);
        assert!(window.try_find("inspector").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn export_rejects_invalid_query_before_opening_save_dialog(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    let called = std::rc::Rc::new(std::cell::Cell::new(false));
    let flag = called.clone();

    update_view(cx, handle, &view, move |v, _, _| {
        v.state.sample();
        v.state.search = "duration>oops".into();
        v.export_override = Some(Box::new(move || {
            flag.set(true);
            Ok(None)
        }));
    });

    click(cx, handle, "export");
    assert!(!called.get(), "save dialog must not open on invalid query");
    cx.update(|cx| {
        assert!(view.read(cx).state.notice.starts_with("Could not export:"));
    });
}

#[gpui_kit::test]
fn pressing_enter_in_view_name_saves_view(cx: &mut TestAppContext) {
    let (handle, view, _directory) = open_default(cx);
    click(cx, handle, "sample");
    click(cx, handle, "filters");
    click(cx, handle, "view-name");
    type_text(cx, handle, "Production errors");
    press(cx, handle, "enter");

    cx.update(|cx| {
        let state = &view.read(cx).state;
        assert_eq!(state.views.len(), 1);
        assert_eq!(state.views[0].name, "Production errors");
        assert!(state.view_name.is_empty());
    });
}
