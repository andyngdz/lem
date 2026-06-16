#[cfg(target_os = "linux")]
use std::time::Duration;

use iced::widget::{center, column, text};
use iced::{Color, Element, Size, Subscription, Task, Theme, theme, window};

use super::webview;

const APP_TITLE: &str = "Messenger";
const INITIAL_WINDOW_SIZE: Size = Size::new(420.0, 900.0);
const LOADING_MESSAGE: &str = "Loading Messenger...";
const ERROR_TITLE: &str = "Messenger could not open.";
const ERROR_RECOVERY: &str =
    "Check that desktop webview prerequisites are installed and that Linux is using X11/XWayland.";
#[cfg(target_os = "linux")]
const GTK_EVENT_PUMP_INTERVAL: Duration = Duration::from_millis(16);

#[derive(Debug, Clone, PartialEq, Eq)]
enum WebviewStatus {
    Pending,
    Ready,
    Failed { message: String },
}

struct MessengerApp {
    webview_status: WebviewStatus,
}

#[derive(Debug, Clone)]
enum Message {
    WindowOpened(window::Id),
    WindowSizeReady(window::Id, Size),
    WebviewAttached(Result<(), String>),
    WindowResized(window::Id, Size),
    #[cfg(target_os = "linux")]
    PlatformEventsRequested,
}

/// Runs the Messenger desktop application.
pub fn run() -> iced::Result {
    iced::application(
        MessengerApp::default,
        MessengerApp::update,
        MessengerApp::view,
    )
    .title(MessengerApp::title)
    .window_size(INITIAL_WINDOW_SIZE)
    .centered()
    .resizable(true)
    .transparent(true)
    .style(MessengerApp::style)
    .subscription(MessengerApp::subscription)
    .run()
}

impl Default for MessengerApp {
    fn default() -> Self {
        Self {
            webview_status: WebviewStatus::Pending,
        }
    }
}

impl MessengerApp {
    fn update(&mut self, message: Message) -> Task<Message> {
        webview::pump_platform_events();

        match message {
            Message::WindowOpened(window_id) => {
                window::size(window_id).map(move |size| Message::WindowSizeReady(window_id, size))
            }
            Message::WindowSizeReady(window_id, size) => {
                window::run(window_id, move |native_window| {
                    webview::attach_messenger_webview(native_window, size)
                        .map_err(startup_error_message)
                })
                .map(Message::WebviewAttached)
            }
            Message::WebviewAttached(Ok(())) => {
                self.webview_status = WebviewStatus::Ready;
                Task::none()
            }
            Message::WebviewAttached(Err(message)) => {
                self.webview_status = WebviewStatus::Failed { message };
                Task::none()
            }
            Message::WindowResized(_window_id, size) => {
                if let Err(error) = webview::resize_messenger_webview(size) {
                    self.webview_status = WebviewStatus::Failed {
                        message: startup_error_message(error),
                    };
                }

                Task::none()
            }
            #[cfg(target_os = "linux")]
            Message::PlatformEventsRequested => Task::none(),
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
            platform_events_subscription(),
        ])
    }
}

fn startup_error_message(error: webview::WebviewError) -> String {
    format!("{error}\n{ERROR_RECOVERY}")
}

#[cfg(target_os = "linux")]
fn platform_events_subscription() -> Subscription<Message> {
    iced::time::every(GTK_EVENT_PUMP_INTERVAL).map(|_| Message::PlatformEventsRequested)
}

#[cfg(not(target_os = "linux"))]
fn platform_events_subscription() -> Subscription<Message> {
    Subscription::none()
}

#[cfg(test)]
mod tests {
    use super::{
        APP_TITLE, ERROR_RECOVERY, INITIAL_WINDOW_SIZE, LOADING_MESSAGE, MessengerApp, Theme,
        WebviewStatus, startup_error_message,
    };
    use crate::features::messenger_wrapper::services::webview::WebviewError;

    #[test]
    fn app_defaults_match_messenger_shell() {
        assert_eq!(APP_TITLE, "Messenger");
        assert_eq!(LOADING_MESSAGE, "Loading Messenger...");
        assert_eq!(INITIAL_WINDOW_SIZE.width, 420.0);
        assert_eq!(INITIAL_WINDOW_SIZE.height, 900.0);
    }

    #[test]
    fn app_starts_with_pending_webview_status() {
        let app = MessengerApp::default();

        assert_eq!(app.webview_status, WebviewStatus::Pending);
    }

    #[test]
    fn app_ready_style_lets_webview_surface_show_through() {
        let app = MessengerApp {
            webview_status: WebviewStatus::Ready,
        };
        let style = app.style(&Theme::Dark);

        assert_eq!(style.background_color, iced::Color::TRANSPARENT);
    }

    #[test]
    fn app_pending_style_keeps_visible_loading_background() {
        let app = MessengerApp::default();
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
