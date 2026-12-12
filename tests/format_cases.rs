#[path = "../src/jsonl.rs"]
mod jsonl;

use jsonl::{parse_record, ParseError};

#[test]
fn rejects_missing_address() {
    let err = parse_record(r#"{"nonce":1}"#).unwrap_err();
    assert_eq!(err, ParseError::MissingAddress);
}

#[test]
fn accepts_spacing_around_colon() {
    let record = parse_record(r#"{ "address" : "0xabc" , "nonce" : 0 }"#).unwrap();
    assert_eq!(record.address, "0xabc");
    assert_eq!(record.nonce, 0);
}

#[test]
fn rejects_non_numeric_nonce() {
    let err = parse_record(r#"{"address":"0xabc","nonce":"1"}"#).unwrap_err();
    assert_eq!(err, ParseError::MissingNonce);
}
