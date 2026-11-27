# Evlog Lens

<img src="assets/evlog-lens.svg" alt="Evlog Lens logo" width="80" height="80">

A native workspace for structured logs. Follow the signal. Find the story.

A native, local-first port of [Dyrean/evlog-explorer](https://github.com/Dyrean/evlog-explorer), built with Rust and [GPUI Kit](https://github.com/longbridge/gpui-kit) (`gpui-kit` 0.11.0). The interface combines GPUI's GPU-accelerated renderer and `gpui-component` widgets (virtualized `DataTable`, resizable split inspector, native text inputs, tabs, and scrollbars) with a neutral Graphite dark theme, time-bucketed event activity histogram, and tabular mono telemetry.

## Build from source

The Cargo commands below work in **Windows PowerShell**, **Linux shells**, and **macOS shells**. Platform-specific commands are labeled. The build and headless UI test suite have been verified on Linux with Rust **1.99.1**; Windows and macOS builds have not yet been verified. Use a current stable Rust toolchain; an older minimum Rust version has not been established. Cargo downloads the crates in `Cargo.lock` on the first build, so that build requires internet access. You do not need Node.js or a JavaScript package manager.

### 1. Install build prerequisites

#### Windows · PowerShell

1. Install [Git for Windows](https://git-scm.com/downloads/win) if you will clone the repository.
2. Install Visual Studio or its C++ Build Tools with the **Desktop development with C++** workload, including the MSVC compiler and a Windows SDK. See the [Rust MSVC prerequisites](https://rust-lang.github.io/rustup/installation/windows-msvc.html).
3. Install Rust using the Windows installer from [rustup.rs](https://rustup.rs/), accepting the default MSVC toolchain. If WinGet is available, you can instead run:

```powershell
winget install --exact --id Rustlang.Rustup
```

4. Open a new PowerShell window after installation. You can use ordinary PowerShell once the tools are installed; WSL and the Linux packages below are not required for a native Windows build.
5. Keep your GPU's Windows graphics drivers up to date.

#### macOS · Terminal

Install Git and the Xcode Command Line Tools:

```sh
xcode-select --install
```

Install Rust using the Unix instructions in step 2. Rendering uses Metal through GPUI on macOS; Linux Vulkan packages are not required.

#### Linux · Terminal

On Linux, install a native C/C++ toolchain, Git, `pkg-config`, and the Wayland/X11/XKB/font/Vulkan development libraries required by GPUI on Linux.

**Debian / Ubuntu:**

```sh
sudo apt-get update
sudo apt-get install -y build-essential git curl pkg-config \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev \
  libfontconfig1-dev libvulkan1
```

**Fedora:**

```sh
sudo dnf install gcc gcc-c++ make git curl pkgconf-pkg-config \
  libxkbcommon-devel libxkbcommon-x11-devel wayland-devel libxcb-devel \
  fontconfig-devel vulkan-loader
```

**Arch Linux:**

```sh
sudo pacman -S --needed base-devel git curl pkgconf \
  libxkbcommon libxkbcommon-x11 wayland libxcb fontconfig vulkan-icd-loader
```

Windowed runs also need an X11 or Wayland desktop session and a working Vulkan driver appropriate for your GPU. The Vulkan loader packages above do not include a hardware driver.

Native **Import files** and **Export NDJSON** dialogs use the desktop's XDG FileChooser portal. Install `xdg-desktop-portal` and a backend that provides a file chooser for your desktop, such as `xdg-desktop-portal-gtk` or `xdg-desktop-portal-kde`, if your desktop does not already provide them. File drops and `--load` are also available.

### 2. Install or update Rust

Install Rust using [rustup](https://rustup.rs/). On Linux or macOS:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, use the installer or WinGet command in step 1 instead of the Unix installer command above. After installation, open a new terminal so Cargo is on `PATH`. The following commands are the same in PowerShell and Unix shells:

```text
rustup update stable
rustup default stable
rustup component add rustfmt clippy
rustc --version
cargo --version
```

### 3. Build the development executable

Clone or download **this repository**. From the directory containing your checkout, enter `evlog-lens` (the directory with `Cargo.toml`) and build as shown below. The original [evlog-explorer](https://github.com/Dyrean/evlog-explorer) is the source project for the port; it is not a build dependency and does not need to be checked out alongside this repository.

```text
cd evlog-lens
cargo build --locked
```

The executable is `target/debug/evlog-lens` on Linux/macOS, or `target/debug/evlog-lens.exe` on Windows. `--locked` keeps dependency resolution consistent with the checked-in lockfile. The first build compiles GPUI Kit and its dependencies; subsequent builds reuse Cargo's cache.

### 4. Build and run an optimized executable

Use Cargo to build and launch the release version on any supported platform:

```text
cargo build --release --locked
cargo run --release --locked -- --sample
```

To launch the executable directly after building, use your platform's path syntax.

**Windows PowerShell:**

```powershell
.\target\release\evlog-lens.exe --sample
```

**Linux / macOS:**

```sh
./target/release/evlog-lens --sample
```

These commands produce a native executable, not an installer or a macOS application bundle. Build on the operating system where you intend to run it; these instructions do not configure cross-compilation. A Linux executable still needs compatible system libraries and GPU drivers on its destination machine.

For an optional local Cargo installation:

```text
cargo install --path . --locked
evlog-lens --sample
```

Cargo installs into its binary directory: normally `$HOME/.cargo/bin` on Linux/macOS or `$env:USERPROFILE\.cargo\bin` on Windows. A custom `CARGO_HOME` changes that location. Keep the binary directory on `PATH`.

## Run

Launch an empty workspace, explore the sample incident, jump directly to a scene, or open your own files:

```text
cargo run --locked
cargo run --locked -- --sample
cargo run --locked -- --scene incident
cargo run --locked -- --load examples/sample-evlog.ndjson
cargo run --locked -- --load "api.ndjson" --load "worker.jsonl"
```

Scenes: `sample`, `incident`, `errors`, `json`, `session`. Without `--sample`, `--scene`, or `--load`, the app starts on the welcome screen.

The `--` separates Cargo options from application arguments. Relative file paths are resolved from the current directory. Forward slashes in the relative paths shown here work in both PowerShell and Unix shells.

When running the built executable directly, omit Cargo's separator:

**Windows PowerShell:**

```powershell
.\target\debug\evlog-lens.exe --load "C:\Logs\events.ndjson"
```

**Linux / macOS:**

```sh
./target/debug/evlog-lens --load "/path/to/events.ndjson"
```

Use **Import files** and select multiple logs with Ctrl-click (Cmd-click on macOS) or Shift-click, or drop multiple files anywhere in the window. Selected files are imported together in one batch. `--load` can repeat. Quote file paths containing spaces. The included sample has 50 events, 12 requests, and four sessions.

### Build and startup troubleshooting

- **`cargo` or `rustc` is missing:** reopen your terminal after installing rustup and confirm Cargo's binary directory is on `PATH`.
- **The compiler reports an unsupported edition or dependency Rust-version requirement:** update the stable toolchain with `rustup update stable`, then retry.
- **Windows reports `link.exe` is missing or cannot find a Windows SDK library:** install or repair the Visual Studio C++ workload and Windows SDK, confirm your Rust toolchain uses MSVC, and reopen PowerShell.
- **PowerShell cannot find a built executable:** use the leading `.\` and the `.exe` extension shown above, or launch through `cargo run`.
- **Linux linking fails for `xkbcommon`, `wayland-client`, `xcb`, or `fontconfig`:** install the development packages listed above, not just their runtime libraries.
- **No graphics adapter is available:** update your platform's graphics drivers.
- **A native window cannot open:** launch from an active desktop session. Headless UI integration tests run through `cargo test --locked` without a display session.
- **The Linux file chooser reports a portal error:** check that your desktop's FileChooser portal backend is installed and running in the same user session. You can also open files with `--load` or drag and drop.

## Explore

- Import JSON objects, arrays, `{ "events": [...] }`, JSONL, or NDJSON. Valid entries survive malformed lines; issues retain file and line information. Background imports commit as one batch. Cancel signals the worker during chunked reading and JSON parsing, discards the pending batch, and keeps loaded data. Only one picker or import can run at a time. Clearing logs, loading the sample, or restoring a session ignores results from an already-open picker; close that native dialog before choosing files again.
- Search all JSON fields with unquoted fuzzy text, `"literal phrases"`, exact predicates such as `status:503`, `request:req-011`, `session:sess-local-003`, `user.id:user-3`, or numeric comparisons such as `duration>=1000`. Predicates combine with AND. Duration comparisons use milliseconds. Fuzzy text uses subsequence matching.
- **Source files** shows each file's event count, import issue count, and first/last dated event. Click a source to filter it; use its **×** button to remove it from memory without deleting the original file or changing a saved session. Repeated file names trigger a warning but are still imported, since different files can share a name.
- Click a level badge or HTTP status in the virtualized event table to filter by that exact value without opening the inspector. Active filters appear as individually removable chips. Search example buttons replace the search text while keeping other filters.
- Use quick views for errors, warnings, slow requests, and 5xx responses. Click a source to filter it. **Filters & views** adds level, method, status, ISO 8601 time bounds, and named views. The time-range button cycles all time, 15 minutes, one hour, and 24 hours, ending at the newest imported event.
- Select an event to open the resizable inspector pane and inspect normalized fields, its preserved JSON, and evlog's `why` / `fix`. Expand nested JSON sections or copy the full event to the clipboard. Click request, trace, session, or user IDs to follow exact matches across loaded files.
- **Timeline** shows request/trace events in chronological order, independent of table filters. **Session** groups the session's events by request ID; events without a request ID remain separate. Select any timeline event to inspect it. Escape closes the inspector.
- Switch UTC/local timestamp display, change chronological sort order (via the toolbar button or the sortable `TIME` column header), resize columns or the inspector split, and export matching original objects as NDJSON.

Nothing is uploaded. Logs stay in memory unless you export or click **Save session**. Views are saved when you name and save them. Session and view files use `XDG_DATA_HOME/evlog-lens`, or `HOME/.local/share/evlog-lens` when `XDG_DATA_HOME` is unset. This resolver currently uses those environment variables on every platform. On native Windows, set a per-user data location before launching if `HOME` is unset:

```powershell
$env:XDG_DATA_HOME = $env:LOCALAPPDATA
cargo run --locked
```

That stores data under `%LOCALAPPDATA%\evlog-lens` for that PowerShell session. Without either environment variable, the current implementation falls back to `.local/share/evlog-lens` relative to the working directory. **Restore saved session** appears on the start screen; **Delete saved session** deletes the saved copy. **Clear logs** clears memory and cancels pending imports. Saved filter views exclude source selection and correlation. Existing installations continue using the previous `evlog-explorer-rust` data folder when it exists and the new folder does not, so the rename keeps saved sessions and views accessible.

## Verify headlessly

All unit tests and headless UI integration tests run through Cargo without needing a display server or Python:

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

On Linux, the picker regression test uses `dbus-run-session` to test repeated multi-file selection, cancellation, and non-local URI rejection against a private fake portal, without opening desktop dialogs. This test is skipped if `dbus-run-session` is unavailable.

Tests exercise normalization and fallback IDs, malformed imports, interruption of large JSON/NDJSON parsing, worker shutdown, same-length dataset replacement, source rebasing, correlation, persistence and corruption recovery, atomic concurrent saves, export, sidebar scrolling with 30 sources, compact 1180×720 layout bounds, native text input, virtualized table filtering/selection, JSON tree folding, clipboard copy, and keyboard Escape handling via `gpui-kit`'s `test-support` headless window runner. Import diagnostics remain fully accessible beyond the first 100 issues. Undated events appear after dated events in either table sort direction and in chronological timelines.

## Scope

Desktop layout, minimum 1180×720. Files and parsed events must fit in memory. Normalized timestamps, severity, duration, correlation IDs, and searchable JSON text are prepared once per event. Filter results and summaries are cached until the dataset or query changes; new queries still scan the imported events. This is not a disk-indexed log database. Native OS dialog presentation has not been exercised interactively; picker results and export callbacks are tested headlessly. Duplicate-import warnings compare file names rather than paths or contents. Older sessions without issue source IDs attribute issues by file name; ambiguous issues are retained until the last source with that name is removed. The port uses native files for persistence and ISO timestamps with explicit timezones for custom bounds in place of the web app's IndexedDB and local datetime inputs.

Source sample data and application behavior come from [Dyrean/evlog-explorer](https://github.com/Dyrean/evlog-explorer); see `LICENSE`. GPUI Kit is Apache-2.0 licensed.

## Identity

The lavender lens and mint event lines are native GPUI vector geometry in the app. The matching reusable logo is [`assets/evlog-lens.svg`](assets/evlog-lens.svg), with a PNG export alongside it. The interface uses Inter for controls and IBM Plex Mono for log values and keycap query predicates, on a neutral Graphite dark ramp with semantic error and warning signals.

To regenerate the SVG logo asset from the shared native geometry:

```text
cargo run --locked -- --export-logo assets/evlog-lens.svg
```

## Code layout

- `log/` owns immutable events, normalization, accepted file formats, and search syntax.
- `query.rs` defines plain filters, saved queries, and correlation/inspector vocabulary.
- `workspace.rs` owns collections, mutations, cached results, summaries, and timelines. Callers receive read-only data; every mutation invalidates caches and navigation generation.
- `importer.rs` owns cancellable file reading and job completion/failure. Startup and background imports use the same batch format and source-rebasing rules.
- `storage.rs` owns saved data and legacy discovery. `State::default()` performs no filesystem reads; production startup injects the store.
- `app.rs` owns framework-independent application state, actions, and background polling. `shell.rs` supplies startup options, scenes, key bindings, and GPUI window setup; `main.rs` launches it.
- `ui/` contains the `gpui-kit` / `gpui-component` theme, branding, virtualized event table, sidebar, toolbar, and resizable inspector. It consumes domain timelines and results rather than rebuilding them.
