# colour_utils

[![CI](https://github.com/lukamanitta/colour_utils/actions/workflows/ci.yml/badge.svg)](https://github.com/lukamanitta/colour_utils/actions/workflows/ci.yml)
[![docs.rs](https://docs.rs/colour_utils/badge.svg)](https://docs.rs/colour_utils)
[![crates.io](https://img.shields.io/crates/v/colour_utils.svg)](https://crates.io/crates/colour_utils)

Parse, convert, and manipulate colours in RGB, RGBA, HSV, and hexadecimal
formats.

`colour_utils` is a small, dependency-light library for applications that need
to accept colours from configuration files, convert between formats, or derive
related colours (for example, a lighter accent or a blended background).

## Installation

```sh
cargo add colour_utils
```

Or add it to `Cargo.toml` directly:

```toml
[dependencies]
colour_utils = "0.1"
```

## Quick start

```rust
use colour_utils::formats::RGBFormat;
use colour_utils::Colour;

let colour = Colour::new("#ff00ff")?;

assert_eq!(colour.hex().to_string(), "ff00ff");
assert_eq!(colour.hex().to_string_with_hash(), "#ff00ff");
assert_eq!(colour.rgb().r(), &255);
assert_eq!(colour.hsv().h(), &300.0);

# Ok::<(), colour_utils::errors::InvalidColourFormat>(())
```

`Colour::new` and `Colour::set` accept the following input formats:

| Format | Example | Notes |
|---|---|---|
| RGB | `rgb(255, 0, 255)` | Each channel is `0..=255` |
| RGBA (float alpha) | `rgba(255, 0, 255, 0.5)` | Alpha is `0.0..=1.0` |
| RGBA (byte alpha) | `rgba(255, 0, 255, 128)` | Alpha is `0..=255` |
| HSV | `hsv(300, 100, 100)` | Hue `0..=360`, saturation/value `0..=100` |
| Hex | `#ff00ff` or `ff00ff` | Six hex digits |
| Hex with alpha | `#ff00ff80` or `ff00ff80` | Alpha byte is stored in the RGBA form |

Hex output from `Hex::to_string()` does **not** include a leading `#`. Use
`Hex::to_string_with_hash()` when emitting CSS-style colours.

## Updating a colour

Use `colour.set(input)` to replace all four representations together. An input
without alpha makes the colour fully opaque. If the update fails, `set` returns
the same error as `Colour::new(input)` and leaves the colour unchanged.

```rust
use colour_utils::Colour;

let mut colour = Colour::new("#33669980")?;
colour.set("hsv(120, 100, 100)")?;

assert_eq!(colour.rgb().to_string(), "rgb(0, 255, 0)");
assert_eq!(colour.rgba().to_hex_string(), "00ff00ff");

# Ok::<(), colour_utils::errors::InvalidColourFormat>(())
```

## Conversions

The conversion functions are public and work on the format types directly:

```rust
use colour_utils::conversions::{hex_to_rgb, rgb_to_hsv};
use colour_utils::formats::Hex;

let rgb = hex_to_rgb(&Hex::new("#336699")?)?;
let hsv = rgb_to_hsv(&rgb)?;

assert_eq!(rgb.to_string(), "rgb(51, 102, 153)");
assert_eq!(hsv.to_string(), "hsv(210, 66.67, 60)");

# Ok::<(), colour_utils::errors::InvalidColourFormat>(())
```

Available conversions:

- `rgb_to_hsv`, `rgb_to_hex`
- `hsv_to_rgb`, `hsv_to_hex`
- `hex_to_rgb`, `hex_to_hsv`

## Operations

Operations take a `Colour` and return a new `Colour`:

| Function | Behaviour |
|---|---|
| `multiply_brightness(colour, multiplier)` | Multiplies HSV value and clamps to `0..=100` |
| `lighten(colour, multiplier)` | Alias for `multiply_brightness` |
| `darken(colour, multiplier)` | Divides HSV value by `multiplier` |
| `invert(colour)` | Inverts each RGB channel |
| `invert_brightness(colour)` | Inverts HSV value while keeping hue and saturation |
| `blend(a, b, ratio)` | Linear RGB blend; `0.0` is `a`, `1.0` is `b` |

```rust
use colour_utils::operations::{blend, lighten};
use colour_utils::Colour;

let base = Colour::new("#336699")?;
let lighter = lighten(&base, 1.2)?;
let mixed = blend(&base, &lighter, 0.5)?;

assert!(mixed.hex().to_string().len() == 6);

# Ok::<(), colour_utils::errors::InvalidColourFormat>(())
```

## Crate layout

| Module | Contents |
|---|---|
| `colour_utils::Colour` | Parsing and access to all representations |
| `colour_utils::formats` | `RGB`, `RGBA`, `HSV`, `Hex`, and the `RGBFormat` trait |
| `colour_utils::conversions` | Conversion functions between formats |
| `colour_utils::operations` | Brightness, inversion, and blending operations |
| `colour_utils::errors` | `InvalidColourFormat` |

## Development

The repository includes a Nix flake and a direnv configuration:

```sh
nix develop
# or, with direnv installed:
direnv allow
```

Then run the usual checks:

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
nix flake check
```

The minimum supported Rust version is **1.78**.

## Licence

Licensed under either of

- MIT licence ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 licence, shall
be dual licensed as above, without any additional terms or conditions.
