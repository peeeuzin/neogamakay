use crate::mk61::keys::{MATRIX_KEYS_MK61, MATRIX_LED_MK61};

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub key_name: &'static str,
    pub key_index: usize,
    pub col: u8,
    pub row: u8,
    pub pressed: u8,
}

pub fn decode_mk61_key_event(report: &[u8]) -> Option<KeyEvent> {
    if report.len() < 6 {
        return None;
    }

    if !(report[0] == 0x04 && report[1] == 0xF1 && report[2] == 0xF2) {
        return None;
    }

    let col = report[3] as usize;
    let row = report[4] as usize;
    let pressed = report[5];

    if pressed == 0 {
        return None;
    }

    let led_index = col.checked_mul(5)?.checked_add(row)?;
    if led_index >= MATRIX_LED_MK61.len() {
        return None;
    }

    let led_code = MATRIX_LED_MK61[led_index];
    if led_code.is_empty() {
        return None;
    }

    let key_index = MATRIX_KEYS_MK61.iter().position(|k| *k == led_code)?;

    Some(KeyEvent {
        key_name: led_code,
        key_index,
        col: report[3],
        row: report[4],
        pressed,
    })
}
