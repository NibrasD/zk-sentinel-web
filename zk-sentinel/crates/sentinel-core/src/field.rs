//! Field arithmetic for BN254.

use ark_bn254::Fq;
use ark_ff::{Field, PrimeField, Zero, BigInteger};
use num_bigint::BigUint;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::ops::{Add, Sub, Mul, Neg};
use std::str::FromStr;

/// A field element in the BN254 scalar field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldElement(pub Fq);

impl Serialize for FieldElement {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let big_uint = BigUint::from_bytes_le(&self.0.into_bigint().to_bytes_le());
        serializer.serialize_str(&big_uint.to_string())
    }
}

impl<'de> Deserialize<'de> for FieldElement {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let big_uint = BigUint::from_str(&s).map_err(serde::de::Error::custom)?;
        Ok(FieldElement(Fq::from(big_uint)))
    }
}

impl FieldElement {
    /// The size of the BN254 scalar field as a BigUint.
    pub fn field_size() -> BigUint {
        BigUint::from_bytes_le(&Fq::MODULUS.to_bytes_le())
    }

    /// Returns true if the field element is zero.
    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    /// Returns the multiplicative inverse of the field element, if it exists.
    pub fn inverse(&self) -> Option<Self> {
        self.0.inverse().map(FieldElement)
    }
}

impl Add for FieldElement {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        FieldElement(self.0 + rhs.0)
    }
}

impl Sub for FieldElement {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        FieldElement(self.0 - rhs.0)
    }
}

impl Mul for FieldElement {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        FieldElement(self.0 * rhs.0)
    }
}

impl Neg for FieldElement {
    type Output = Self;

    fn neg(self) -> Self::Output {
        FieldElement(-self.0)
    }
}

impl fmt::Display for FieldElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let big_int = BigUint::from_bytes_le(&self.0.into_bigint().to_bytes_le());
        write!(f, "{}", big_int)
    }
}

impl From<u64> for FieldElement {
    fn from(val: u64) -> Self {
        FieldElement(Fq::from(val))
    }
}

impl From<i64> for FieldElement {
    fn from(val: i64) -> Self {
        if val >= 0 {
            FieldElement(Fq::from(val as u64))
        } else {
            -FieldElement(Fq::from((-val) as u64))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_wrap() {
        let p = FieldElement::field_size();
        let _p_minus_1 = p.clone() - BigUint::from(1u32);
        
        let minus_one = FieldElement::from(1i64).neg();
        let one = FieldElement::from(1u64);
        
        let zero = minus_one + one;
        assert!(zero.is_zero());
    }

    #[test]
    fn test_arithmetic() {
        let a = FieldElement::from(5u64);
        let b = FieldElement::from(3u64);
        
        assert_eq!((a + b).to_string(), "8");
        assert_eq!((a - b).to_string(), "2");
        assert_eq!((a * b).to_string(), "15");
    }
}
