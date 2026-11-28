#![no_std]
#![no_main]

use cmf_wp2_app::{Api, BUTTON, LV};
use cmf_wp2_app::lv::{Batch, LvError, Obj};
use cmf_wp2_app::stock;

cmf_wp2_app::entry!(main);

const CLICKED: i16 = 7;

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

    let screen: Result<(Obj, Obj, Obj), LvError> = (|| {
        stock::theme(&mut b)?;

        let (page, _bar) = stock::page(&mut b)?;
        let title = stock::title(&mut b, page, "MiniWeb")?;

        let search = stock::row(&mut b, page, "S", "Поиск", "")?;
        let bookmarks = stock::row(&mut b, page, "B", "Закладки", "")?;

        b.submit(&lv)?;

        Ok((title, search, bookmarks))
    })();

    let (title, search, bookmarks) = match screen {
        Ok(v) => v,
        Err(_) => return -1,
    };

    loop {
        let Some(e) = api.event(u32::MAX) else {
            continue;
        };

        if e.kind == BUTTON {
            return 0;
        }

        if e.kind == LV && e.y == CLICKED {
            let text = if e.x as u16 == search.0 {
                "Поиск"
            } else if e.x as u16 == bookmarks.0 {
                "Закладки"
            } else {
                continue;
            };

            if b.text(title, text).and_then(|_| b.submit(&lv)).is_err() {
                return -1;
            }
        }
    }
}
