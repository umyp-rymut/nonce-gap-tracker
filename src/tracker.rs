use crate::jsonl::NonceRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub address: String,
    pub expected: u64,
    pub found: u64,
}

#[derive(Debug, Default)]
pub struct NonceTracker {
    next: std::collections::HashMap<String, u64>,
    gaps: Vec<Gap>,
    observed: usize,
    stale: usize,
}

impl NonceTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&mut self, record: &NonceRecord) {
        self.observed += 1;
        let expected = self.next.get(&record.address).copied().unwrap_or(0);
        if record.nonce < expected {
            self.stale += 1;
            return;
        }
        if record.nonce > expected {
            self.gaps.push(Gap {
                address: record.address.clone(),
                expected,
                found: record.nonce,
            });
        }
        self.next
            .insert(record.address.clone(), record.nonce.saturating_add(1));
    }

    pub fn gaps(&self) -> &[Gap] {
        &self.gaps
    }

    pub fn observed(&self) -> usize {
        self.observed
    }

    pub fn stale(&self) -> usize {
        self.stale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(address: &str, nonce: u64) -> NonceRecord {
        NonceRecord {
            address: address.to_string(),
            nonce,
        }
    }

    #[test]
    fn first_nonce_above_zero_is_a_gap() {
        let mut tracker = NonceTracker::new();
        tracker.observe(&record("0xabc", 3));
        assert_eq!(
            tracker.gaps(),
            &[Gap {
                address: "0xabc".to_string(),
                expected: 0,
                found: 3,
            }]
        );
    }

    #[test]
    fn sequential_nonces_have_no_gaps() {
        let mut tracker = NonceTracker::new();
        for nonce in 0..3 {
            tracker.observe(&record("0xabc", nonce));
        }
        assert!(tracker.gaps().is_empty());
    }

    #[test]
    fn detects_a_middle_gap() {
        let mut tracker = NonceTracker::new();
        tracker.observe(&record("0xabc", 0));
        tracker.observe(&record("0xabc", 1));
        tracker.observe(&record("0xabc", 4));
        assert_eq!(tracker.gaps().len(), 1);
        assert_eq!(tracker.gaps()[0].expected, 2);
        assert_eq!(tracker.gaps()[0].found, 4);
    }

    #[test]
    fn ignores_stale_nonce() {
        let mut tracker = NonceTracker::new();
        tracker.observe(&record("0xabc", 5));
        tracker.observe(&record("0xabc", 3));
        tracker.observe(&record("0xabc", 6));
        assert_eq!(tracker.gaps().len(), 1);
        assert_eq!(tracker.stale(), 1);
    }
}
