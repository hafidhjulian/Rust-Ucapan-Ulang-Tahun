// Menggunakan library Iced untuk membuat GUI di Rust
// Pastikan menambahkan `iced = "0.12"` di Cargo.toml Anda

use iced::widget::{button, column, container, text, row};
use iced::{Alignment, Color, Element, Length, Sandbox, Settings, Theme, Font};

pub fn main() -> iced::Result {
    // Menggunakan pengaturan kustom untuk memuat font jika diperlukan
    BirthdayApp::run(Settings::default())
}

// Mendefinisikan font khusus untuk emoji jika sistem tidak mendukungnya secara default
// Catatan: Di lingkungan produksi, Anda perlu menyertakan file font .ttf
const EMOJI_FONT: Font = Font::with_name("Apple Color Emoji");
const MAIN_FONT: Font = Font::DEFAULT;

struct BirthdayApp {
    is_surprise_revealed: bool,
    click_count: i32,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    RevealSurprise,
}

impl Sandbox for BirthdayApp {
    type Message = Message;

    fn new() -> Self {
        Self {
            is_surprise_revealed: false,
            click_count: 0,
        }
    }

    fn title(&self) -> String {
        String::from("Rustacean Birthday Celebration 🦀")
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::RevealSurprise => {
                self.is_surprise_revealed = true;
                self.click_count += 1;
            }
        }
    }

    fn view(&self) -> Element<Message> {
        // Judul dengan emoji yang digabungkan kembali
        let title = column![
            row![
                text("🎉")
                    .size(50)
                    .font(EMOJI_FONT) // Mengarahkan ke font emoji
                    .style(Color::from_rgb(1.0, 0.84, 0.0)),
                text("SELAMAT ULANG TAHUN")
                    .size(50)
                    .font(MAIN_FONT) // Mengarahkan ke font emoji
                    .style(Color::from_rgb(1.0, 0.84, 0.0)),
                text("🎂")
                    .size(50)
                    .font(EMOJI_FONT) // Mengarahkan ke font emoji
                    .style(Color::from_rgb(1.0, 0.84, 0.0)),
            ].spacing(10).align_items(Alignment::Center)
        ]
        .spacing(15)
        .align_items(Alignment::Center);

        let subtitle = text("Untuk Developer Rust Terhebat")
            .font(MAIN_FONT)
            .size(22)
            .style(Color::from_rgb(0.7, 0.7, 0.7));

        let button_label = if self.click_count == 0 {
            column![
                row![
                    text("Buka Hadiah Digital ")
                        .font(MAIN_FONT)
                        .size(20),
                    text("🎁")
                        .font(EMOJI_FONT)
                        .size(20),
                ]
            ]
        } else {
            column![
                row![
                    text("Klik Lagi! ")
                        .font(MAIN_FONT)
                        .size(20),
                    text("✨")
                        .font(EMOJI_FONT)
                        .size(20),
                ]
            ]
        };

        let surprise_button = button(button_label)
        .padding(20)
        .style(iced::theme::Button::Primary)
        .on_press(Message::RevealSurprise);

        let separator = text("🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉🎉")
            .font(EMOJI_FONT)
            .style(Color::from_rgb(0.4, 0.4, 0.4));

        let mut content = column![
            title,
            subtitle,
            separator,
            surprise_button
        ]
        .spacing(25)
        .align_items(Alignment::Center);

        if self.is_surprise_revealed {
            let message_box = column![
                row![
                    text("🚀")
                        .font(EMOJI_FONT)
                        .size(18)
                        .style(Color::from_rgb(0.0, 1.0, 0.5)),
                    text("Mematikan Bug... SELESAI")
                        .font(MAIN_FONT)
                        .size(18)
                        .style(Color::from_rgb(0.0, 1.0, 0.5)),
                ].spacing(10).align_items(Alignment::Center),
                row![
                    text("💎")
                        .font(EMOJI_FONT)
                        .size(18)
                        .style(Color::from_rgb(0.0, 0.8, 1.0)),
                    text("Kebahagiaan... Dioptimasi 100%")
                        .font(MAIN_FONT)
                        .size(18)
                        .style(Color::from_rgb(0.0, 0.8, 1.0)),
                ].spacing(10).align_items(Alignment::Center),
                text("Semoga hidupmu se-stabil 'Rust Stable' dan se-cepat 'Release Mode'!")
                    .size(20)
                    .horizontal_alignment(iced::alignment::Horizontal::Center),
                row![
                    text("🦀").size(40).font(EMOJI_FONT),
                    text(format!(" x {}", self.click_count)).size(30).style(Color::from_rgb(1.0, 0.4, 0.4)),
                ].spacing(10).align_items(Alignment::Center)
            ]
            .spacing(15)
            .align_items(Alignment::Center);

            content = content.push(message_box);
        }

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}
