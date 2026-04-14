use hidapi::HidDevice;

use crate::{
    device::Device,
    effects::color::Color,
    light::Light,
    mk61::spec::{
        CMD_SET_LED_MATRIX_PAGE, KEY_MATRIX_LEN, LED_INTERFACE_NUMBER, PAYLOAD_OFFSET, PID_MK61,
        REPORT_ID, REPORT_LEN, VID_MK61,
    },
};

pub mod keys;
pub mod spec;

pub struct Mk61Device {
    hid_device: HidDevice,
}

impl Device for Mk61Device {
    fn open(api: &hidapi::HidApi) -> Result<Self, hidapi::HidError>
    where
        Self: Sized,
    {
        let mut seen_interfaces = Vec::new();

        for info in api
            .device_list()
            .filter(|d| d.vendor_id() == VID_MK61 && d.product_id() == PID_MK61)
        {
            seen_interfaces.push(info.interface_number());

            if info.interface_number() != LED_INTERFACE_NUMBER {
                continue;
            }

            let hid_device = info.open_device(api)?;

            return Ok(Self { hid_device });
        }

        if seen_interfaces.is_empty() {
            return Err(hidapi::HidError::HidApiError {
                message: format!("MK61 device {VID_MK61:04x}:{PID_MK61:04x} not found"),
            });
        }

        Err(hidapi::HidError::HidApiError {
            message: format!(
                "MK61 found on interfaces {seen_interfaces:?}, but LED interface {LED_INTERFACE_NUMBER} was not found"
            ),
        })
    }

    fn set_colors_matrix(&mut self, colors: Vec<Color>) -> Result<(), hidapi::HidError> {
        let mut report = [0u8; REPORT_LEN];

        report[0] = REPORT_ID; // Report ID
        report[1] = CMD_SET_LED_MATRIX_PAGE; // Command: Set LED Matrix Page
        report[2] = 0x00; // Page 0

        for (i, color) in colors.iter().enumerate() {
            if i >= KEY_MATRIX_LEN {
                break;
            }

            // RGB is stored as planes: [R...][G...][B...]
            report[PAYLOAD_OFFSET + i] = color.r;
            report[PAYLOAD_OFFSET + KEY_MATRIX_LEN + i] = color.g;
            report[PAYLOAD_OFFSET + (KEY_MATRIX_LEN * 2) + i] = color.b;
        }

        self.hid_device.send_feature_report(&report)?;
        Ok(())
    }

    fn get_lights(&self) -> Vec<Light> {
        keys::MK61_KEY_POS_XY.map(|(x, y)| Light { x, y }).to_vec()
    }

    fn get_bounds(&self) -> (f32, f32) {
        (keys::MK61_WIDTH_BOUND, keys::MK61_HEIGHT_BOUND)
    }
}
