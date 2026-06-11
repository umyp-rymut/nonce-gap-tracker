# nonce-gap-tracker

Nonce Gap Tracker reads newline-delimited JSON transactions, filters one account, and reports missing sequential nonces. It is a std-only Rust utility for local audits of nonce logs.

Each input line must be a JSON object with an `address` string and a `nonce` non-negative integer. Nonces are expected to start at zero; gaps are printed as `gap address=<addr> expected=<n> found=<n>`.

Run it against a log:

```
cargo run -- txs.jsonl --address 0xabc
```

Parse and I/O failures exit with status 2.
