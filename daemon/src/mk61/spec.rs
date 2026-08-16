pub const VID_MK61: u16 = 0x2442;
pub const PID_MK61: u16 = 0x0030;
pub const LED_INTERFACE_NUMBER: i32 = 2;

pub const REPORT_ID: u8 = 0x07;
pub const CMD_SET_LED_MATRIX_PAGE: u8 = 0x07;
// HID descriptor for interface 2 advertises report-id 0x07 and 255 feature bytes.
// hidapi expects one extra byte for the report-id prefix.
pub const REPORT_LEN: usize = 256;
pub const PAYLOAD_OFFSET: usize = 8;
pub const KEY_MATRIX_LEN: usize = 70;
