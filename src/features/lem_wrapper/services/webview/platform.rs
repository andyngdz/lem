use super::WebviewError;

#[cfg(target_os = "linux")]
/// Initializes GTK before WebKitGTK creates the native webview.
pub(super) fn initialize() -> Result<(), WebviewError> {
    gtk::init().map_err(|error| WebviewError::GtkInit(error.to_string()))
}

#[cfg(not(target_os = "linux"))]
/// Initializes platform webview support on systems that do not need GTK setup.
pub(super) fn initialize() -> Result<(), WebviewError> {
    Ok(())
}

#[cfg(target_os = "linux")]
/// Advances pending GTK events for the WebKitGTK-backed webview.
pub(super) fn pump_events() {
    if !gtk::is_initialized_main_thread() {
        return;
    }

    while gtk::events_pending() {
        gtk::main_iteration_do(false);
    }
}

#[cfg(not(target_os = "linux"))]
/// Advances platform webview events on systems that do not need a side loop.
pub(super) fn pump_events() {}

#[cfg(test)]
mod tests {
    use super::pump_events;

    #[test]
    fn pump_events_is_safe_before_webview_initialization() {
        pump_events();
    }
}
