//! The one canonical short-identifier mint.

use std::collections::BTreeSet;

use crate::{MAXIMUM_CODE_LENGTH, MINIMUM_CODE_LENGTH};
use crate::{ShortCode, ShortIdentifierError};

const CODE_RADIX: u64 = 36;
const RANDOM_DRAWS_PER_LENGTH: usize = 128;

/// A typed source of random draws used by [`ShortIdentifierMint`].
pub trait RandomDraw {
    /// Produce one uniformly unconstrained 64-bit draw.
    fn draw_u64(&mut self) -> Result<u64, ShortIdentifierError>;
}

/// The operating-system random source used by [`ShortIdentifierMint::mint`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemRandomDraw;

impl RandomDraw for SystemRandomDraw {
    fn draw_u64(&mut self) -> Result<u64, ShortIdentifierError> {
        let mut bytes = [0_u8; std::mem::size_of::<u64>()];
        getrandom::fill(&mut bytes).map_err(|_| ShortIdentifierError::RandomnessUnavailable)?;
        Ok(u64::from_be_bytes(bytes))
    }
}

/// The canonical allocation policy over a caller-supplied live-set snapshot.
///
/// The mint does not persist allocations. Its owner supplies the currently used
/// codes and records each successful result in that authoritative live set
/// before constructing the next snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortIdentifierMint<Code>
where
    Code: ShortCode,
{
    used: BTreeSet<Code>,
    minimum_length: usize,
    maximum_length: usize,
}

impl<Code> ShortIdentifierMint<Code>
where
    Code: ShortCode,
{
    /// Build the production four-to-seven-character mint over the live code
    /// set. Equal numeric codes deduplicate before allocation.
    pub fn new(codes: impl IntoIterator<Item = Code>) -> Self {
        Self {
            used: codes.into_iter().collect(),
            minimum_length: MINIMUM_CODE_LENGTH,
            maximum_length: MAXIMUM_CODE_LENGTH,
        }
    }

    /// Mint a code from the operating-system random source.
    pub fn mint(&self) -> Result<Code, ShortIdentifierError> {
        self.mint_with(&mut SystemRandomDraw)
    }

    /// Mint with an injected draw source. A daemon may own the entropy source
    /// while retaining this one allocation algorithm.
    pub fn mint_with(&self, draw: &mut impl RandomDraw) -> Result<Code, ShortIdentifierError> {
        for length in self.minimum_length..=self.maximum_length {
            match self.mint_at_length(length, draw) {
                Ok(code) => return Ok(code),
                Err(ShortIdentifierError::Saturated { .. }) => continue,
                Err(error) => return Err(error),
            }
        }
        Err(ShortIdentifierError::Exhausted {
            minimum: self.minimum_length,
            maximum: self.maximum_length,
        })
    }

    fn mint_at_length(
        &self,
        length: usize,
        draw: &mut impl RandomDraw,
    ) -> Result<Code, ShortIdentifierError> {
        let range = CodeRange::new(length, self.minimum_length);
        for _ in 0..RANDOM_DRAWS_PER_LENGTH {
            let candidate =
                range.code_from_value(range.first_value + draw.draw_u64()? % range.value_count);
            if !self.used.contains(&candidate) {
                return Ok(candidate);
            }
        }
        range
            .first_available(&self.used)
            .ok_or(ShortIdentifierError::Saturated { length })
    }

    #[cfg(test)]
    fn with_test_bounds(
        codes: impl IntoIterator<Item = Code>,
        minimum: usize,
        maximum: usize,
    ) -> Self {
        Self {
            used: codes.into_iter().collect(),
            minimum_length: minimum,
            maximum_length: maximum,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CodeRange {
    first_value: u64,
    value_count: u64,
}

impl CodeRange {
    fn new(length: usize, minimum_length: usize) -> Self {
        let first_value = if length == minimum_length {
            0
        } else {
            Self::radix_power(length - 1)
        };
        Self {
            first_value,
            value_count: Self::radix_power(length) - first_value,
        }
    }

    fn code_from_value<Code>(self, value: u64) -> Code
    where
        Code: ShortCode,
    {
        Code::from_value(value).expect("mint ranges remain within the seven-character bound")
    }

    fn first_available<Code>(self, used: &BTreeSet<Code>) -> Option<Code>
    where
        Code: ShortCode,
    {
        let end = self.first_value + self.value_count;
        (self.first_value..end)
            .map(|value| self.code_from_value(value))
            .find(|code| !used.contains(code))
    }

    const fn radix_power(exponent: usize) -> u64 {
        let mut value = 1;
        let mut position = 0;
        while position < exponent {
            value *= CODE_RADIX;
            position += 1;
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SchemaShortCode;

    #[derive(Clone, Debug)]
    struct SeededDraw {
        values: Vec<u64>,
        cursor: usize,
    }

    impl SeededDraw {
        fn new(values: Vec<u64>) -> Self {
            Self { values, cursor: 0 }
        }
    }

    impl RandomDraw for SeededDraw {
        fn draw_u64(&mut self) -> Result<u64, ShortIdentifierError> {
            let value = self.values[self.cursor % self.values.len()];
            self.cursor += 1;
            Ok(value)
        }
    }

    fn codes_at_length(length: usize) -> Vec<SchemaShortCode> {
        let range = CodeRange::new(length, length);
        (range.first_value..range.first_value + range.value_count)
            .map(|value| range.code_from_value(value))
            .collect()
    }

    #[test]
    fn seeded_draws_mint_deterministically() {
        let mint = ShortIdentifierMint::<SchemaShortCode>::new([]);
        let mut first_draw = SeededDraw::new(vec![42]);
        let mut second_draw = SeededDraw::new(vec![42]);
        assert_eq!(
            mint.mint_with(&mut first_draw).expect("first mint"),
            mint.mint_with(&mut second_draw).expect("second mint")
        );
    }

    #[test]
    fn collisions_fall_back_to_the_first_free_code() {
        let mut occupied = codes_at_length(1);
        let expected = occupied.pop().expect("one free code");
        let mint = ShortIdentifierMint::with_test_bounds(occupied, 1, 1);
        let mut draws = SeededDraw::new(vec![0]);
        assert_eq!(mint.mint_with(&mut draws).expect("fallback mint"), expected);
    }

    #[test]
    fn saturated_length_is_a_typed_outcome() {
        let mint = ShortIdentifierMint::with_test_bounds(codes_at_length(1), 1, 1);
        let mut draws = SeededDraw::new(vec![0]);
        assert_eq!(
            mint.mint_at_length(1, &mut draws),
            Err(ShortIdentifierError::Saturated { length: 1 })
        );
    }

    #[test]
    fn a_saturated_length_grows_to_the_next_length() {
        let mint = ShortIdentifierMint::with_test_bounds(codes_at_length(1), 1, 2);
        let mut draws = SeededDraw::new(vec![0]);
        assert_eq!(
            mint.mint_with(&mut draws).expect("grown mint").value(),
            CODE_RADIX
        );
    }

    #[test]
    fn full_bounds_return_a_typed_exhaustion() {
        let mint = ShortIdentifierMint::with_test_bounds(codes_at_length(1), 1, 1);
        let mut draws = SeededDraw::new(vec![0]);
        assert_eq!(
            mint.mint_with(&mut draws),
            Err(ShortIdentifierError::Exhausted {
                minimum: 1,
                maximum: 1,
            })
        );
    }
}
