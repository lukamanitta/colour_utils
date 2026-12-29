//! Parsing, conversion, and manipulation of colours.
//!
//! The entry point is [`Colour`], which parses a supported colour string once
//! and exposes RGB, RGBA, HSV, and hexadecimal representations.
//!
//! ```
//! use colour_utils::formats::RGBFormat;
//! use colour_utils::Colour;
//!
//! let colour = Colour::new("#ff00ff").unwrap();
//! assert_eq!(colour.hex().to_string(), "ff00ff");
//! assert_eq!(colour.hex().to_string_with_hash(), "#ff00ff");
//! assert_eq!(colour.rgb().r(), &255);
//! ```
//!
//! Use [`conversions`] to convert between format types directly, and
//! [`operations`] to derive related colours.

#![warn(missing_docs)]

pub mod conversions;
pub mod errors;
pub mod formats;
pub mod operations;

use regex::Regex;

use errors::InvalidColourFormat;
use formats::{Hex, RGBFormat, HSV, RGB, RGBA};

const RGB_REGEX_STRING: &str = r"^rgb\((\d{1,3}), (\d{1,3}), (\d{1,3})\)$";
const RGBA_REGEX_STRING: &str = r"^rgba\((\d{1,3}), (\d{1,3}), (\d{1,3}), (0|1|0?\.\d+)\)$";
const RGBA_U8_ALPHA_REGEX_STRING: &str = r"^rgba\((\d{1,3}), (\d{1,3}), (\d{1,3}), (\d{1,3})\)$";
const HSV_REGEX_STRING: &str = r"^hsv\((\d+(?:\.\d+)?), (\d+(?:\.\d+)?), (\d+(?:\.\d+)?)\)$";
const HEX_REGEX_STRING: &str = r"^#?([0-9a-fA-F]{6})$";
const HEX_ALPHA_REGEX_STRING: &str = r"^#?([0-9a-fA-F]{6})([0-9a-fA-F]{2})$";

/// A colour parsed into its RGB, RGBA, HSV, and hexadecimal representations.
#[derive(Clone, Debug, PartialEq)]
pub struct Colour {
    rgb: RGB,
    rgba: RGBA,
    hsv: HSV,
    hex: Hex,
}

impl Colour {
    /// Parse a colour from one of the supported string formats.
    ///
    /// Supported inputs are `rgb(r, g, b)`, `rgba(r, g, b, a)` with either a
    /// floating-point or byte alpha, `hsv(h, s, v)`, six-digit hex with an
    /// optional `#`, and eight-digit hex with an alpha byte.
    ///
    /// ```
    /// use colour_utils::Colour;
    ///
    /// assert_eq!(Colour::new("rgb(255, 0, 255)").unwrap().hex().to_string(), "ff00ff");
    /// assert_eq!(Colour::new("#ff00ff80").unwrap().alpha_u8(), &128);
    /// ```
    pub fn new(string: &str) -> Result<Colour, InvalidColourFormat> {
        let rgb_regex: Regex = Regex::new(RGB_REGEX_STRING).unwrap();
        let rgba_regex: Regex = Regex::new(RGBA_REGEX_STRING).unwrap();
        let rgba_u8_alpha_regex: Regex = Regex::new(RGBA_U8_ALPHA_REGEX_STRING).unwrap();
        let hsv_regex: Regex = Regex::new(HSV_REGEX_STRING).unwrap();
        let hex_regex: Regex = Regex::new(HEX_REGEX_STRING).unwrap();
        let hex_alpha_regex: Regex = Regex::new(HEX_ALPHA_REGEX_STRING).unwrap();

        if rgb_regex.is_match(string) {
            let captures = rgb_regex.captures(string).unwrap();

            let r = captures
                .get(1)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let g = captures
                .get(2)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let b = captures
                .get(3)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            return Colour::new_from_rgb(r, g, b);
        }

        if rgba_regex.is_match(string) {
            let captures = rgba_regex.captures(string).unwrap();

            let r = captures
                .get(1)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let g = captures
                .get(2)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let b = captures
                .get(3)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let a = captures
                .get(4)
                .unwrap()
                .as_str()
                .parse::<f32>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;

            return Colour::new_from_rgba(r, g, b, Some(a), None);
        }

        if rgba_u8_alpha_regex.is_match(string) {
            let captures = rgba_u8_alpha_regex.captures(string).unwrap();

            let r = captures
                .get(1)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let g = captures
                .get(2)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let b = captures
                .get(3)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let a_u8 = captures
                .get(4)
                .unwrap()
                .as_str()
                .parse::<u8>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;

            return Colour::new_from_rgba(r, g, b, None, Some(a_u8));
        }

        if hsv_regex.is_match(string) {
            let captures = hsv_regex.captures(string).unwrap();

            let h = captures
                .get(1)
                .unwrap()
                .as_str()
                .parse::<f32>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let s = captures
                .get(2)
                .unwrap()
                .as_str()
                .parse::<f32>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;
            let v = captures
                .get(3)
                .unwrap()
                .as_str()
                .parse::<f32>()
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;

            return Colour::new_from_hsv(h, s, v);
        }

        if hex_regex.is_match(string) {
            return Colour::new_from_hex(string);
        }

        if hex_alpha_regex.is_match(string) {
            let captures = hex_alpha_regex.captures(string).unwrap();
            let hex_part = captures.get(1).unwrap().as_str();
            let alpha_part = captures.get(2).unwrap().as_str();

            let colour_from_hex = Colour::new_from_hex(hex_part)?;

            let a_u8 = u8::from_str_radix(alpha_part, 16)
                .map_err(|_err| InvalidColourFormat::FormatNotRecognisedError)?;

            return Colour::new_from_rgba(
                *colour_from_hex.rgb().r(),
                *colour_from_hex.rgb().g(),
                *colour_from_hex.rgb().b(),
                None,
                Some(a_u8),
            );
        }

        Err(InvalidColourFormat::FormatNotRecognisedError)
    }

    /// Construct a colour from 8-bit RGB components.
    ///
    /// The alpha channel is fully opaque.
    pub fn new_from_rgb(r: u8, g: u8, b: u8) -> Result<Colour, InvalidColourFormat> {
        let rgb = RGB::new(r, g, b)?;

        Ok(Colour {
            rgb,
            rgba: RGBA::from(rgb),
            hsv: conversions::rgb_to_hsv(&rgb)?,
            hex: conversions::rgb_to_hex(&rgb)?,
        })
    }

    /// Construct a colour from RGB components and an optional alpha value.
    ///
    /// Pass either a floating-point alpha in `0.0..=1.0`, a byte alpha in
    /// `0..=255`, or neither for an opaque colour.
    pub fn new_from_rgba(
        r: u8,
        g: u8,
        b: u8,
        a: Option<f32>,
        a_u8: Option<u8>,
    ) -> Result<Colour, InvalidColourFormat> {
        let rgba = RGBA::new(r, g, b, a, a_u8)?;
        let rgb = RGB::from(rgba);

        Ok(Colour {
            rgb,
            rgba,
            hsv: conversions::rgb_to_hsv(&rgb)?,
            hex: conversions::rgb_to_hex(&rgb)?,
        })
    }

    /// Construct a colour from hue, saturation, and value components.
    ///
    /// Hue is in `0.0..=360.0`; saturation and value are in `0.0..=100.0`.
    pub fn new_from_hsv(h: f32, s: f32, v: f32) -> Result<Colour, InvalidColourFormat> {
        let hsv = HSV::new(h, s, v)?;
        let rgb = conversions::hsv_to_rgb(&hsv)?;

        Ok(Colour {
            rgb,
            rgba: RGBA::from(rgb),
            hsv,
            hex: conversions::hsv_to_hex(&hsv)?,
        })
    }

    /// Construct a colour from a six-digit hexadecimal string.
    ///
    /// The leading `#` is optional. The alpha channel is fully opaque; use
    /// [`Colour::new`] for eight-digit hex with an alpha byte.
    pub fn new_from_hex(hex: &str) -> Result<Colour, InvalidColourFormat> {
        let hex = Hex::new(hex)?;
        let rgb = conversions::hex_to_rgb(&hex)?;

        Ok(Colour {
            rgb: conversions::hex_to_rgb(&hex)?,
            rgba: RGBA::from(rgb),
            hsv: conversions::hex_to_hsv(&hex)?,
            hex: hex.clone(),
        })
    }

    /// Replace this colour using any input accepted by [`Colour::new`].
    ///
    /// All four representations are recomputed before the update takes effect.
    /// Inputs without an alpha channel make the colour fully opaque. If parsing
    /// or conversion fails, the original colour is unchanged and the error
    /// from [`Colour::new`] is returned.
    ///
    /// ```
    /// use colour_utils::Colour;
    ///
    /// let mut colour = Colour::new("rgb(0, 0, 0)").unwrap();
    /// colour.set("#ff000080").unwrap();
    /// assert_eq!(colour.alpha_u8(), &128);
    ///
    /// assert!(colour.set("#xyz").is_err());
    /// assert_eq!(colour.rgba().to_hex_string(), "ff000080");
    /// ```
    pub fn set(&mut self, string: &str) -> Result<(), InvalidColourFormat> {
        *self = Self::new(string)?;
        Ok(())
    }

    /// Return the RGB representation.
    pub fn rgb(&self) -> &RGB {
        &self.rgb
    }

    /// Return the RGBA representation.
    pub fn rgba(&self) -> &RGBA {
        &self.rgba
    }

    /// Return the HSV representation.
    pub fn hsv(&self) -> &HSV {
        &self.hsv
    }

    /// Return the hexadecimal representation.
    ///
    /// The stored hex value has no alpha component; use [`Colour::alpha`] or
    /// [`Colour::alpha_u8`] for that.
    pub fn hex(&self) -> &Hex {
        &self.hex
    }

    /// Return the alpha channel as a value in `0.0..=1.0`.
    pub fn alpha(&self) -> &f32 {
        self.rgba.a()
    }

    /// Return the alpha channel as a byte in `0..=255`.
    pub fn alpha_u8(&self) -> &u8 {
        self.rgba.a_u8()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_regex_works() {
        let rgb_regex: Regex = Regex::new(RGB_REGEX_STRING).unwrap();
        assert!(rgb_regex.is_match("rgb(255, 255, 255)"));
    }

    #[test]
    fn rgb_regex_fails_correctly() {
        let rgb_regex: Regex = Regex::new(RGB_REGEX_STRING).unwrap();
        assert!(!rgb_regex.is_match("rgb(255.0, -2, 9999)"));
    }

    #[test]
    fn rgba_regex_works() {
        let rgba_regex: Regex = Regex::new(RGBA_REGEX_STRING).unwrap();
        assert!(rgba_regex.is_match("rgba(255, 255, 255, 0.5)"));
    }

    #[test]
    fn rgba_u8_alpha_regex_works() {
        let rgba_u8_alpha_regex: Regex = Regex::new(RGBA_U8_ALPHA_REGEX_STRING).unwrap();
        assert!(rgba_u8_alpha_regex.is_match("rgba(255, 255, 255, 128)"));
    }

    #[test]
    fn hsv_regex_works() {
        let hsv_regex: Regex = Regex::new(HSV_REGEX_STRING).unwrap();
        assert!(hsv_regex.is_match("hsv(0.0, 0.0, 100.0)"));
    }

    #[test]
    fn hex_regex_works() {
        let hex_regex: Regex = Regex::new(HEX_REGEX_STRING).unwrap();
        assert!(hex_regex.is_match("#ffffff"));
    }

    #[test]
    fn hex_alpha_regex_works() {
        let hex_alpha_regex: Regex = Regex::new(HEX_ALPHA_REGEX_STRING).unwrap();
        assert!(hex_alpha_regex.is_match("#ffffffff"));
    }

    #[test]
    fn new_with_rgb_input_works() {
        let colour = Colour::new("rgb(255, 255, 255)").unwrap();
        let white_rgb = RGB::new(255, 255, 255).unwrap();
        assert_eq!(colour.rgb(), &white_rgb);
    }

    #[test]
    fn new_with_rgba_input_works() {
        let colour = Colour::new("rgba(255, 255, 255, 0.5)").unwrap();
        let white_rgba = RGBA::new(255, 255, 255, Some(0.5), None).unwrap();
        assert_eq!(colour.rgba(), &white_rgba);
    }

    #[test]
    fn new_with_rgba_u8_alpha_input_works() {
        let colour = Colour::new("rgba(255, 255, 255, 128)").unwrap();
        let white_rgba = RGBA::new(255, 255, 255, None, Some(128)).unwrap();
        assert_eq!(colour.rgba(), &white_rgba);
    }

    #[test]
    fn new_with_hsv_input_works() {
        let colour = Colour::new("hsv(0.0, 0.0, 100.0)").unwrap();
        let white_hsv = HSV::new(0.0, 0.0, 100.0).unwrap();
        assert_eq!(colour.hsv(), &white_hsv);
    }

    #[test]
    fn new_with_hex_input_works() {
        let colour = Colour::new("#ffffff").unwrap();
        let white_hex = Hex::new("#ffffff").unwrap();
        assert_eq!(colour.hex(), &white_hex);
    }

    #[test]
    fn new_with_hex_alpha_input_works() {
        let colour = Colour::new("#ffffffff").unwrap();
        let white_hex = Hex::new("#ffffff").unwrap();
        assert_eq!(colour.hex(), &white_hex);
        let white_rgba = RGBA::new(255, 255, 255, None, Some(255)).unwrap();
        assert_eq!(colour.rgba(), &white_rgba);
    }

    #[test]
    fn new_rejects_short_hex_without_panicking() {
        for input in ["#f", "#fff", "f", "fff", "#ff00ff00f", "#gggggg"] {
            assert!(
                Colour::new(input).is_err(),
                "expected {input:?} to be rejected"
            );
        }
    }

    #[test]
    fn new_without_hash_hex_works() {
        let colour = Colour::new("ff00ff").unwrap();
        assert_eq!(colour.hex().to_string_with_hash(), "#ff00ff");
    }

    #[test]
    fn set_recomputes_all_formats_and_replaces_alpha() {
        let mut colour = Colour::new("#11223380").unwrap();

        for input in [
            "rgb(255, 0, 0)",
            "rgba(0, 255, 0, 0.5)",
            "hsv(210.5, 75, 80)",
            "rgba(10, 20, 30, 64)",
            "abcdef",
            "#33669900",
        ] {
            colour.set(input).unwrap();
            assert_eq!(colour, Colour::new(input).unwrap(), "updating with {input}");
        }
    }

    #[test]
    fn set_preserves_the_colour_on_error() {
        let original = Colour::new("#12345678").unwrap();
        let mut colour = original.clone();

        for input in [
            "#fff",
            "rgb(256, 0, 0)",
            "rgba(1, 2, 3, 999)",
            "hsv(361, 50, 50)",
        ] {
            assert_eq!(
                colour.set(input).unwrap_err(),
                Colour::new(input).unwrap_err(),
                "updating with {input}"
            );
            assert_eq!(colour, original, "updating with {input}");
        }
    }
}
