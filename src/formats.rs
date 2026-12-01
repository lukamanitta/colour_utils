//! Colour format types and their shared accessors.
//!
//! [`RGB`], [`RGBA`], [`HSV`], and [`Hex`] each represent the same colour in a
//! different form. Use the functions in [`crate::conversions`] to move between
//! them, or [`crate::Colour`] for a type that holds all four at once.

use crate::errors::InvalidColourFormat;
use std::fmt;

fn within_bounds<T: PartialOrd<T>>(val: T, min: T, max: T) -> bool {
    min <= val && val <= max
}

/// Access the red, green, and blue channels of an RGB-compatible format.
pub trait RGBFormat {
    /// Return the red channel.
    fn r(&self) -> &u8;
    /// Return the green channel.
    fn g(&self) -> &u8;
    /// Return the blue channel.
    fn b(&self) -> &u8;
}

/// An 8-bit red-green-blue colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RGB {
    _r: u8,
    _g: u8,
    _b: u8,
}

impl RGB {
    /// Construct an RGB colour from 8-bit channels.
    pub fn new(r: u8, g: u8, b: u8) -> Result<Self, InvalidColourFormat> {
        Ok(Self {
            _r: r,
            _g: g,
            _b: b,
        })
    }
}

impl RGBFormat for RGB {
    fn r(&self) -> &u8 {
        &self._r
    }

    fn g(&self) -> &u8 {
        &self._g
    }

    fn b(&self) -> &u8 {
        &self._b
    }
}

impl From<RGBA> for RGB {
    fn from(rgba: RGBA) -> Self {
        rgba._rgb
    }
}

impl fmt::Display for RGB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({}, {}, {})", self.r(), self.g(), self.b())
    }
}

/// An alpha channel stored as both a float and a byte.
///
/// When only one representation is provided, the other is derived. When both
/// are provided, they are stored as-is. When neither is provided, the colour is
/// fully opaque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alpha {
    _a: f32,
    _a_u8: u8,
}

impl Alpha {
    /// Construct an alpha channel from an optional float and byte value.
    pub fn new(a: Option<f32>, a_u8: Option<u8>) -> Self {
        match (a, a_u8) {
            (Some(a), Some(a_u8)) => Alpha { _a: a, _a_u8: a_u8 },
            (Some(a), None) => {
                let a_u8 = (a * 255.0).round() as u8;
                Alpha { _a: a, _a_u8: a_u8 }
            }
            (None, Some(a_u8)) => {
                let a = (a_u8 as f32) / 255.0;
                Alpha { _a: a, _a_u8: a_u8 }
            }
            (None, None) => Alpha {
                _a: 1.0,
                _a_u8: 255,
            },
        }
    }

    /// Return the alpha channel as a value in `0.0..=1.0`.
    pub fn a(&self) -> &f32 {
        &self._a
    }

    /// Return the alpha channel as a byte in `0..=255`.
    pub fn a_u8(&self) -> &u8 {
        &self._a_u8
    }
}

/// An RGB colour with an alpha channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RGBA {
    _rgb: RGB,
    _alpha: Alpha,
}

impl RGBA {
    /// Construct an RGBA colour from 8-bit RGB channels and an optional alpha.
    ///
    /// Pass either a floating-point alpha in `0.0..=1.0`, a byte alpha in
    /// `0..=255`, or neither for an opaque colour.
    pub fn new(
        r: u8,
        g: u8,
        b: u8,
        a: Option<f32>,
        a_u8: Option<u8>,
    ) -> Result<Self, InvalidColourFormat> {
        let alpha = Alpha::new(a, a_u8);
        let rgb = RGB::new(r, g, b)?;
        Ok(Self {
            _rgb: rgb,
            _alpha: alpha,
        })
    }

    /// Return the alpha channel as a value in `0.0..=1.0`.
    pub fn a(&self) -> &f32 {
        self._alpha.a()
    }

    /// Return the alpha channel as a byte in `0..=255`.
    pub fn a_u8(&self) -> &u8 {
        self._alpha.a_u8()
    }

    /// Format as `rgba(r, g, b, a)` using the byte alpha.
    pub fn to_string_u8_alpha(&self) -> String {
        format!(
            "rgba({}, {}, {}, {})",
            self._rgb.r(),
            self._rgb.g(),
            self._rgb.b(),
            self.a_u8()
        )
    }

    /// Format as eight hexadecimal digits without a leading `#`.
    pub fn to_hex_string(&self) -> String {
        format!(
            "{:02x}{:02x}{:02x}{:02x}",
            self._rgb.r(),
            self._rgb.g(),
            self._rgb.b(),
            self.a_u8()
        )
    }
}

impl RGBFormat for RGBA {
    fn r(&self) -> &u8 {
        self._rgb.r()
    }

    fn g(&self) -> &u8 {
        self._rgb.g()
    }

    fn b(&self) -> &u8 {
        self._rgb.b()
    }
}

impl From<RGB> for RGBA {
    fn from(rgb: RGB) -> Self {
        Self {
            _rgb: rgb,
            _alpha: Alpha {
                _a: 1.0,
                _a_u8: 255,
            },
        }
    }
}

impl From<(RGB, Alpha)> for RGBA {
    fn from(data: (RGB, Alpha)) -> Self {
        let (rgb, alpha) = data;
        Self {
            _rgb: rgb,
            _alpha: alpha,
        }
    }
}

impl fmt::Display for RGBA {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "rgba({}, {}, {}, {})",
            self._rgb.r(),
            self._rgb.g(),
            self._rgb.b(),
            format!("{:.2}", self.a())
                .trim_end_matches('0')
                .trim_end_matches('.')
        )
    }
}

fn format_hsv_component(value: f32) -> String {
    format!("{value:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

/// A colour in hue-saturation-value form.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HSV {
    _h: f32,
    _s: f32,
    _v: f32,
}

impl HSV {
    /// Construct an HSV colour.
    ///
    /// Hue is in `0.0..=360.0`; saturation and value are in `0.0..=100.0`.
    pub fn new(h: f32, s: f32, v: f32) -> Result<Self, InvalidColourFormat> {
        if !within_bounds(h, 0.0, 360.0)
            || !within_bounds(s, 0.0, 100.0)
            || !within_bounds(v, 0.0, 100.0)
        {
            Err(InvalidColourFormat::ArgOutOfBoundsError)
        } else {
            Ok(Self {
                _h: h,
                _s: s,
                _v: v,
            })
        }
    }

    /// Format as `hsv(h, s%, v%)` with percentage saturation and value.
    pub fn to_string_as_percent(&self) -> String {
        format!(
            "hsv({}, {}%, {}%)",
            format_hsv_component(self._h),
            format_hsv_component(self._s),
            format_hsv_component(self._v)
        )
    }

    /// Return the hue in `0.0..=360.0`.
    pub fn h(&self) -> &f32 {
        &self._h
    }

    /// Return the saturation in `0.0..=100.0`.
    pub fn s(&self) -> &f32 {
        &self._s
    }

    /// Return the value in `0.0..=100.0`.
    pub fn v(&self) -> &f32 {
        &self._v
    }
}

impl fmt::Display for HSV {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "hsv({}, {}, {})",
            format_hsv_component(self._h),
            format_hsv_component(self._s),
            format_hsv_component(self._v)
        )
    }
}

/// A six-digit hexadecimal colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Hex {
    hashed_str: String,
    unhashed_str: String,
    r: String,
    g: String,
    b: String,
}

impl Hex {
    /// Parse a six-digit hexadecimal colour, with or without a leading `#`.
    ///
    /// The input must contain exactly six ASCII hexadecimal digits. Use
    /// [`crate::Colour::new`] for eight-digit hex with an alpha byte.
    pub fn new(hex: &str) -> Result<Self, InvalidColourFormat> {
        let unhashed_str = hex.strip_prefix('#').unwrap_or(hex);

        if unhashed_str.len() != 6 || !unhashed_str.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(InvalidColourFormat::FormatNotRecognisedError);
        }

        let r_slice = unhashed_str[0..2].to_string();
        let g_slice = unhashed_str[2..4].to_string();
        let b_slice = unhashed_str[4..6].to_string();

        u8::from_str_radix(&r_slice, 16)?;
        u8::from_str_radix(&g_slice, 16)?;
        u8::from_str_radix(&b_slice, 16)?;

        Ok(Self {
            hashed_str: format!("#{unhashed_str}"),
            unhashed_str: unhashed_str.to_string(),
            r: r_slice,
            g: g_slice,
            b: b_slice,
        })
    }

    /// Format as six hexadecimal digits with a leading `#`.
    pub fn to_string_with_hash(&self) -> String {
        self.hashed_str.clone()
    }

    /// Return the red channel as a two-digit hexadecimal string.
    pub fn r(&self) -> &String {
        &self.r
    }

    /// Return the green channel as a two-digit hexadecimal string.
    pub fn g(&self) -> &String {
        &self.g
    }

    /// Return the blue channel as a two-digit hexadecimal string.
    pub fn b(&self) -> &String {
        &self.b
    }
}

impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.unhashed_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_new_works() {
        let rgb = RGB::new(255, 0, 255);
        assert_eq!(
            rgb,
            Ok(RGB {
                _r: 255,
                _g: 0,
                _b: 255
            })
        );
    }

    // #[test]
    // fn rgb_new_fails_with_invalid_input() {
    //     let rgb = RGB::new(999, 999, 999);
    //     assert_eq!(rgb, Err(InvalidColourFormat::ArgOutOfBoundsError));
    // }

    #[test]
    fn rgb_to_string_works() {
        let rgb = RGB::new(255, 0, 255).unwrap();
        let rgb_string = rgb.to_string();
        assert_eq!(rgb_string, "rgb(255, 0, 255)");
    }

    #[test]
    fn rgba_to_hex_string_works() {
        let rgba = RGBA::new(255, 0, 255, Some(0.5), None).unwrap();
        let hex_string = rgba.to_hex_string();
        assert_eq!(hex_string, "ff00ff80");
    }

    #[test]
    fn rgb_to_hexa_string_works() {
        let rgb = RGB::new(255, 0, 255).unwrap();
        let rgba = RGBA::from(rgb);
        let hexa_string = rgba.to_hex_string();
        assert_eq!(hexa_string, "ff00ffff");
    }

    #[test]
    fn hsv_new_works() {
        let hsv = HSV::new(300.0, 100.0, 100.0);
        assert_eq!(
            hsv,
            Ok(HSV {
                _h: 300.0,
                _s: 100.0,
                _v: 100.0
            })
        );
    }

    #[test]
    fn hsv_new_fails_with_invalid_input() {
        let hsv = HSV::new(999.0, 999.0, 999.0);
        assert_eq!(hsv, Err(InvalidColourFormat::ArgOutOfBoundsError));
    }

    #[test]
    fn hsv_to_string_works() {
        let hsv = HSV::new(300.0, 100.0, 100.0).unwrap();
        let hsv_string = hsv.to_string();
        assert_eq!(hsv_string, "hsv(300, 100, 100)");
    }

    #[test]
    fn hsv_to_string_as_percent_works() {
        let hsv = HSV::new(300.0, 100.0, 100.0).unwrap();
        let hsv_string = hsv.to_string_as_percent();
        assert_eq!(hsv_string, "hsv(300, 100%, 100%)");
    }

    #[test]
    fn hex_new_works() {
        let hex = Hex::new("#ff00ff");
        assert_eq!(
            hex,
            Ok(Hex {
                hashed_str: "#ff00ff".to_string(),
                unhashed_str: "ff00ff".to_string(),
                r: "ff".to_string(),
                g: "00".to_string(),
                b: "ff".to_string(),
            })
        );
    }

    #[test]
    fn hex_new_fails_with_invalid_input() {
        let hex = Hex::new("#gggggg");
        assert!(hex.is_err());
    }

    #[test]
    fn hex_to_string_works() {
        let hex = Hex::new("ff00ff").unwrap();
        let hex_string = hex.to_string();
        let hex_string_with_hash = hex.to_string_with_hash();

        assert_eq!(hex_string, "ff00ff");
        assert_eq!(hex_string_with_hash, "#ff00ff");
    }

    #[test]
    fn hex_new_rejects_wrong_lengths_without_panicking() {
        for input in [
            "",
            "#",
            "#fff",
            "fff",
            "#ff00ff00",
            "ff00ff00",
            "#gggggg",
            "é",
        ] {
            assert!(
                Hex::new(input).is_err(),
                "expected {input:?} to be rejected"
            );
        }
    }

    #[test]
    fn hex_new_accepts_uppercase_and_preserves_it() {
        let hex = Hex::new("#FF00AA").unwrap();
        assert_eq!(hex.to_string(), "FF00AA");
        assert_eq!(hex.to_string_with_hash(), "#FF00AA");
    }
}
