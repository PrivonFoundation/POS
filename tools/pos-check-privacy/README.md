# pos-check-privacy

A small checker for the [People Open Standard](../../README.md) —
**Article 1 — Privacy by Design**.

It scans a codebase for plaintext password storage patterns (FAIL); browser storage APIs — localStorage, sessionStorage, document.cookie, IndexedDB (WARN, storage needs a human look); and insecure http:// URLs (WARN, excluding localhost, 127.0.0.1, example.* and XML schema namespaces like w3.org).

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
People Open Standard — pos-check-privacy
Scanned 3 files in /tmp/bad-app

Article 1 — Privacy by Design
  [FAIL] Example finding — /tmp/bad-app/app.js:4
         evidence line from the scanned code

1 fail signal(s), 0 warning(s).
Manual review still decides. This tool only helps people look faster.
```

## Limits

Storage is not automatically a violation — encrypted local storage is exactly what privacy-first apps should do; a human must check what is stored and how. http:// in comments, tests or documentation will warn. It cannot tell whether stored data is encrypted.

Written in Rust, no dependencies. License: AGPL-3.0.
