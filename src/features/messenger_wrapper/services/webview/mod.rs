mod bounds;
mod ipc;
mod platform;
mod profile;

use std::cell::RefCell;
use std::io;
use std::path::PathBuf;

use iced::Size;
use thiserror::Error;
use wry::raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};
use wry::{WebContext, WebView, WebViewBuilder};

const MESSENGER_URL: &str = "https://www.facebook.com/messages";

thread_local! {
    static WEBVIEW_RUNTIME: RefCell<Option<WebviewRuntime>> = const { RefCell::new(None) };
}

/// Errors returned when the Messenger webview cannot be created or updated.
#[derive(Debug, Error)]
pub(crate) enum WebviewError {
    #[error("app data directory is unavailable on this platform")]
    AppDataDirectoryUnavailable,

    #[error("failed to create Messenger profile directory `{path}`")]
    ProfileDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[cfg(target_os = "linux")]
    #[error("failed to initialize GTK for WebKitGTK: {0}")]
    GtkInit(String),

    #[error("failed to create Messenger webview")]
    Create(#[source] wry::Error),

    #[error("failed to resize Messenger webview")]
    Resize(#[source] wry::Error),
}

struct WebviewRuntime {
    webview: WebView,
    _context: WebContext,
}

struct IcedWindowReference<'a> {
    window: &'a dyn iced::window::Window,
}

impl HasWindowHandle for IcedWindowReference<'_> {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.window.window_handle()
    }
}

/// Attaches the Messenger webview to the iced native window.
pub(crate) fn attach_messenger_webview(
    window: &dyn iced::window::Window,
    size: Size,
) -> Result<(), WebviewError> {
    platform::initialize()?;

    WEBVIEW_RUNTIME.with(|runtime_cell| {
        let mut runtime = runtime_cell.borrow_mut();

        if let Some(existing_runtime) = runtime.as_ref() {
            return set_webview_bounds(existing_runtime, size);
        }

        let created_runtime = create_webview_runtime(window, size)?;
        runtime.replace(created_runtime);
        Ok(())
    })
}

/// Resizes the attached Messenger webview to fill the iced window.
pub(crate) fn resize_messenger_webview(size: Size) -> Result<(), WebviewError> {
    WEBVIEW_RUNTIME.with(|runtime_cell| {
        let runtime = runtime_cell.borrow();

        if let Some(existing_runtime) = runtime.as_ref() {
            set_webview_bounds(existing_runtime, size)?;
        }

        Ok(())
    })
}

/// Advances platform event loops required by the embedded webview.
pub(crate) fn pump_platform_events() {
    platform::pump_events();
}

fn create_webview_runtime(
    window: &dyn iced::window::Window,
    size: Size,
) -> Result<WebviewRuntime, WebviewError> {
    let mut context = profile::create_web_context()?;
    let parent_window = IcedWindowReference { window };
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(MESSENGER_URL)
        .with_bounds(bounds::webview_bounds(size))
        .with_initialization_script(ipc::NOTIFICATION_BRIDGE_SCRIPT)
        .with_ipc_handler(ipc::handle_request)
        .with_clipboard(true)
        .build_as_child(&parent_window)
        .map_err(WebviewError::Create)?;

    Ok(WebviewRuntime {
        webview,
        _context: context,
    })
}

fn set_webview_bounds(runtime: &WebviewRuntime, size: Size) -> Result<(), WebviewError> {
    runtime
        .webview
        .set_bounds(bounds::webview_bounds(size))
        .map_err(WebviewError::Resize)
}
