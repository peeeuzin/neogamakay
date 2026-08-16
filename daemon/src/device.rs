use crate::{effects::color::Color, light::Light};

pub trait Device {
    fn open(api: &hidapi::HidApi) -> Result<Self, hidapi::HidError>
    where
        Self: Sized;
    fn set_colors_matrix(&mut self, colors: Vec<Color>) -> Result<(), hidapi::HidError>;
    fn get_lights(&self) -> Vec<Light>;
    fn key_down(&mut self, light: Light) {}
    fn get_bounds(&self) -> (f32, f32);
}
