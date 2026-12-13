# pos-check-opensource

Article 7 checker for the [People Open Standard](../../README.md):
**Open Source**.

It verifies that a codebase is really open source:

- **FAIL** — no `LICENSE`, `LICENCE` or `COPYING` file at the repository root
- **WARN** — license file exists but names no recognizable open-source
  license (AGPL, LGPL, GPL, Apache, MIT, BSD, MPL, EUPL, Unlicense, ISC)
- **WARN** — `Cargo.toml`, `package.json` or `pyproject.toml` declares no
  license field
- **FAIL** — proprietary markers in text files: "all rights reserved",
  "proprietary and confidential", "do not distribute"

When a license is recognized, the tool prints which one it detected.

**The review stays manual.** This tool only helps people find faster
whether the article is respected or not. The decision is always human.

## Usage

```sh
cargo run --release -- path/to/codebase
```

Example output:

```
People Open Standard — pos-check-opensource
Scanned 3 files in /tmp/bad-repo

Article 7 — Open Source
  [FAIL] No license file — /tmp/bad-repo
         no LICENSE, LICENCE or COPYING file at the repository root
  [WARN] No license field in manifest — /tmp/bad-repo/Cargo.toml
         Cargo.toml declares no license
  [FAIL] Proprietary marker — /tmp/bad-repo/src/main.rs:1
         // Copyright 2026 Example Corp. All rights reserved.

2 fail signal(s), 1 warning(s).
Manual review still decides. This tool only helps people look faster.
```

Exit code `1` when fail signals are found, `0` otherwise, `2` on a bad
path or an incomplete scan, so it can run in CI or in a pull request check.

Written in Rust, no dependencies. License: AGPL-3.0.

Evidence lines from environment files never print values: they are
redacted (`key=***`).
