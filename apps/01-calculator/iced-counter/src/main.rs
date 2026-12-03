use iced::widget::{button, column, container, row, text};
use iced::{Background, Border, Element, Fill, Theme, Color, Shadow, Vector};

const APP_NAME: &str = "Rust Iced Counter";

fn main() -> iced::Result {
    iced::application(
        Counter::default,
        update,
        view,
    )
    .title(APP_NAME)
    .theme(Theme::Dark)
    .window_size((480.0, 320.0))
    .centered()
    .run()
}

// Application Events
#[derive(Debug, Clone, Copy)]
enum Message {
    Increment,
    Decrement,
    Reset,
}

// Application State
#[derive(Default)]
struct Counter {
    value: i32
}

// Application Logic
fn update(
    state: &mut Counter,
    message: Message,
) {
    match message {
        Message::Increment => {
            state.value += 1;
        }

        Message::Decrement => {
            state.value -= 1;
        }

        Message::Reset => {
            state.value = 0;
        }
    }
}

// User Interface
fn view(
    state: &Counter,
) -> Element<'_, Message> {
    let controls = row![
        button(" - ")
            .on_press(Message::Decrement)
            .padding([13, 24])
            .style(|_: &Theme, _| button::Style {
                background: Some(Background::Color(
                    Color::from_rgb8(24, 24, 27)
                )),
                text_color: Color::from_rgb8(255, 255, 255),
                border: Border {
                    radius: 40.0.into(),
                    width: 2.0,
                    color: Color::from_rgb8(148, 163, 184),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                    offset: iced::Vector::new(0.0, 3.0),
                    blur_radius: 18.0,
                },
                ..Default::default()
            }),

        button("Reset")
            .on_press(Message::Reset)
            .padding([13, 24])
            .style(|_: &Theme, _| button::Style {
                background: Some(Background::Color(
                    Color::from_rgb8(24, 24, 27)
                )),
                text_color: Color::from_rgb8(255, 255, 255),
                border: Border {
                    radius: 40.0.into(),
                    width: 2.0,
                    color: Color::from_rgb8(148, 163, 184),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                    offset: Vector::new(0.0, 3.0),
                    blur_radius: 18.0,
                },
                ..Default::default()
            }),

        button(" + ")
            .on_press(Message::Increment)
            .padding([13, 24])
            .style(|_: &Theme, _| button::Style {
                background: Some(Background::Color(
                    Color::from_rgb8(24, 24, 27)
                )),
                text_color: Color::from_rgb8(255, 255, 255),
                border: Border {
                    radius: 40.0.into(),
                    width: 2.0,
                    color: Color::from_rgb8(148, 163, 184),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                    offset: Vector::new(0.0, 3.0),
                    blur_radius: 18.0,
                },
                ..Default::default()
            }),
    ]
    .spacing(15);

    let content = column![
        text("RUST COUNTER").size(24),

        text(state.value).size(72),

        controls,
    ]
    .spacing(20)
    .align_x(iced::Alignment::Center);

    container(content)
        .center_x(Fill)
        .center_y(Fill)
        .into()
}
