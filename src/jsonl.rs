use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonceRecord {
    pub address: String,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    MissingAddress,
    MissingNonce,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingAddress => write!(f, "missing address field"),
            ParseError::MissingNonce => write!(f, "missing nonce field"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_record(line: &str) -> Result<NonceRecord, ParseError> {
    let address = string_field(line, "address").ok_or(ParseError::MissingAddress)?;
    let nonce = u64_field(line, "nonce").ok_or(ParseError::MissingNonce)?;
    Ok(NonceRecord { address, nonce })
}

fn raw_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let pattern = format!(r#""{}""#, key);
    let start = line.find(&pattern)? + pattern.len();
    let rest = line[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    Some(rest)
}

fn string_field(line: &str, key: &str) -> Option<String> {
    let rest = raw_value(line, key)?;
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn u64_field(line: &str, key: &str) -> Option<u64> {
    let rest = raw_value(line, key)?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ordered_fields() {
        let record = parse_record(r#"{"address":"0xabc","nonce":7}"#).unwrap();
        assert_eq!(record.address, "0xabc");
        assert_eq!(record.nonce, 7);
    }

    #[test]
    fn parses_reordered_fields_with_spacing() {
        let record = parse_record(r#"{ "nonce" : 12, "address" : "0xdef" }"#).unwrap();
        assert_eq!(record.address, "0xdef");
        assert_eq!(record.nonce, 12);
    }

    #[test]
    fn rejects_missing_nonce() {
        let err = parse_record(r#"{"address":"0xabc"}"#).unwrap_err();
        assert_eq!(err, ParseError::MissingNonce);
    }

    #[test]
    fn rejects_negative_nonce() {
        let err = parse_record(r#"{"address":"0xabc","nonce":-1}"#).unwrap_err();
        assert_eq!(err, ParseError::MissingNonce);
    }
}
