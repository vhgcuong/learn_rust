use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill, Theme};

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
            .on_press(Message::Decrement),

        button("Reset")
            .on_press(Message::Reset),

        button(" + ")
            .on_press(Message::Increment),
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
