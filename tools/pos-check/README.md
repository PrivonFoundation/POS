# pos-check

A small checker for the [People Open Standard](../../README.md).

It scans a codebase for tracking SDKs, advertising SDKs, telemetry,
fingerprinting and other signals that break the standard's articles, and
prints a report, article by article, with file, line and evidence.

**The review stays manual.** This tool only helps people find faster
whether the articles are respected or not. The decision is always human.

## Usage

```sh
cargo run --release -- path/to/codebase
```

Example output:

```
People Open Standard — pos-check
Scanned 2 files in /tmp/bad-app

Article 5 — Zero Personal Data Collection
  [FAIL] Analytics / tracking SDK — /tmp/bad-app/index.html:1
         <script src="https://www.googletagmanager.com/gtag/js"></script>
Article 6 — Zero Activity Logs
  [WARN] Crash / error telemetry — /tmp/bad-app/package.json:1
         {"dependencies":{"@sentry/browser":"^8"}}

1 fail signal(s), 1 warning(s).
Manual review still decides. This tool only helps people look faster.
```

Exit code `1` when fail signals are found, `0` otherwise, `2` on a bad
path or an incomplete scan, so it can run in CI or in a pull request check.

## What it looks for

- **Article 0** — advertising SDKs (AdMob, DoubleClick, AppLovin, ...)
- **Article 3** — third-party account / identity SDKs (Auth0, Firebase Auth, ...)
- **Article 5** — analytics and tracking SDKs (Google Analytics, Mixpanel,
  Amplitude, Hotjar, ...), social tracking pixels, fingerprinting
- **Article 6** — crash / error telemetry (Sentry, Crashlytics, ...),
  telemetry endpoints

Written in Rust, no dependencies. License: AGPL-3.0.
