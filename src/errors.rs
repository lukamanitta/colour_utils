//! Error types returned by parsing, conversion, and colour operations.

use std::error;
use std::fmt;
use std::num;

/// The error returned when a colour cannot be parsed, converted, or constructed.
#[derive(Debug, Clone, PartialEq)]
pub enum InvalidColourFormat {
    /// A colour component is outside its valid range.
    ArgOutOfBoundsError,
    /// A conversion between colour formats failed.
    FailedConversionError,
    /// The input did not match any supported colour format.
    FormatNotRecognisedError,
    /// Both a floating-point and a byte alpha channel were provided.
    MultipleAlphaFormatsError,
    /// An alpha channel was required but none was provided.
    NoAlphaFormatProvidedError,
    /// A hexadecimal component could not be parsed as an integer.
    HexParseError(num::ParseIntError),
}

impl fmt::Display for InvalidColourFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArgOutOfBoundsError => write!(f, "a colour component is out of bounds"),
            Self::FailedConversionError => write!(f, "the colour conversion failed"),
            Self::FormatNotRecognisedError => write!(f, "the colour format was not recognised"),
            Self::MultipleAlphaFormatsError => {
                write!(f, "both floating-point and byte alpha values were provided")
            }
            Self::NoAlphaFormatProvidedError => write!(f, "no alpha value was provided"),
            Self::HexParseError(error) => write!(f, "failed to parse a hex component: {error}"),
        }
    }
}

impl error::Error for InvalidColourFormat {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::HexParseError(error) => Some(error),
            _ => None,
        }
    }
}

impl From<num::ParseIntError> for InvalidColourFormat {
    fn from(error: num::ParseIntError) -> Self {
        Self::HexParseError(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn display_messages_identify_the_variant() {
        assert_eq!(
            InvalidColourFormat::ArgOutOfBoundsError.to_string(),
            "a colour component is out of bounds"
        );
        assert_eq!(
            InvalidColourFormat::FormatNotRecognisedError.to_string(),
            "the colour format was not recognised"
        );
        assert_eq!(
            InvalidColourFormat::FailedConversionError.to_string(),
            "the colour conversion failed"
        );
    }

    #[test]
    fn hex_parse_errors_chain_to_the_source() {
        let error = InvalidColourFormat::from("zz".parse::<u8>().unwrap_err());
        assert!(error.source().is_some());
        assert!(error
            .to_string()
            .contains("failed to parse a hex component"));
    }
}
