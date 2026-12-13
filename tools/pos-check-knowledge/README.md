# pos-check-knowledge

A small checker for the [People Open Standard](../../README.md) —
**Article 4 — Zero Knowledge**.

It scans a codebase for claims that keys live on the provider's servers ('we store your keys', 'keys are stored on our servers' — FAIL); server-side encryption, password recovery/reset flows that imply the server can read or restore data (WARN).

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
People Open Standard — pos-check-knowledge
Scanned 3 files in /tmp/bad-app

Article 4 — Zero Knowledge
  [FAIL] Example finding — /tmp/bad-app/app.js:4
         evidence line from the scanned code

1 fail signal(s), 0 warning(s).
Manual review still decides. This tool only helps people look faster.
```

## Limits

Zero knowledge is an architectural property; text search can only catch explicit claims and recovery-flow wording. A recovery-code flow where only the person holds the code is compliant and may still warn. Absence of findings does not prove zero knowledge — a human must review the design.

Written in Rust, no dependencies. License: AGPL-3.0.
