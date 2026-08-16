use crate::{light::Light, mk61::spec::KEY_MATRIX_LEN};

pub const MK61_WIDTH_BOUND: f32 = 14.0;
pub const MK61_HEIGHT_BOUND: f32 = 5.0;

pub const MK61_KEY_POS_XY: [(f32, f32); KEY_MATRIX_LEN] = [
    // esc..bksp
    (0.0, 0.0),
    (1.0, 0.0),
    (2.0, 0.0),
    (3.0, 0.0),
    (4.0, 0.0),
    (5.0, 0.0),
    (6.0, 0.0),
    (7.0, 0.0),
    (8.0, 0.0),
    (9.0, 0.0),
    (10.0, 0.0),
    (11.0, 0.0),
    (12.0, 0.0),
    (13.0, 0.0),
    // tab..k29
    (0.0, 1.0),
    (0.5, 1.0),
    (1.0, 1.0),
    (2.0, 1.0),
    (3.0, 1.0),
    (4.0, 1.0),
    (5.0, 1.0),
    (6.0, 1.0),
    (7.0, 1.0),
    (8.0, 1.0),
    (9.0, 1.0),
    (10.0, 1.0),
    (11.0, 1.0),
    (12.0, 1.0),
    (13.0, 1.0),
    (13.5, 1.0),
    // caps..enter
    (0.0, 2.0),
    (0.5, 2.0),
    (1.0, 2.0),
    (2.0, 2.0),
    (3.0, 2.0),
    (4.0, 2.0),
    (5.0, 2.0),
    (6.0, 2.0),
    (7.0, 2.0),
    (8.0, 2.0),
    (9.0, 2.0),
    (10.0, 2.0),
    (11.0, 2.0),
    (12.0, 2.0),
    (13.0, 2.0),
    // lshift..rshift
    (0.0, 3.0),
    (1.0, 3.0),
    (2.0, 3.0),
    (3.0, 3.0),
    (4.0, 3.0),
    (5.0, 3.0),
    (6.0, 3.0),
    (7.0, 3.0),
    (8.0, 3.0),
    (9.0, 3.0),
    (10.0, 3.0),
    (11.0, 3.0),
    (12.0, 3.0),
    (13.0, 3.0),
    // lctrl..fn
    (0.0, 4.0),
    (1.0, 4.0),
    (2.0, 4.0),
    (3.0, 4.0),
    (4.0, 4.0),
    (5.0, 4.0),
    (6.0, 4.0),
    (7.0, 4.0),
    (8.0, 4.0),
    (9.0, 4.0),
    (10.0, 4.0),
];

pub const MATRIX_KEYS_MK61: [&str; 61] = [
    "esc", "n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8", "n9", "n0", "minus", "plus", "bksp",
    "tab", "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "lqu", "rqu", "k29", "caps", "a", "s",
    "d", "f", "g", "h", "j", "k", "l", "sem", "quo", "enter", "lshift", "z", "x", "c", "v", "b",
    "n", "m", "comma", "dot", "qmark", "rshift", "lctrl", "win", "lalt", "space", "ralt", "book",
    "rctrl", "fn",
];

pub const MATRIX_LED_MK61: [&str; KEY_MATRIX_LEN] = [
    "esc", "tab", "caps", "lshift", "lctrl", "n1", "q", "a", "", "win", "n2", "w", "s", "z",
    "lalt", "n3", "e", "d", "x", "", "n4", "r", "f", "c", "", "n5", "t", "g", "v", "space", "n6",
    "y", "h", "b", "", "n7", "u", "j", "n", "", "n8", "i", "k", "m", "", "n9", "o", "l", "comma",
    "", "n0", "p", "sem", "dot", "ralt", "minus", "lqu", "quo", "qmark", "book", "plus", "rqu", "",
    "", "rctrl", "bksp", "k29", "enter", "rshift", "fn",
];

/// Builds the light list in the firmware's matrix order.  The coordinate list
/// is row-major, while the firmware matrix is column-major.
pub fn led_lights() -> Vec<Light> {
    MATRIX_LED_MK61
        .iter()
        .map(|key| match key_position(key) {
            Some((x, y)) => Light {
                x,
                y,
                enabled: true,
            },
            None => Light {
                x: 0.0,
                y: 0.0,
                enabled: false,
            },
        })
        .collect()
}

fn key_position(key: &str) -> Option<(f32, f32)> {
    const ROWS: [&[&str]; 5] = [
        &[
            "esc", "n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8", "n9", "n0", "minus", "plus",
            "bksp",
        ],
        &[
            "tab", "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "lqu", "rqu", "k29",
        ],
        &[
            "caps", "a", "s", "d", "f", "g", "h", "j", "k", "l", "sem", "quo", "enter",
        ],
        &[
            "lshift", "z", "x", "c", "v", "b", "n", "m", "comma", "dot", "qmark", "rshift",
        ],
        &[
            "lctrl", "win", "lalt", "space", "ralt", "book", "rctrl", "fn",
        ],
    ];

    ROWS.iter().enumerate().find_map(|(y, row)| {
        row.iter()
            .position(|candidate| *candidate == key)
            .map(|x| (x as f32, y as f32))
    })
}
