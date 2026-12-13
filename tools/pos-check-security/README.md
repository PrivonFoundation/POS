# pos-check-security

A small checker for the [People Open Standard](../../README.md) —
**Article 2 — Security by Default**.

It scans a codebase for hardcoded secret patterns (api_key =, secret =, password =, private keys, AWS secrets — FAIL); weak crypto (MD5, SHA1), Math.random, disabled TLS verification (verify=false, rejectUnauthorized: false), dangerously* APIs and eval( (WARN).

Findings are printed with file, line and evidence. Exit code `1` when fail
signals are found, `0` otherwise, `2` on a bad path or an incomplete
scan, so it can run in CI or in a pull request check.

**The review stays manual.** This tool only helps people find faster whether
the article is respected or not. The decision is always human.

## Usage

```sh
cargo run --release -- path/to/codebase
```

## Example output

```
People Open Standard — pos-check-security
Scanned 3 files in /tmp/bad-app

Article 2 — Security by Default
  [FAIL] Example finding — /tmp/bad-app/app.js:4
         evidence line from the scanned code

1 fail signal(s), 0 warning(s).
Manual review still decides. This tool only helps people look faster.
```

## Limits

Pattern matching cannot tell a real secret from a placeholder, a test fixture or documentation. MD5/SHA1 may be used for non-security checksums. Every finding needs a human to look at context.

Written in Rust, no dependencies. License: AGPL-3.0.

Evidence lines never print secret values: assignment values on
secret-looking lines and in environment files are redacted (`key=***`).
