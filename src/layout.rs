use crate::config::KeyboardLayoutId;

/// A single physical key on the standard US 60% ANSI keyboard.
#[derive(Clone, Copy, Debug)]
pub struct KeySpec {
    /// Primary Windows Virtual-Key code (VK_*).
    pub vk: i32,
    /// Optional secondary VK code that also highlights this key (e.g. Esc on `~ key).
    pub alt_vk: Option<i32>,
    /// Key width in standard 1u keycap units. Each row sums to 15.0u.
    pub width_u: f32,
    /// Glyph shown for US Latin layout.
    pub latin: &'static str,
    /// Glyph shown for Russian (ЙЦУКЕН) layout.
    pub russian: &'static str,
    /// Whether this key is a modifier / special key (renders centered even in Dual mode).
    pub is_modifier: bool,
}

impl KeySpec {
    pub fn glyph_for(&self, layout: KeyboardLayoutId) -> &'static str {
        match layout {
            KeyboardLayoutId::LatinUs => self.latin,
            KeyboardLayoutId::RussianJcuken => self.russian,
        }
    }
}

const fn char_key(vk: i32, width_u: f32, latin: &'static str, russian: &'static str) -> KeySpec {
    KeySpec {
        vk,
        alt_vk: None,
        width_u,
        latin,
        russian,
        is_modifier: false,
    }
}

const fn mod_key(vk: i32, width_u: f32, label: &'static str) -> KeySpec {
    KeySpec {
        vk,
        alt_vk: None,
        width_u,
        latin: label,
        russian: label,
        is_modifier: true,
    }
}

// Windows Virtual-Key codes (winuser.h)
const VK_BACK: i32 = 0x08;
const VK_TAB: i32 = 0x09;
const VK_RETURN: i32 = 0x0D;
const VK_CAPITAL: i32 = 0x14;
const VK_ESCAPE: i32 = 0x1B;
const VK_SPACE: i32 = 0x20;
const VK_LWIN: i32 = 0x5B;
const VK_RWIN: i32 = 0x5C;
const VK_APPS: i32 = 0x5D;
const VK_LSHIFT: i32 = 0xA0;
const VK_RSHIFT: i32 = 0xA1;
const VK_LCONTROL: i32 = 0xA2;
const VK_RCONTROL: i32 = 0xA3;
const VK_LMENU: i32 = 0xA4;
const VK_RMENU: i32 = 0xA5;
const VK_OEM_1: i32 = 0xBA; // ;:
const VK_OEM_PLUS: i32 = 0xBB; // =+
const VK_OEM_COMMA: i32 = 0xBC; // ,<
const VK_OEM_MINUS: i32 = 0xBD; // -_
const VK_OEM_PERIOD: i32 = 0xBE; // .>
const VK_OEM_2: i32 = 0xBF; // /?
const VK_OEM_3: i32 = 0xC0; // `~
const VK_OEM_4: i32 = 0xDB; // [{
const VK_OEM_5: i32 = 0xDC; // \|
const VK_OEM_6: i32 = 0xDD; // ]}
const VK_OEM_7: i32 = 0xDE; // '"

/// Standard US 60% ANSI layout (5 rows, 61 keys total, 15.0u per row).
pub const ROWS_60: [&[KeySpec]; 5] = [
    // Row 0: 13 * 1u + 2u = 15.0u
    &[
        KeySpec {
            vk: VK_OEM_3,
            alt_vk: Some(VK_ESCAPE),
            width_u: 1.0,
            latin: "`",
            russian: "ё",
            is_modifier: false,
        },
        char_key(b'1' as i32, 1.0, "1", "1"),
        char_key(b'2' as i32, 1.0, "2", "2"),
        char_key(b'3' as i32, 1.0, "3", "3"),
        char_key(b'4' as i32, 1.0, "4", "4"),
        char_key(b'5' as i32, 1.0, "5", "5"),
        char_key(b'6' as i32, 1.0, "6", "6"),
        char_key(b'7' as i32, 1.0, "7", "7"),
        char_key(b'8' as i32, 1.0, "8", "8"),
        char_key(b'9' as i32, 1.0, "9", "9"),
        char_key(b'0' as i32, 1.0, "0", "0"),
        char_key(VK_OEM_MINUS, 1.0, "-", "-"),
        char_key(VK_OEM_PLUS, 1.0, "=", "="),
        mod_key(VK_BACK, 2.0, "bksp"),
    ],
    // Row 1: 1.5u + 12 * 1u + 1.5u = 15.0u
    &[
        mod_key(VK_TAB, 1.5, "tab"),
        char_key(b'Q' as i32, 1.0, "q", "й"),
        char_key(b'W' as i32, 1.0, "w", "ц"),
        char_key(b'E' as i32, 1.0, "e", "у"),
        char_key(b'R' as i32, 1.0, "r", "к"),
        char_key(b'T' as i32, 1.0, "t", "е"),
        char_key(b'Y' as i32, 1.0, "y", "н"),
        char_key(b'U' as i32, 1.0, "u", "г"),
        char_key(b'I' as i32, 1.0, "i", "ш"),
        char_key(b'O' as i32, 1.0, "o", "щ"),
        char_key(b'P' as i32, 1.0, "p", "з"),
        char_key(VK_OEM_4, 1.0, "[", "х"),
        char_key(VK_OEM_6, 1.0, "]", "ъ"),
        char_key(VK_OEM_5, 1.5, "\\", "\\"),
    ],
    // Row 2: 1.75u + 11 * 1u + 2.25u = 15.0u
    &[
        mod_key(VK_CAPITAL, 1.75, "caps"),
        char_key(b'A' as i32, 1.0, "a", "ф"),
        char_key(b'S' as i32, 1.0, "s", "ы"),
        char_key(b'D' as i32, 1.0, "d", "в"),
        char_key(b'F' as i32, 1.0, "f", "а"),
        char_key(b'G' as i32, 1.0, "g", "п"),
        char_key(b'H' as i32, 1.0, "h", "р"),
        char_key(b'J' as i32, 1.0, "j", "о"),
        char_key(b'K' as i32, 1.0, "k", "л"),
        char_key(b'L' as i32, 1.0, "l", "д"),
        char_key(VK_OEM_1, 1.0, ";", "ж"),
        char_key(VK_OEM_7, 1.0, "'", "э"),
        mod_key(VK_RETURN, 2.25, "enter"),
    ],
    // Row 3: 2.25u + 10 * 1u + 2.75u = 15.0u
    &[
        mod_key(VK_LSHIFT, 2.25, "shift"),
        char_key(b'Z' as i32, 1.0, "z", "я"),
        char_key(b'X' as i32, 1.0, "x", "ч"),
        char_key(b'C' as i32, 1.0, "c", "с"),
        char_key(b'V' as i32, 1.0, "v", "м"),
        char_key(b'B' as i32, 1.0, "b", "и"),
        char_key(b'N' as i32, 1.0, "n", "т"),
        char_key(b'M' as i32, 1.0, "m", "ь"),
        char_key(VK_OEM_COMMA, 1.0, ",", "б"),
        char_key(VK_OEM_PERIOD, 1.0, ".", "ю"),
        char_key(VK_OEM_2, 1.0, "/", "."),
        mod_key(VK_RSHIFT, 2.75, "shift"),
    ],
    // Row 4: 3 * 1.25u + 6.25u + 4 * 1.25u = 15.0u
    &[
        mod_key(VK_LCONTROL, 1.25, "ctrl"),
        mod_key(VK_LWIN, 1.25, "win"),
        mod_key(VK_LMENU, 1.25, "alt"),
        mod_key(VK_SPACE, 6.25, ""),
        mod_key(VK_RMENU, 1.25, "alt"),
        mod_key(VK_RWIN, 1.25, "win"),
        mod_key(VK_APPS, 1.25, "menu"),
        mod_key(VK_RCONTROL, 1.25, "ctrl"),
    ],
];

#[cfg(test)]
pub const KEY_COUNT: usize = 61;

/// Returns the flat bit index (`0..KEY_COUNT`) for a `(row, col)` position.
pub fn flat_key_index(row: usize, col: usize) -> usize {
    let mut offset = 0;
    for r in ROWS_60.iter().take(row) {
        offset += r.len();
    }
    offset + col
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_sum_to_15_units_and_fit_in_u64() {
        let mut total = 0usize;
        for (idx, row) in ROWS_60.iter().enumerate() {
            let sum: f32 = row.iter().map(|k| k.width_u).sum();
            assert!(
                (sum - 15.0).abs() < 1e-4,
                "row {idx} summed to {sum}u instead of 15.0u"
            );
            total += row.len();
        }
        assert_eq!(total, KEY_COUNT);
        assert!(total <= 64);
    }

    #[test]
    fn russian_jcuken_home_row_matches() {
        let home: Vec<&str> = ROWS_60[2][1..12].iter().map(|k| k.russian).collect();
        assert_eq!(
            home,
            vec!["ф", "ы", "в", "а", "п", "р", "о", "л", "д", "ж", "э"]
        );
    }
}
