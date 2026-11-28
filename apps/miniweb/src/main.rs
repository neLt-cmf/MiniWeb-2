#![no_std]
#![no_main]

mod keyboard;

use cmf_wp2_app::lv::{Batch, Class, Ev, Flag, LvError, Obj};
use cmf_wp2_app::stock;
use cmf_wp2_app::{Api, BUTTON, LV};
use companion_rpc::{http_get, Call, Got, HttpHead};

cmf_wp2_app::entry!(main);

const CLICKED: i16 = 7;
const URL: &str = "https://example.com";

fn main(api: &'static Api) -> i32 {
    let Some(lv) = api.lv() else {
        return -95;
    };

    let Some(mut b) = Batch::new() else {
        return -1;
    };

    if stock::font(&mut b).and_then(|_| b.submit(&lv)).is_err() {
        return -1;
    }

    let screen: Result<(Obj, Obj, Obj, Obj, Obj, [Obj; 31]), LvError> = (|| {
        stock::theme(&mut b)?;

        let (page, _bar) = stock::page(&mut b)?;
        let title = stock::title(&mut b, page, "MiniWeb")?;
        let search = stock::row(&mut b, page, "S", "Поиск", "")?;
        let bookmarks = stock::row(&mut b, page, "B", "Закладки", "")?;

        let keyboard_page = b.create(Class::Obj, Obj(0))?;
        b.size(keyboard_page, 466, 466)?;
        b.flags(keyboard_page, &[Flag::Hidden], &[])?;

        let keyboard_title = b.create(Class::Label, keyboard_page)?;
        b.size(keyboard_title, 434, 55)?;
        b.align(keyboard_title, cmf_wp2_app::lv::Align::TopMid, 0, 35)?;
        b.text(keyboard_title, "Введите адрес")?;

        let back = b.create(Class::Btn, keyboard_page)?;
        b.size(back, 90, 42)?;
        b.align(back, cmf_wp2_app::lv::Align::TopLeft, 18, 90)?;
        b.events(back, &[Ev::Clicked])?;

        let back_label = b.create(Class::Label, back)?;
        b.text(back_label, "Назад")?;
        b.align(back_label, cmf_wp2_app::lv::Align::Center, 0, 0)?;
        b.flags(back_label, &[], &[Flag::Clickable, Flag::Scrollable])?;

        b.submit(&lv)?;

        let keys = keyboard::layout(&mut b, keyboard_page, &lv)?;

        Ok((page, title, search, bookmarks, back, keys))
    })();

    let (page, title, search, bookmarks, back, keys) = match screen {
        Ok(v) => v,
        Err(_) => return -1,
    };

    let keyboard_page = Obj(keys[0].0);
    let mut call = Call::new(30_000);
    let mut ids = 0u8;
    let mut buf = [0u8; companion_rpc::MSG_MAX];
    let mut keyboard_open = false;

    loop {
        if let Some(msg) = api.recv(&mut buf) {
            match call.take(msg) {
                Got::Record { index: 0, record, .. } => {
                    let text = match HttpHead::decode(record) {
                        Some(head) if (200..300).contains(&head.code) => "HTTP: Успешно",
                        Some(_) => "HTTP: Ошибка",
                        None => "Ошибка ответа",
                    };

                    if b.text(title, text).and_then(|_| b.submit(&lv)).is_err() {
                        return -1;
                    }
                }
                Got::Status(_) => {
                    if b.text(title, "Нет ответа")
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                }
                _ => {}
            }
        }

        if let Some(id) = call.due(api.now(), &mut ids) {
            if let Some(msg) = http_get(id, URL) {
                let result = api.send(msg.as_bytes());
                if result < 0 {
                    let error = match result {
                        -1 => "Ошибка длины",
                        -11 => "Очередь занята",
                        -107 => "Нет RPC-хоста",
                        _ => "Ошибка отправки",
                    };
                    if b.text(title, error).and_then(|_| b.submit(&lv)).is_err() {
                        return -1;
                    }
                }
            }
        }

        if let Some(e) = api.event(50) {
            if e.kind == BUTTON {
                return 0;
            }

            if e.kind == LV && e.y == CLICKED {
                let object = e.x as u16;

                if object == search.0 && !keyboard_open {
                    keyboard_open = true;
                    if b.flags(page, &[Flag::Hidden], &[])
                        .and_then(|_| b.flags(keyboard_page, &[], &[Flag::Hidden]))
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                } else if object == back.0 && keyboard_open {
                    keyboard_open = false;
                    if b.flags(keyboard_page, &[Flag::Hidden], &[])
                        .and_then(|_| b.flags(page, &[], &[Flag::Hidden]))
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                } else if object == bookmarks.0 {
                    if b.text(title, "Закладки")
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                } else if keyboard_open && keys.iter().any(|key| key.0 == object) {
                    // Ввод символов подключим следующим шагом.
                }
            }
        }
    }
}
