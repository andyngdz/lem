fn main() -> iced::Result {
    tracing_subscriber::fmt::init();
    messenger_desktop_app::run()
}
