use std::time::Duration;

use iced::widget::{center, column, text};
use iced::{Color, Element, Size, Subscription, Task, Theme, theme, window};

use super::{background_notice, tray, webview};

const APP_TITLE: &str = "Lem";
const INITIAL_WINDOW_SIZE: Size = Size::new(420.0, 900.0);
const LEM_ICON_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/lem.png"));
const LOADING_MESSAGE: &str = "Loading Lem...";
const ERROR_TITLE: &str = "Lem could not open.";
const ERROR_RECOVERY: &str =
    "Check that desktop webview prerequisites are installed and that Linux is using X11/XWayland.";
#[cfg(target_os = "linux")]
const TRAY_EVENT_POLL_INTERVAL: Duration = Duration::from_millis(16);
#[cfg(not(target_os = "linux"))]
const TRAY_EVENT_POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
enum WebviewStatus {
    Pending,
    Ready,
    Failed { message: String },
}

struct LemApp {
    webview_status: WebviewStatus,
    main_window_id: Option<window::Id>,
}

#[derive(Debug, Clone)]
enum Message {
    WindowOpened(window::Id),
    WindowSizeReady(window::Id, Size),
    WebviewAttached(Result<(), String>),
    WindowResized(window::Id, Size),
    CloseRequested(window::Id),
    Tick,
}

/// Runs the Lem desktop application.
pub fn run() -> iced::Result {
    iced::application(LemApp::default, LemApp::update, LemApp::view)
        .title(LemApp::title)
        .window(lem_window_settings())
        .style(LemApp::style)
        .subscription(LemApp::subscription)
        .run()
}

impl Default for LemApp {
    fn default() -> Self {
        Self {
            webview_status: WebviewStatus::Pending,
            main_window_id: None,
        }
    }
}

impl LemApp {
    fn update(&mut self, message: Message) -> Task<Message> {
        webview::pump_platform_events();

        match message {
            Message::WindowOpened(window_id) => {
                self.main_window_id = Some(window_id);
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
            Message::CloseRequested(window_id) => self.hide_window(window_id),
            Message::Tick => self.apply_tray_actions(),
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
            window::close_requests().map(Message::CloseRequested),
            window::resize_events()
                .map(|(window_id, size)| Message::WindowResized(window_id, size)),
            tray_events_subscription(),
        ])
    }

    fn hide_window(&mut self, window_id: window::Id) -> Task<Message> {
        self.main_window_id = Some(window_id);
        if let Err(error) = tray::ensure_built() {
            tracing::warn!(%error, "failed to build Lem tray icon");
            return Task::none();
        }

        if let Err(error) = background_notice::notify_running_in_background_once() {
            tracing::warn!(%error, "failed to show Lem background notice");
        }

        window::set_mode(window_id, window::Mode::Hidden)
    }

    fn apply_tray_actions(&self) -> Task<Message> {
        let Some(window_id) = self.main_window_id else {
            return Task::none();
        };

        Task::batch(
            tray::poll_actions()
                .into_iter()
                .map(|tray_action| tray_action_task(window_id, tray_action)),
        )
    }
}

fn tray_action_task(window_id: window::Id, tray_action: tray::TrayAction) -> Task<Message> {
    match tray_action {
        tray::TrayAction::Open => show_window_task(window_id),
        tray::TrayAction::SignOut => {
            if let Err(error) = webview::sign_out() {
                tracing::warn!(%error, "failed to sign out Lem webview");
            }

            show_window_task(window_id)
        }
        tray::TrayAction::Quit => window::close(window_id),
    }
}

fn show_window_task(window_id: window::Id) -> Task<Message> {
    window::set_mode(window_id, window::Mode::Windowed).chain(window::gain_focus(window_id))
}

fn startup_error_message(error: webview::WebviewError) -> String {
    format!("{error}\n{ERROR_RECOVERY}")
}

fn lem_window_settings() -> window::Settings {
    window::Settings {
        size: INITIAL_WINDOW_SIZE,
        position: window::Position::Centered,
        resizable: true,
        transparent: true,
        icon: lem_window_icon(),
        exit_on_close_request: false,
        ..window::Settings::default()
    }
}

fn lem_window_icon() -> Option<window::Icon> {
    let Ok(icon) = image::load_from_memory_with_format(LEM_ICON_PNG, image::ImageFormat::Png)
    else {
        return None;
    };
    let icon = icon.into_rgba8();

    window::icon::from_rgba(icon.to_vec(), icon.width(), icon.height()).ok()
}

fn tray_events_subscription() -> Subscription<Message> {
    iced::time::every(TRAY_EVENT_POLL_INTERVAL).map(|_| Message::Tick)
}

#[cfg(test)]
mod tests;
