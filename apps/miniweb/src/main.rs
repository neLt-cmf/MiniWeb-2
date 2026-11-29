#![no_std]
#![no_main]

mod keyboard;

use cmf_wp2_app::lv::{Align, Batch, Class, Flag, LvError, Obj};
use cmf_wp2_app::stock;
use cmf_wp2_app::{Api, BUTTON, LV};
use companion_rpc::{Call, Got, HttpHead, http_get};

cmf_wp2_app::entry!(main);

const CLICKED: i16 = 7;

struct Screen {
    page: Obj,
    title: Obj,
    search: Obj,
    bookmarks: Obj,
    keyboard_page: Obj,
    keyboard_title: Obj,
    input_label: Obj,
    letters: [Obj; 31],
    numbers: [Obj; 31],
    symbols: [Obj; 31],
    mode: Obj,
    space: Obj,
    backspace: Obj,
    send: Obj,
}

fn key_text(mode: u8, index: usize) -> &'static str {
    let row = index / 11;
    let col = index % 11;

    match mode {
        0 => match row {
            0 => keyboard::ROW1[col],
            1 => keyboard::ROW2[col],
            _ => keyboard::ROW3[index - 22],
        },
        1 => match row {
            0 => keyboard::NUM1[col],
            1 => keyboard::NUM2[col],
            _ => keyboard::NUM3[index - 22],
        },
        _ => match row {
            0 => keyboard::SYM1[col],
            1 => keyboard::SYM2[col],
            _ => keyboard::SYM3[index - 22],
        },
    }
}

fn google_url<'a>(query: &[u8], out: &'a mut [u8; 123]) -> Option<&'a str> {
    let prefix = b"https://google.com/search?q=";
    out[..prefix.len()].copy_from_slice(prefix);
    let mut len = prefix.len();
    const HEX: &[u8; 16] = b"0123456789ABCDEF";

    for &byte in query {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            if len + 1 > out.len() {
                return None;
            }
            out[len] = byte;
            len += 1;
        } else {
            if len + 3 > out.len() {
                return None;
            }
            out[len] = b'%';
            out[len + 1] = HEX[(byte >> 4) as usize];
            out[len + 2] = HEX[(byte & 15) as usize];
            len += 3;
        }
    }

    core::str::from_utf8(&out[..len]).ok()
}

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

    let screen: Result<Screen, LvError> = (|| {
        stock::theme(&mut b)?;

        let (page, _) = stock::page(&mut b)?;
        let title = stock::title(&mut b, page, "MiniWeb")?;
        let search = stock::row(&mut b, page, "S", "Поиск", "")?;
        let bookmarks = stock::row(&mut b, page, "B", "Закладки", "")?;

        let keyboard_page = b.create(Class::Obj, Obj(0))?;
        b.size(keyboard_page, 466, 466)?;
        b.flags(keyboard_page, &[Flag::Hidden], &[])?;

        let keyboard_title = b.create(Class::Label, keyboard_page)?;
        b.size(keyboard_title, 434, 55)?;
        b.align(keyboard_title, Align::TopMid, 0, 35)?;
        b.text(keyboard_title, "Введите текст — АБВ")?;

        let input_label = b.create(Class::Label, keyboard_page)?;
        b.size(input_label, 434, 40)?;
        b.align(input_label, Align::TopMid, 0, 140)?;
        b.text(input_label, "")?;

        b.submit(&lv)?;

        let letters = keyboard::layout(&mut b, keyboard_page, &lv)?;
        let numbers = keyboard::layout_numbers(&mut b, keyboard_page, &lv)?;
        let symbols = keyboard::layout_symbols(&mut b, keyboard_page, &lv)?;

        let mode = keyboard::key(&mut b, keyboard_page, "АБВ/123", 8, 352, 82, 48)?;
        let space = keyboard::key(&mut b, keyboard_page, "Пробел", 96, 352, 125, 48)?;
        let backspace = keyboard::key(&mut b, keyboard_page, "⌫", 227, 352, 68, 48)?;
        let send = keyboard::key(&mut b, keyboard_page, "Поиск", 301, 352, 155, 48)?;

        b.submit(&lv)?;

        Ok(Screen {
            page,
            title,
            search,
            bookmarks,
            keyboard_page,
            keyboard_title,
            input_label,
            letters,
            numbers,
            symbols,
            mode,
            space,
            backspace,
            send,
        })
    })();

    let s = match screen {
        Ok(v) => v,
        Err(_) => return -1,
    };

    let mut call = Call::new(30_000);
    let mut ids = 0u8;
    let mut buf = [0u8; companion_rpc::MSG_MAX];
    let mut url_buf = [0u8; 123];

    let mut keyboard_open = false;
    let mut mode = 0u8;
    let mut input = [0u8; 128];
    let mut input_len = 0usize;

    loop {
        if let Some(msg) = api.recv(&mut buf) {
            match call.take(msg) {
                Got::Record {
                    index: 0, record, ..
                } => {
                    let text = match HttpHead::decode(record) {
                        Some(head) if (200..300).contains(&head.code) => {
                            "Google ответил; отображение страницы пока не поддерживается"
                        }
                        Some(_) => "Ошибка ответа Google",
                        None => "Ошибка ответа",
                    };

                    if b.text(s.title, text).and_then(|_| b.submit(&lv)).is_err() {
                        return -1;
                    }
                }
                Got::Status(_) => {
                    if b.text(s.title, "Нет ответа от телефона")
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                }
                _ => {}
            }
        }

        if let Some(e) = api.event(50) {
            if e.kind == BUTTON {
                return 0;
            }

            if e.kind == LV && e.y == CLICKED {
                let object = e.x as u16;

                if object == s.search.0 && !keyboard_open {
                    keyboard_open = true;
                    mode = 0;
                    input_len = 0;

                    let result = b.text(s.input_label, "")
                        .and_then(|_| b.text(s.keyboard_title, "Введите текст — АБВ"))
                        .and_then(|_| b.flags(s.page, &[Flag::Hidden], &[]))
                        .and_then(|_| b.flags(s.keyboard_page, &[], &[Flag::Hidden]))
                        .and_then(|_| b.submit(&lv));

                    if result.is_err() {
                        b.clear();
                        let _ = b.text(s.title, "Ошибка переключения");
                        let _ = b.submit(&lv);
                        keyboard_open = false;
                    }
                } else if object == s.bookmarks.0 {
                    if b.text(s.title, "Закладки")
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                } else if keyboard_open && object == s.mode.0 {
                    mode = (mode + 1) % 3;

                    for key in s.letters {
                        let result = if mode == 0 {
                            b.flags(key, &[], &[Flag::Hidden])
                        } else {
                            b.flags(key, &[Flag::Hidden], &[])
       
                        };
                        if result.is_err() {
                            return -1;
                        }
                    }

                    for key in s.numbers {
                        let result = if mode == 1 {
                            b.flags(key, &[], &[Flag::Hidden])
                        } else {
                            b.flags(key, &[Flag::Hidden], &[])
                        };
                        if result.is_err() {
                            return -1;
                        }
                    }

                    for key in s.symbols {
                        let result = if mode == 2 {
                            b.flags(key, &[], &[Flag::Hidden])
                        } else {
                            b.flags(key, &[Flag::Hidden], &[])
                        };
                        if result.is_err() {
                            return -1;
                        }
                    }

                    let label = match mode {
                        0 => "Введите текст — АБВ",
                        1 => "Введите текст — 123",
                        _ => "Введите текст — #+=",
                    };

                    if b.text(s.keyboard_title, label)
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                } else if keyboard_open && object == s.space.0 {
                    if input_len < input.len() {
                        input[input_len] = b' ';
                        input_len += 1;
                    }
                } else if keyboard_open && object == s.backspace.0 {
                    if input_len > 0 {
                        input_len -= 1;
                        while input_len > 0 && input[input_len] & 0xC0 == 0x80 {
                            input_len -= 1;
                        }
                    }
                } else if keyboard_open && object == s.send.0 {
                    if input_len == 0 {
                        if b.text(s.keyboard_title, "Сначала введи запрос")
                            .and_then(|_| b.submit(&lv))
                            .is_err()
                        {
                            return -1;
                        }
                    } else if let Some(url) = google_url(&input[..input_len], &mut url_buf) {
                        call.now(api.now());

                        if let Some(id) = call.due(api.now(), &mut ids) {
                            if let Some(msg) = http_get(id, url) {
                                if api.send(msg.as_bytes()) < 0 {
                                    if b.text(s.title, "Не удалось отправить запрос")
                                        .and_then(|_| b.submit(&lv))
                                        .is_err()
                                    {
                                        return -1;
                                    }
                                } else if b
                                    .text(s.title, "Запрос Google отправлен")
                                    .and_then(|_| b.submit(&lv))
                                    .is_err()
                                {
                                    return -1;
                                }
                            }
                        }
                    } else if b
                        .text(s.keyboard_title, "Запрос слишком длинный")
                        .and_then(|_| b.submit(&lv))
                        .is_err()
                    {
                        return -1;
                    }
                } else if keyboard_open {
                    let keys = match mode {
                        0 => &s.letters,
                        1 => &s.numbers,
                        _ => &s.symbols,
                    };

                    if let Some(index) = keys.iter().position(|key| key.0 == object) {
                        let bytes = key_text(mode, index).as_bytes();

                        if input_len + bytes.len() <= input.len() {
                            input[input_len..input_len + bytes.len()].copy_from_slice(bytes);
                            input_len += bytes.len();
                        }
                    }
                }

                if keyboard_open && object != s.mode.0 && object != s.send.0 && object != s.search.0
                {
                    if let Ok(value) = core::str::from_utf8(&input[..input_len]) {
                        if b.text(s.input_label, value)
                            .and_then(|_| b.submit(&lv))
                            .is_err()
                        {
                            return -1;
                        }
                    }
                }
            }
        }
    }
}
