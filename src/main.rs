#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() -> iced::Result {
    tracing_subscriber::fmt::init();
    lem::run()
}
