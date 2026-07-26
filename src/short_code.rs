//! The canonical numeric base36 short code and its capsule-kind boundary.

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use rkyv::rancor::{Fallible, Source};
use rkyv::string::{ArchivedString, StringResolver};
use rkyv::with::{ArchiveWith, DeserializeWith, SerializeWith};
use rkyv::{Archive, Deserialize as RkyvDeserialize, Place, Serialize, SerializeUnsized};

use crate::{
    ArchiveError, ContentHash, DomainSeparation, HashDomain, LayoutVersion, ShortIdentifierError,
};

/// The shortest code issued by the family mint.
pub const MINIMUM_CODE_LENGTH: usize = 4;
/// The longest code issued by the family mint.
pub const MAXIMUM_CODE_LENGTH: usize = 7;
const CODE_RADIX: u64 = 36;
const MAXIMUM_CODE_VALUE: u64 = 78_364_164_095;

/// The closed capsule dimension carried by a short code.
///
/// This is the leaf-owned contact enum for a downstream `protos::CapsuleKind`:
/// downstream code maps its own capsule vocabulary from this value, rather than
/// making this dependency leaf depend upward on `protos`.
#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    rkyv::Archive,
    rkyv::Deserialize,
    rkyv::Serialize,
)]
pub enum CapsuleCodeKind {
    /// A Schema capsule.
    Schema,
    /// A Logos capsule.
    Logos,
    /// A Nomos capsule.
    Nomos,
}

mod capsule_kind_seal {
    pub trait Sealed {}
}

/// The common API of the three closed, typed short-code identities.
///
/// `SchemaShortCode`, `LogosShortCode`, and `NomosShortCode` are distinct
/// concrete types. This trait supports generic owners such as
/// [`ShortIdentifierMint`](crate::ShortIdentifierMint) without reopening an
/// untyped `ShortCode` value.
///
/// ```compile_fail
/// use content_identity::{NomosShortCode, SchemaShortCode};
///
/// fn requires_schema(_: SchemaShortCode) {}
/// let nomos = NomosShortCode::from_value(1).expect("bounded code");
/// requires_schema(nomos);
/// ```
pub trait ShortCode: capsule_kind_seal::Sealed + Copy + Ord {
    /// The leaf-owned capsule-kind contact value for this code type.
    const CAPSULE_KIND: CapsuleCodeKind;

    /// Construct this specific kind of code from the bounded numeric value.
    fn from_value(value: u64) -> Result<Self, ShortIdentifierError>;

    /// The encoded numeric truth.
    fn value(self) -> u64;

    /// The kind carried by this code and its archive.
    fn capsule_kind(self) -> CapsuleCodeKind;

    /// Render the one canonical lowercase base36 spelling.
    fn to_base36(&self) -> String;
}

/// The hash domain for one typed, canonical short-code archive.
///
/// This is a new domain because R4 makes the archive kind-bearing. Its archive
/// includes the capsule kind, while the `Code` parameter makes the returned
/// witness impossible to substitute between Schema, Logos, and Nomos.
pub struct ShortCodeArchiveDomain<Code>(PhantomData<fn() -> Code>);

impl<Code> HashDomain for ShortCodeArchiveDomain<Code>
where
    Code: ShortCode,
{
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "content-identity 2026 capsule short-code archive",
            layout: LayoutVersion::new(1),
        }
    }
}

macro_rules! define_short_code {
    ($name:ident, $archive_kind:ident, $kind:expr) => {
        /// A validated, kind-bearing base36 short code.
        ///
        /// Program truth is private numeric storage plus the private, checked
        /// capsule tag. Text is constructed only at parse/display boundaries.
        /// The rkyv archive retains canonical base36 text and adds the tag, a
        /// deliberate R4 archive-layout break from the prior string-only form.
        #[derive(
            Clone,
            Copy,
            Eq,
            Ord,
            PartialEq,
            PartialOrd,
            rkyv::Archive,
            rkyv::Deserialize,
            rkyv::Serialize,
        )]
        pub struct $name {
            #[rkyv(with = $archive_kind)]
            kind: CapsuleCodeKind,
            #[rkyv(with = ShortCodeArchiveText)]
            value: u64,
        }

        impl $name {
            /// Construct this capsule kind from encoded numeric truth.
            pub const fn from_value(value: u64) -> Result<Self, ShortIdentifierError> {
                if value > MAXIMUM_CODE_VALUE {
                    return Err(ShortIdentifierError::ValueOutOfRange { found: value });
                }
                Ok(Self { kind: $kind, value })
            }

            /// The encoded numeric truth.
            pub const fn value(self) -> u64 {
                self.value
            }

            /// The capsule dimension, for a downstream `protos::CapsuleKind` adapter.
            pub const fn capsule_kind(self) -> CapsuleCodeKind {
                self.kind
            }

            /// Render the one canonical lowercase base36 spelling.
            pub fn to_base36(&self) -> String {
                base36_spelling(self.value)
            }

            /// Derive the typed identity of this code's canonical kind-bearing archive.
            pub fn archive_identity(
                &self,
            ) -> Result<ContentHash<ShortCodeArchiveDomain<Self>>, ArchiveError> {
                ContentHash::of_core(self)
            }

            const fn from_valid_value(value: u64) -> Self {
                Self { kind: $kind, value }
            }
        }

        impl capsule_kind_seal::Sealed for $name {}

        impl ShortCode for $name {
            const CAPSULE_KIND: CapsuleCodeKind = $kind;

            fn from_value(value: u64) -> Result<Self, ShortIdentifierError> {
                Self::from_value(value)
            }

            fn value(self) -> u64 {
                self.value()
            }

            fn capsule_kind(self) -> CapsuleCodeKind {
                self.capsule_kind()
            }

            fn to_base36(&self) -> String {
                self.to_base36()
            }
        }

        impl FromStr for $name {
            type Err = ShortIdentifierError;

            fn from_str(code: &str) -> Result<Self, Self::Err> {
                Ok(Self::from_valid_value(parse_base36(code)?))
            }
        }

        impl TryFrom<&str> for $name {
            type Error = ShortIdentifierError;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl TryFrom<String> for $name {
            type Error = ShortIdentifierError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.to_base36())
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter
                    .debug_tuple(stringify!($name))
                    .field(&self.to_base36())
                    .finish()
            }
        }

        /// Checks this concrete type's fixed archive kind on restore.
        pub struct $archive_kind;

        impl ArchiveWith<CapsuleCodeKind> for $archive_kind {
            type Archived = rkyv::Archived<CapsuleCodeKind>;
            type Resolver = <CapsuleCodeKind as rkyv::Archive>::Resolver;

            fn resolve_with(
                field: &CapsuleCodeKind,
                resolver: Self::Resolver,
                out: Place<Self::Archived>,
            ) {
                field.resolve(resolver, out);
            }
        }

        impl<Serializer> SerializeWith<CapsuleCodeKind, Serializer> for $archive_kind
        where
            Serializer: Fallible + ?Sized,
            CapsuleCodeKind: rkyv::Serialize<Serializer>,
        {
            fn serialize_with(
                field: &CapsuleCodeKind,
                serializer: &mut Serializer,
            ) -> Result<Self::Resolver, Serializer::Error> {
                field.serialize(serializer)
            }
        }

        impl<Deserializer>
            DeserializeWith<rkyv::Archived<CapsuleCodeKind>, CapsuleCodeKind, Deserializer>
            for $archive_kind
        where
            Deserializer: Fallible + ?Sized,
            Deserializer::Error: Source,
            rkyv::Archived<CapsuleCodeKind>: RkyvDeserialize<CapsuleCodeKind, Deserializer>,
        {
            fn deserialize_with(
                field: &rkyv::Archived<CapsuleCodeKind>,
                deserializer: &mut Deserializer,
            ) -> Result<CapsuleCodeKind, Deserializer::Error> {
                let found = field.deserialize(deserializer)?;
                if found != $kind {
                    return Err(Deserializer::Error::new(
                        ShortIdentifierError::ArchiveKindMismatch {
                            expected: $kind,
                            found,
                        },
                    ));
                }
                Ok(found)
            }
        }
    };
}

define_short_code!(
    SchemaShortCode,
    SchemaShortCodeArchiveKind,
    CapsuleCodeKind::Schema
);
define_short_code!(
    LogosShortCode,
    LogosShortCodeArchiveKind,
    CapsuleCodeKind::Logos
);
define_short_code!(
    NomosShortCode,
    NomosShortCodeArchiveKind,
    CapsuleCodeKind::Nomos
);

/// Archives numeric short-code truth as canonical base36 text.
pub struct ShortCodeArchiveText;

impl ArchiveWith<u64> for ShortCodeArchiveText {
    type Archived = ArchivedString;
    type Resolver = StringResolver;

    fn resolve_with(field: &u64, resolver: Self::Resolver, out: Place<Self::Archived>) {
        let canonical = base36_spelling(*field);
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
        let canonical = base36_spelling(*field);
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
        parse_base36(field.as_str()).map_err(Deserializer::Error::new)
    }
}

fn parse_base36(code: &str) -> Result<u64, ShortIdentifierError> {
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
    let canonical = base36_spelling(value);
    if canonical != code {
        return Err(ShortIdentifierError::NonCanonicalSpelling);
    }
    Ok(value)
}

fn base36_spelling(mut value: u64) -> String {
    let mut digits = Vec::with_capacity(MAXIMUM_CODE_LENGTH);
    while value > 0 {
        digits.push(base36_character((value % CODE_RADIX) as u8));
        value /= CODE_RADIX;
    }
    while digits.len() < MINIMUM_CODE_LENGTH {
        digits.push('0');
    }
    digits.iter().rev().collect()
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
