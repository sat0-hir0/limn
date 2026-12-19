//! Limn UI bin.
//!
//! Boots a gpui application and opens a single window whose root view
//! is `Shell`. With no argument it shows the embedded Welcome document
//! (VS Code's welcome tab equivalent); with a path it loads that `.md`
//! via `limn-service`. `Shell` owns which top-level view (editor,
//! palette, settings) is on screen and switches between them on the
//! shortcuts in `limn_ui::shell::SHORTCUTS`. The editor slot is
//! read-only unless `LIMN_FEAT_EDIT` is set, in which case it is
//! editable (ADR-0006).

use std::path::{Path, PathBuf};

use gpui::{px, size, App, AppContext, Bounds, SharedString, WindowBounds, WindowOptions};
use gpui_component::Root;
use gpui_platform::application;

use limn_core::markdown;
use limn_service::{Document, Vault};
use limn_ui::shell::{self, Shell};
use limn_ui::FeatureFlags;

const WELCOME_MD: &str = include_str!("welcome.md");
const WELCOME_TITLE: &str = "Welcome";

fn main() {
    let document = match std::env::args().nth(1) {
        Some(arg) => {
            let path = PathBuf::from(arg);
            match load_document(&path) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("limn-ui: failed to load {}: {e}", path.display());
                    std::process::exit(1);
                }
            }
        }
        None => welcome_document(),
    };

    let title: SharedString = document
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .map_or_else(|| "(unnamed)".to_string(), String::from)
        .into();
    let text = document.text;
    let blocks = document.blocks;
    let flags = FeatureFlags::from_env();

    application().run(move |cx: &mut App| {
        gpui_component::init(cx);
        cx.bind_keys(limn_ui::editor_key_bindings());
        cx.bind_keys(shell::key_bindings());

        let bounds = Bounds::centered(None, size(px(900.0), px(700.0)), cx);
        // gpui opens windows asynchronously; activate the app once the
        // main window exists.
        let open = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                let shell = cx.new(|cx| {
                    if flags.edit {
                        Shell::with_editor(title, blocks, text, window, cx)
                    } else {
                        Shell::new(title, blocks, cx)
                    }
                });
                shell.update(cx, |shell, cx| shell.focus_initial(window, cx));
                cx.new(|cx| Root::new(shell, window, cx))
            },
        );
        cx.spawn(async move |cx| {
            open.await.expect("opening the main window should succeed"); // limn:allow-panic: window creation failure is unrecoverable at startup
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}

fn load_document(path: &Path) -> Result<Document, limn_service::OpenError> {
    if path.is_dir() {
        return Vault::new(path).open_first_md();
    }
    Vault::open_path(path)
}

/// The built-in Welcome document shown when limn-ui is launched
/// without a path argument. Bytes are baked into the binary via
/// `include_str!`, so the app has no runtime dependency on the repo
/// layout.
fn welcome_document() -> Document {
    let body = WELCOME_MD.replace("{VERSION}", env!("CARGO_PKG_VERSION"));
    Document {
        path: PathBuf::from(WELCOME_TITLE),
        blocks: markdown::parse(&body),
        text: body,
    }
}
