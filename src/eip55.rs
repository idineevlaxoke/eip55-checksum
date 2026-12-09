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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_known_vectors() {
        let vectors = [
            (
                "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed",
                "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
            ),
            (
                "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
                "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
            ),
            (
                "0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb",
                "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
            ),
        ];
        for (input, expected) in vectors {
            assert_eq!(checksum(input).unwrap(), expected);
        }
    }

    #[test]
    fn accepts_optional_upper_prefix() {
        let expected = "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359";
        assert_eq!(
            checksum("0Xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap(),
            expected
        );
    }

    #[test]
    fn accepts_bare_address() {
        let expected = "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed";
        assert_eq!(
            checksum("5aaeb6053f3e94c9b9a09f33669435e7ef1beaed").unwrap(),
            expected
        );
    }

    #[test]
    fn rejects_bad_lengths_and_characters() {
        assert_eq!(checksum("0x1234"), Err(AddressError::InvalidLength(4)));
        assert_eq!(checksum("0xzz"), Err(AddressError::InvalidLength(2)));
        let bad = "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d35z";
        assert_eq!(checksum(bad), Err(AddressError::InvalidHex('z')));
    }

    #[test]
    fn validates_canonical_form() {
        assert!(validate("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed").unwrap());
        assert!(!validate("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed").unwrap());
    }
}
