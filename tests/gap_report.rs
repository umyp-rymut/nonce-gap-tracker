#[path = "../src/jsonl.rs"]
mod jsonl;
#[path = "../src/tracker.rs"]
mod tracker;

use jsonl::parse_record;
use tracker::NonceTracker;

#[test]
fn reports_gap_from_jsonl_lines() {
    let mut tracker = NonceTracker::new();
    for line in [
        r#"{"address":"0xabc","nonce":0}"#,
        r#"{"address":"0xabc","nonce":1}"#,
        r#"{"address":"0xabc","nonce":4}"#,
    ] {
        tracker.observe(&parse_record(line).unwrap());
    }

    let gaps = tracker.gaps();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].expected, 2);
    assert_eq!(gaps[0].found, 4);
}

#[test]
fn ignores_other_addresses_when_filtered_by_caller() {
    let mut tracker = NonceTracker::new();
    for line in [
        r#"{"address":"0xabc","nonce":0}"#,
        r#"{"address":"0xdef","nonce":9}"#,
        r#"{"address":"0xabc","nonce":2}"#,
    ] {
        let record = parse_record(line).unwrap();
        if record.address.eq_ignore_ascii_case("0xabc") {
            tracker.observe(&record);
        }
    }

    assert_eq!(tracker.gaps().len(), 1);
}
