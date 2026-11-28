use cmf_wp2_app::lv::{Align, Batch, Class, Ev, Flag, LvError, Obj, Prop};
use cmf_wp2_app::stock;

pub const ROW1: [&str; 11] = ["й", "ц", "у", "к", "е", "н", "г", "ш", "щ", "з", "х"];

pub const ROW2: [&str; 11] = ["ф", "ы", "в", "а", "п", "р", "о", "л", "д", "ж", "э"];

pub const ROW3: [&str; 9] = ["я", "ч", "с", "м", "и", "т", "ь", "б", "ю"];

pub const NUM1: [&str; 11] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-"];

pub const NUM2: [&str; 11] = ["@", "#", "$", "%", "&", "*", "(", ")", "!", "?", "+"];

pub const NUM3: [&str; 9] = [".", ",", "/", ":", ";", "'", "\"", "_", "="];

pub fn key(
    b: &mut Batch,
    parent: Obj,
    text: &str,
    x: i16,
    y: i16,
    width: i32,
    height: i32,
) -> Result<Obj, LvError> {
    let button = b.create(Class::Btn, parent)?;
    b.size(button, width, height)?;
    b.align(button, Align::TopLeft, x, y)?;
    b.style(button, Prop::BgColor, 0, stock::LETTER_BG)?;
    b.style(button, Prop::BgOpa, 0, 255)?;
    b.style(button, Prop::Radius, 0, 12)?;
    b.style(button, Prop::BorderWidth, 0, 0)?;
    b.events(button, &[Ev::Clicked])?;

    let label = b.create(Class::Label, button)?;
    b.text(label, text)?;
    b.align(label, Align::Center, 0, 0)?;
    b.flags(label, &[], &[Flag::Clickable, Flag::Scrollable])?;

    Ok(button)
}

pub fn layout(b: &mut Batch, parent: Obj, lv: &cmf_wp2_app::lv::Lv) -> Result<[Obj; 31], LvError> {
    let mut keys = [Obj(0); 31];

    let rows: [&[&str]; 3] = [&ROW1, &ROW2, &ROW3];
    let starts: [i16; 3] = [25, 25, 45];
    let widths: [i32; 3] = [36, 36, 40];

    let mut index = 0;

    for row in 0..3 {
        for (column, letter) in rows[row].iter().enumerate() {
            let x = starts[row] + (column as i16 * (widths[row] as i16 + 2));
            let y = 190 + row as i16 * 52;

            keys[index] = key(b, parent, letter, x, y, widths[row], 46)?;
            b.submit(lv)?;
            index += 1;
        }
    }

    Ok(keys)
}

pub fn layout_numbers(
    b: &mut Batch,
    parent: Obj,
    lv: &cmf_wp2_app::lv::Lv,
) -> Result<[Obj; 31], LvError> {
    let mut keys = [Obj(0); 31];

    let rows: [&[&str]; 3] = [&NUM1, &NUM2, &NUM3];
    let starts: [i16; 3] = [25, 25, 45];
    let widths: [i32; 3] = [36, 36, 40];

    let mut index = 0;

    for row in 0..3 {
        for (column, symbol) in rows[row].iter().enumerate() {
            let x = starts[row] + (column as i16 * (widths[row] as i16 + 2));
            let y = 190 + row as i16 * 52;

            keys[index] = key(b, parent, symbol, x, y, widths[row], 46)?;
            b.flags(keys[index], &[Flag::Hidden], &[])?;
            b.submit(lv)?;
            index += 1;
        }
    }

    Ok(keys)
}

pub const SYM1: [&str; 11] = ["[", "]", "{", "}", "<", ">", "=", "+", "-", "*", "/"];

pub const SYM2: [&str; 11] = ["~", "`", "^", "|", "\\", "€", "£", "¥", "§", "°", "©"];

pub const SYM3: [&str; 9] = ["!", "?", "@", "#", "$", "%", "&", "_", "."];

pub fn layout_symbols(
    b: &mut Batch,
    parent: Obj,
    lv: &cmf_wp2_app::lv::Lv,
) -> Result<[Obj; 31], LvError> {
    let mut keys = [Obj(0); 31];
    let rows: [&[&str]; 3] = [&SYM1, &SYM2, &SYM3];
    let starts: [i16; 3] = [25, 25, 45];
    let widths: [i32; 3] = [36, 36, 40];
    let mut index = 0;

    for row in 0..3 {
        for (column, symbol) in rows[row].iter().enumerate() {
            let x = starts[row] + (column as i16 * (widths[row] as i16 + 2));
            let y = 190 + row as i16 * 52;
            keys[index] = key(b, parent, symbol, x, y, widths[row], 46)?;
            b.flags(keys[index], &[Flag::Hidden], &[])?;
            b.submit(lv)?;
            index += 1;
        }
    }

    Ok(keys)
}
