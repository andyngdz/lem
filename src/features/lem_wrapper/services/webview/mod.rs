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

const LEM_URL: &str = "https://www.facebook.com/messages";

thread_local! {
    static WEBVIEW_RUNTIME: RefCell<Option<WebviewRuntime>> = const { RefCell::new(None) };
}

/// Errors returned when the Lem webview cannot be created or updated.
#[derive(Debug, Error)]
pub(crate) enum WebviewError {
    #[error("app data directory is unavailable on this platform")]
    AppDataDirectoryUnavailable,

    #[error("failed to create Lem profile directory `{path}`")]
    ProfileDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[cfg(target_os = "linux")]
    #[error("failed to initialize GTK for WebKitGTK: {0}")]
    GtkInit(String),

    #[error("failed to create Lem webview")]
    Create(#[source] wry::Error),

    #[error("failed to resize Lem webview")]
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

/// Attaches the Lem webview to the iced native window.
pub(crate) fn attach_lem_webview(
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

/// Resizes the attached Lem webview to fill the iced window.
pub(crate) fn resize_lem_webview(size: Size) -> Result<(), WebviewError> {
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

/// Returns the local app data directory used by Lem services.
pub(crate) fn app_data_directory() -> Result<PathBuf, WebviewError> {
    let profile_directory = profile::lem_profile_directory()?;
    let Some(data_directory) = profile_directory.parent() else {
        return Err(WebviewError::AppDataDirectoryUnavailable);
    };

    Ok(data_directory.to_path_buf())
}

fn create_webview_runtime(
    window: &dyn iced::window::Window,
    size: Size,
) -> Result<WebviewRuntime, WebviewError> {
    let mut context = profile::create_web_context()?;
    let parent_window = IcedWindowReference { window };
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(LEM_URL)
        .with_bounds(bounds::webview_bounds(size))
        .with_initialization_script(ipc::initialization_script())
        .with_ipc_handler(ipc::handle_request)
        .with_clipboard(true);
    #[cfg(target_os = "windows")]
    let webview = builder
        .build(&parent_window)
        .map_err(WebviewError::Create)?;
    #[cfg(not(target_os = "windows"))]
    let webview = builder
        .build_as_child(&parent_window)
        .map_err(WebviewError::Create)?;

    // Re-assert the cropped bounds after construction. The WebView2 controller
    // does not reliably honor the builder bounds for its first paint, which
    // briefly shows the Facebook top bar before the crop takes effect.
    webview
        .set_bounds(bounds::webview_bounds(size))
        .map_err(WebviewError::Resize)?;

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
