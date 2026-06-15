use iced::widget::{center, text};
use iced::{Element, Size, Task};

const APP_TITLE: &str = "Messenger";
const INITIAL_WINDOW_SIZE: Size = Size::new(1200.0, 800.0);
const LOADING_MESSAGE: &str = "Loading Messenger...";

#[derive(Default)]
struct MessengerApp;

#[derive(Debug, Clone)]
enum Message {}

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
    .run()
}

impl MessengerApp {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {}
    }

    fn view(&self) -> Element<'_, Message> {
        center(text(LOADING_MESSAGE)).into()
    }

    fn title(&self) -> String {
        APP_TITLE.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{APP_TITLE, INITIAL_WINDOW_SIZE, LOADING_MESSAGE};

    #[test]
    fn app_defaults_match_messenger_shell() {
        assert_eq!(APP_TITLE, "Messenger");
        assert_eq!(LOADING_MESSAGE, "Loading Messenger...");
        assert_eq!(INITIAL_WINDOW_SIZE.width, 1200.0);
        assert_eq!(INITIAL_WINDOW_SIZE.height, 800.0);
    }
}
