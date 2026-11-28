#![no_std]
#![no_main]

use cmf_wp2_app::prelude::*;

#[app]
fn main() -> impl App {
    Window::new("MiniWeb")
        .child(
            Column::new()
                .child(Text::new("MiniWeb"))
                .child(Text::new("Ваш браузер для часов"))
                .child(Text::new("Скоро здесь появится поиск"))
        )
}
