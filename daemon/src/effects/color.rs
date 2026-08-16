use mlua::{AnyUserData, FromLua, UserData};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl UserData for Color {
    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("add", |_, this, other: AnyUserData| {
            let other = other.borrow::<Color>()?;
            Ok(Color::add(this, &other))
        });
        methods.add_method("multiply", |_, this, ratio: f32| {
            Ok(Color::multiply(this, ratio))
        });
        methods.add_method("soft", |_, this, ratio: f32| Ok(Color::soft(this, ratio)));
        methods.add_method(
            "interpolate",
            |_, this, (other, ratio): (AnyUserData, f32)| {
                let other = other.borrow::<Color>()?;
                Ok(Color::interpolate(this, &other, ratio))
            },
        );
        methods.add_method("lerp", |_, this, (other, ratio): (AnyUserData, f32)| {
            let other = other.borrow::<Color>()?;
            Ok(Color::lerp(this, &other, ratio))
        });
        methods.add_function("black", |_, ()| Ok(Color::black()));
        methods.add_function("new", |_, (r, g, b): (u8, u8, u8)| Ok(Color::new(r, g, b)));
    }

    fn add_fields<F: mlua::UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("r", |_, this| Ok(this.r));
        fields.add_field_method_set("r", |_, this, r: u8| {
            this.r = r;
            Ok(())
        });

        fields.add_field_method_get("g", |_, this| Ok(this.g));
        fields.add_field_method_set("g", |_, this, g: u8| {
            this.g = g;
            Ok(())
        });

        fields.add_field_method_get("b", |_, this| Ok(this.b));
        fields.add_field_method_set("b", |_, this, b: u8| {
            this.b = b;
            Ok(())
        });
    }
}

impl FromLua for Color {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> mlua::Result<Self> {
        match value {
            mlua::Value::UserData(ud) => {
                let color = ud.borrow::<Color>()?;
                Ok(*color)
            }
            _ => Err(mlua::Error::FromLuaConversionError {
                from: value.type_name(),
                to: "Color".to_owned(),
                message: Some("Expected a Color userdata".to_string()),
            }),
        }
    }
}

impl Color {
    pub fn black() -> Self {
        Self { r: 0, g: 0, b: 0 }
    }

    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn add(this: &Color, other: &Color) -> Color {
        Color {
            r: this.r.saturating_add(other.r),
            g: this.g.saturating_add(other.g),
            b: this.b.saturating_add(other.b),
        }
    }

    pub fn multiply(this: &Color, ratio: f32) -> Color {
        Color {
            r: Self::component(this.r as f32 * ratio),
            g: Self::component(this.g as f32 * ratio),
            b: Self::component(this.b as f32 * ratio),
        }
    }

    pub fn soft(this: &Color, ratio: f32) -> Color {
        let ratio = 1.0 - (ratio * 2.0 - 1.0).abs();
        let ratio = 1.0 - (-5.0 * ratio).powf(2.0);

        Color::multiply(this, ratio)
    }

    pub fn interpolate(this: &Color, other: &Color, ratio: f32) -> Color {
        let ratio = ratio.clamp(0.0, 1.0);

        Color {
            r: Self::component(this.r as f32 * (1.0 - ratio) + other.r as f32 * ratio),
            g: Self::component(this.g as f32 * (1.0 - ratio) + other.g as f32 * ratio),
            b: Self::component(this.b as f32 * (1.0 - ratio) + other.b as f32 * ratio),
        }
    }

    pub fn lerp(this: &Color, other: &Color, ratio: f32) -> Color {
        Color::interpolate(this, other, ratio)
    }

    fn component(value: f32) -> u8 {
        if value.is_finite() {
            value.clamp(0.0, 255.0) as u8
        } else {
            0
        }
    }
}
