use colour_utils::conversions::{hex_to_rgb, rgb_to_hsv};
use colour_utils::errors::InvalidColourFormat;
use colour_utils::formats::{Hex, RGBFormat};
use colour_utils::operations::{blend, lighten};
use colour_utils::Colour;

#[test]
fn readme_quick_start() -> Result<(), InvalidColourFormat> {
    let colour = Colour::new("#ff00ff")?;

    assert_eq!(colour.hex().to_string(), "ff00ff");
    assert_eq!(colour.hex().to_string_with_hash(), "#ff00ff");
    assert_eq!(colour.rgb().r(), &255);
    assert_eq!(colour.hsv().h(), &300.0);
    Ok(())
}

#[test]
fn readme_updating_a_colour() -> Result<(), InvalidColourFormat> {
    let mut colour = Colour::new("#33669980")?;
    colour.set("hsv(120, 100, 100)")?;

    assert_eq!(colour.rgb().to_string(), "rgb(0, 255, 0)");
    assert_eq!(colour.rgba().to_hex_string(), "00ff00ff");
    Ok(())
}

#[test]
fn readme_conversions() -> Result<(), InvalidColourFormat> {
    let rgb = hex_to_rgb(&Hex::new("#336699")?)?;
    let hsv = rgb_to_hsv(&rgb)?;

    assert_eq!(rgb.to_string(), "rgb(51, 102, 153)");
    assert_eq!(hsv.to_string(), "hsv(210, 66.67, 60)");
    Ok(())
}

#[test]
fn readme_operations() -> Result<(), InvalidColourFormat> {
    let base = Colour::new("#336699")?;
    let lighter = lighten(&base, 1.2)?;
    let mixed = blend(&base, &lighter, 0.5)?;

    assert_eq!(mixed.hex().to_string().len(), 6);
    Ok(())
}
