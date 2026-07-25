//! The canonical numeric base36 short code and its textual boundary.

use std::fmt;
use std::str::FromStr;

use rkyv::rancor::{Fallible, Source};
use rkyv::string::{ArchivedString, StringResolver};
use rkyv::with::{ArchiveWith, DeserializeWith, SerializeWith};
use rkyv::{Place, SerializeUnsized};

use crate::ShortIdentifierError;

/// The shortest code issued by the family mint.
pub const MINIMUM_CODE_LENGTH: usize = 4;
/// The longest code issued by the family mint.
pub const MAXIMUM_CODE_LENGTH: usize = 7;
const CODE_RADIX: u64 = 36;
const MAXIMUM_CODE_VALUE: u64 = 78_364_164_095;

/// A validated base36 value with one canonical lowercase textual spelling.
///
/// Program truth is the numeric value. Text is constructed only at the
/// parse/display boundary. The custom rkyv field adapter deliberately archives
/// that canonical text so existing `ShortCode(String)` archives remain
/// byte-compatible across relocation.
#[derive(
    Clone, Copy, Eq, Ord, PartialEq, PartialOrd, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize,
)]
pub struct ShortCode {
    #[rkyv(with = ShortCodeArchiveText)]
    value: u64,
}

impl ShortCode {
    /// Construct from encoded numeric truth.
    pub const fn from_value(value: u64) -> Result<Self, ShortIdentifierError> {
        if value > MAXIMUM_CODE_VALUE {
            return Err(ShortIdentifierError::ValueOutOfRange { found: value });
        }
        Ok(Self { value })
    }

    /// The encoded numeric truth.
    pub const fn value(self) -> u64 {
        self.value
    }

    /// Render the one canonical lowercase base36 spelling.
    pub fn to_base36(&self) -> String {
        let mut value = self.value;
        let mut digits = Vec::with_capacity(MAXIMUM_CODE_LENGTH);
        while value > 0 {
            digits.push(Self::base36_character((value % CODE_RADIX) as u8));
            value /= CODE_RADIX;
        }
        while digits.len() < MINIMUM_CODE_LENGTH {
            digits.push('0');
        }
        digits.iter().rev().collect()
    }

    const fn from_valid_value(value: u64) -> Self {
        Self { value }
    }

    const fn base36_character(digit: u8) -> char {
        match digit {
            0..=9 => char::from_u32((b'0' + digit) as u32)
                .expect("ASCII base36 digits are valid Unicode scalar values"),
            10..=35 => char::from_u32((b'a' + digit - 10) as u32)
                .expect("ASCII base36 letters are valid Unicode scalar values"),
            _ => unreachable!(),
        }
    }
}

impl FromStr for ShortCode {
    type Err = ShortIdentifierError;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        let length = code.chars().count();
        if !(MINIMUM_CODE_LENGTH..=MAXIMUM_CODE_LENGTH).contains(&length) {
            return Err(ShortIdentifierError::InvalidLength { found: length });
        }
        if !code
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase())
        {
            return Err(ShortIdentifierError::InvalidAlphabet);
        }
        let value = u64::from_str_radix(code, CODE_RADIX as u32)
            .map_err(|_| ShortIdentifierError::InvalidAlphabet)?;
        let parsed = Self::from_value(value)?;
        if parsed.to_base36() != code {
            return Err(ShortIdentifierError::NonCanonicalSpelling);
        }
        Ok(parsed)
    }
}

impl TryFrom<&str> for ShortCode {
    type Error = ShortIdentifierError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for ShortCode {
    type Error = ShortIdentifierError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl fmt::Display for ShortCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_base36())
    }
}

impl fmt::Debug for ShortCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("ShortCode")
            .field(&self.to_base36())
            .finish()
    }
}

/// Archives numeric `ShortCode` truth as its published canonical string layout.
struct ShortCodeArchiveText;

impl ArchiveWith<u64> for ShortCodeArchiveText {
    type Archived = ArchivedString;
    type Resolver = StringResolver;

    fn resolve_with(field: &u64, resolver: Self::Resolver, out: Place<Self::Archived>) {
        let canonical = ShortCode::from_valid_value(*field).to_base36();
        ArchivedString::resolve_from_str(&canonical, resolver, out);
    }
}

impl<Serializer> SerializeWith<u64, Serializer> for ShortCodeArchiveText
where
    Serializer: Fallible + ?Sized,
    Serializer::Error: Source,
    str: SerializeUnsized<Serializer>,
{
    fn serialize_with(
        field: &u64,
        serializer: &mut Serializer,
    ) -> Result<Self::Resolver, Serializer::Error> {
        let canonical = ShortCode::from_valid_value(*field).to_base36();
        ArchivedString::serialize_from_str(&canonical, serializer)
    }
}

impl<Deserializer> DeserializeWith<ArchivedString, u64, Deserializer> for ShortCodeArchiveText
where
    Deserializer: Fallible + ?Sized,
    Deserializer::Error: Source,
{
    fn deserialize_with(
        field: &ArchivedString,
        _: &mut Deserializer,
    ) -> Result<u64, Deserializer::Error> {
        field
            .as_str()
            .parse::<ShortCode>()
            .map(ShortCode::value)
            .map_err(Deserializer::Error::new)
    }
}
