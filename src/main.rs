use dev_tools::DevToolsApp;
use iced::{Application, Font, Pixels, Settings};

// Embed JetBrains Mono font for terminal output
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/JetBrainsMono-Regular.ttf");

fn main() -> iced::Result {
    let fira_sans_font = Font::with_name("Fira Sans");

    DevToolsApp::run(Settings {
        window: iced::window::Settings {
            size: iced::Size::new(1280.0, 720.0),
            min_size: Some(iced::Size::new(900.0, 550.0)),
            ..Default::default()
        },
        fonts: vec![
            iced_aw::BOOTSTRAP_FONT_BYTES.into(),
            JETBRAINS_MONO.into(),
        ],
        default_font: fira_sans_font,
        default_text_size: Pixels(15.0),
        ..Default::default()
    })
}

