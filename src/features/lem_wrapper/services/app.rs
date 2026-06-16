use std::time::Duration;

use iced::widget::{center, column, text};
use iced::{Color, Element, Size, Subscription, Task, Theme, theme, window};

use super::{tray, webview};

const APP_TITLE: &str = "Lem";
const INITIAL_WINDOW_SIZE: Size = Size::new(420.0, 900.0);
const LOADING_MESSAGE: &str = "Loading Lem...";
const ERROR_TITLE: &str = "Lem could not open.";
const ERROR_RECOVERY: &str =
    "Check that desktop webview prerequisites are installed and that Linux is using X11/XWayland.";
#[cfg(target_os = "linux")]
const EVENT_TICK_INTERVAL: Duration = Duration::from_millis(16);
#[cfg(not(target_os = "linux"))]
const EVENT_TICK_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
enum WebviewStatus {
    Pending,
    Ready,
    Failed { message: String },
}

struct LemApp {
    webview_status: WebviewStatus,
    window_id: Option<window::Id>,
}

#[derive(Debug, Clone)]
enum Message {
    WindowOpened(window::Id),
    WindowSizeReady(window::Id, Size),
    WebviewAttached(Result<(), String>),
    WindowResized(window::Id, Size),
    CloseRequested,
    Tick,
}

/// Runs the Lem desktop application.
pub fn run() -> iced::Result {
    iced::application(LemApp::default, LemApp::update, LemApp::view)
        .title(LemApp::title)
        .window_size(INITIAL_WINDOW_SIZE)
        .centered()
        .resizable(true)
        .transparent(true)
        // Keep the process running when the window is closed; `CloseRequested`
        // hides the window to the tray instead of exiting (see `update`).
        .exit_on_close_request(false)
        .style(LemApp::style)
        .subscription(LemApp::subscription)
        .run()
}

impl Default for LemApp {
    fn default() -> Self {
        Self {
            webview_status: WebviewStatus::Pending,
            window_id: None,
        }
    }
}

impl LemApp {
    fn update(&mut self, message: Message) -> Task<Message> {
        webview::pump_platform_events();

        match message {
            Message::WindowOpened(window_id) => {
                self.window_id = Some(window_id);
                window::size(window_id).map(move |size| Message::WindowSizeReady(window_id, size))
            }
            Message::WindowSizeReady(window_id, size) => {
                window::run(window_id, move |native_window| {
                    webview::attach_lem_webview(native_window, size).map_err(startup_error_message)
                })
                .map(Message::WebviewAttached)
            }
            Message::WebviewAttached(Ok(())) => {
                self.webview_status = WebviewStatus::Ready;

                if let Err(error) = tray::ensure_built() {
                    tracing::warn!(error = %error, "failed to build the system tray");
                }

                Task::none()
            }
            Message::WebviewAttached(Err(message)) => {
                self.webview_status = WebviewStatus::Failed { message };
                Task::none()
            }
            Message::WindowResized(_window_id, size) => {
                if let Err(error) = webview::resize_lem_webview(size) {
                    self.webview_status = WebviewStatus::Failed {
                        message: startup_error_message(error),
                    };
                }

                Task::none()
            }
            Message::CloseRequested => {
                let Some(window_id) = self.window_id else {
                    return Task::none();
                };

                if let Err(error) = super::background_notice::notify_running_in_background_once() {
                    tracing::warn!(error = %error, "failed to show background notice");
                }

                window::set_mode(window_id, window::Mode::Hidden)
            }
            Message::Tick => {
                let tasks: Vec<Task<Message>> = tray::poll_actions()
                    .into_iter()
                    .filter_map(|action| self.tray_action_task(action))
                    .collect();

                Task::batch(tasks)
            }
        }
    }

    fn tray_action_task(&self, action: tray::TrayAction) -> Option<Task<Message>> {
        let window_id = self.window_id?;

        match action {
            tray::TrayAction::Open => Some(Task::batch([
                window::set_mode(window_id, window::Mode::Windowed),
                window::gain_focus(window_id),
            ])),
            tray::TrayAction::Quit => Some(window::close(window_id)),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match &self.webview_status {
            WebviewStatus::Pending => center(text(LOADING_MESSAGE)).into(),
            WebviewStatus::Ready => center(text("")).into(),
            WebviewStatus::Failed { message } => center(
                column![text(ERROR_TITLE).size(24), text(message).size(16)]
                    .spacing(12)
                    .max_width(720),
            )
            .padding(24)
            .into(),
        }
    }

    fn title(&self) -> String {
        APP_TITLE.to_owned()
    }

    fn style(&self, theme: &Theme) -> theme::Style {
        let mut style = theme::default(theme);

        if self.webview_status == WebviewStatus::Ready {
            style.background_color = Color::TRANSPARENT;
        }

        style
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            window::open_events().map(Message::WindowOpened),
            window::resize_events()
                .map(|(window_id, size)| Message::WindowResized(window_id, size)),
            // Single-window app: a close request always targets the main window,
            // so the emitted id is ignored in favor of the tracked `self.window_id`.
            window::close_requests().map(|_window_id| Message::CloseRequested),
            event_tick_subscription(),
        ])
    }
}

fn startup_error_message(error: webview::WebviewError) -> String {
    format!("{error}\n{ERROR_RECOVERY}")
}

fn event_tick_subscription() -> Subscription<Message> {
    iced::time::every(EVENT_TICK_INTERVAL).map(|_| Message::Tick)
}

#[cfg(test)]
mod tests {
    use super::{
        APP_TITLE, ERROR_RECOVERY, INITIAL_WINDOW_SIZE, LOADING_MESSAGE, LemApp, Theme,
        WebviewStatus, startup_error_message,
    };
    use crate::features::lem_wrapper::services::webview::WebviewError;

    #[test]
    fn app_defaults_match_lem_shell() {
        assert_eq!(APP_TITLE, "Lem");
        assert_eq!(LOADING_MESSAGE, "Loading Lem...");
        assert_eq!(INITIAL_WINDOW_SIZE.width, 420.0);
        assert_eq!(INITIAL_WINDOW_SIZE.height, 900.0);
    }

    #[test]
    fn app_starts_with_pending_webview_status() {
        let app = LemApp::default();

        assert_eq!(app.webview_status, WebviewStatus::Pending);
    }

    #[test]
    fn app_ready_style_lets_webview_surface_show_through() {
        let app = LemApp {
            webview_status: WebviewStatus::Ready,
            window_id: None,
        };
        let style = app.style(&Theme::Dark);

        assert_eq!(style.background_color, iced::Color::TRANSPARENT);
    }

    #[test]
    fn app_pending_style_keeps_visible_loading_background() {
        let app = LemApp::default();
        let style = app.style(&Theme::Dark);

        assert_ne!(style.background_color, iced::Color::TRANSPARENT);
    }

    #[test]
    fn startup_error_message_includes_recovery_action() {
        let message = startup_error_message(WebviewError::AppDataDirectoryUnavailable);

        assert!(message.contains("app data directory"));
        assert!(message.contains(ERROR_RECOVERY));
    }
}
