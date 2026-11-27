use crate::{app::State, query::InspectorTab, storage::Store, ui};
use gpui_kit::{
    App, AppContext as _, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use std::path::PathBuf;

gpui_kit::actions!(evlog_lens, [CloseInspector, Quit]);

#[derive(Default)]
struct Startup {
    sample: bool,
    scene: Option<String>,
    files: Vec<PathBuf>,
    logo: Option<PathBuf>,
}

impl Startup {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut startup = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--sample" => startup.sample = true,
                "--load" | "--export-logo" | "--scene" => {
                    let value = args
                        .next()
                        .filter(|value| !value.starts_with("--"))
                        .ok_or_else(|| format!("{arg} requires a value"))?;
                    match arg.as_str() {
                        "--load" => startup.files.push(value.into()),
                        "--export-logo" => startup.logo = Some(value.into()),
                        "--scene" => {
                            if !matches!(
                                value.as_str(),
                                "sample" | "incident" | "errors" | "session" | "json"
                            ) {
                                return Err(format!("Unknown scene: {value}"));
                            }
                            startup.scene = Some(value);
                        }
                        _ => unreachable!(),
                    }
                }
                _ => return Err(format!("Unknown application argument: {arg}")),
            }
        }
        Ok(startup)
    }

    fn initialize(self, store: Store) -> State {
        let mut state = State::new(store);
        let preferences_notice = state.notice.clone();
        if let Some(scene) = self.scene.as_deref() {
            apply_scene(&mut state, scene);
        } else if self.sample {
            state.sample();
        }
        if !self.files.is_empty() {
            state.load_files(&self.files);
        }
        if !preferences_notice.is_empty() {
            state.notice = if state.notice.is_empty() {
                preferences_notice
            } else {
                format!("{} · {preferences_notice}", state.notice)
            };
        }
        state
    }
}

pub(crate) fn apply_scene(state: &mut State, scene: &str) {
    match scene {
        "sample" => state.sample(),
        "incident" => incident(state),
        "errors" => {
            state.sample();
            state.filters.level = "errors".into();
        }
        "session" => {
            incident(state);
            state.tab = InspectorTab::Session;
        }
        "json" => {
            incident(state);
            state.tab = InspectorTab::Json;
        }
        _ => {}
    }
}

fn incident(state: &mut State) {
    state.sample();
    state.selected = state
        .workspace()
        .events()
        .iter()
        .position(|event| event.status() == Some(503));
}

pub(crate) fn init_app(cx: &mut App) {
    gpui_kit::init(cx);
    ui::apply_theme(cx);
    cx.bind_keys([
        KeyBinding::new("escape", CloseInspector, Some("EvlogLens")),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-q", Quit, None),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-q", Quit, None),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
}

pub fn run() {
    let startup = match Startup::parse(std::env::args().skip(1)) {
        Ok(startup) => startup,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    if let Some(path) = &startup.logo {
        if let Err(error) = ui::export_logo(path) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    let initial_state = startup.initialize(Store::discover());

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            init_app(cx);
            let bounds = Bounds::centered(None, size(px(1480.), px(940.)), cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Evlog Lens".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(1180.), px(720.))),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| ui::EvlogLensView::new(initial_state, window, cx))
            })
            .expect("failed to open Evlog Lens window");
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn startup_uses_the_same_import_and_metadata_rules_as_background_work() {
        let dir = TempDir::new();
        let one = dir.write("one.ndjson", "{\"message\":\"one\"}\nbroken\n");
        let two = dir.write("two.json", "{\"message\":\"two\"}");
        let startup = Startup::parse([
            "--sample".into(),
            "--load".into(),
            one.display().to_string(),
            "--load".into(),
            two.display().to_string(),
        ])
        .unwrap();
        let state = startup.initialize(Store::new(dir.path().join("saved")));
        assert_eq!(state.workspace().events().len(), 52);
        assert_eq!(state.workspace().events()[50].source(), 1);
        assert_eq!(state.workspace().events()[51].source(), 2);
        assert_eq!(state.workspace().errors().len(), 1);
    }

    #[test]
    fn malformed_startup_arguments_are_reported() {
        assert!(Startup::parse(["--load".into()]).is_err());
        assert!(Startup::parse(["--load".into(), "--sample".into()]).is_err());
        assert!(Startup::parse(["--scene".into(), "unknown".into()]).is_err());
        assert!(Startup::parse(["--unknown".into()]).is_err());
    }
}
