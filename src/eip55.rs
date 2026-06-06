use crate::keccak::keccak256;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    InvalidLength(usize),
    InvalidHex(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::InvalidLength(n) => {
                write!(f, "address must contain 40 hex characters, got {n}")
            }
            AddressError::InvalidHex(c) => {
                write!(f, "address contains a non-hex character: {c}")
            }
        }
    }
}

impl std::error::Error for AddressError {}

fn raw_address(input: &str) -> &str {
    input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input)
}

pub fn normalize(input: &str) -> Result<String, AddressError> {
    let raw = raw_address(input);
    if raw.len() != 40 {
        return Err(AddressError::InvalidLength(raw.len()));
    }
    for c in raw.chars() {
        if !c.is_ascii_hexdigit() {
            return Err(AddressError::InvalidHex(c));
        }
    }
    Ok(raw.to_ascii_lowercase())
}

pub fn checksum(input: &str) -> Result<String, AddressError> {
    let lower = normalize(input)?;
    let digest = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");

    for (i, c) in lower.chars().enumerate() {
        if c.is_ascii_alphabetic() {
            let nibble = if i % 2 == 0 {
                digest[i / 2] >> 4
            } else {
                digest[i / 2] & 0x0f
            };
            if nibble >= 8 {
                out.push(c.to_ascii_uppercase());
            } else {
                out.push(c);
            }
        } else {
            out.push(c);
        }
    }

    Ok(out)
}

pub fn validate(input: &str) -> Result<bool, AddressError> {
    let canonical = checksum(input)?;
    Ok(canonical == input)
}
