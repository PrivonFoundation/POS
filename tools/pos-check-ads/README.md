# pos-check-ads

A small checker for the [People Open Standard](../../README.md) —
**Article 0 — Ethical Monetization**.

It scans a codebase for advertising SDKs (AdMob, DoubleClick, AdSense, AppLovin, ironSource, Unity Ads, Vungle, Chartboost, Facebook Ads), sponsored content and paywall trackers. Affiliate links and generic 'sponsored' mentions are warnings for a human to judge. In-app purchases are not a violation and are not flagged.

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
People Open Standard — pos-check-ads
Scanned 3 files in /tmp/bad-app

Article 0 — Ethical Monetization
  [FAIL] Example finding — /tmp/bad-app/app.js:4
         evidence line from the scanned code

1 fail signal(s), 0 warning(s).
Manual review still decides. This tool only helps people look faster.
```

## Limits

It reads text, not intent. A mention in a blocklist, documentation or a comment can trigger a finding, and ads loaded under invented names will be missed. Manual review decides.

Written in Rust, no dependencies. License: AGPL-3.0.
