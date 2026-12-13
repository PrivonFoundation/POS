# pos-check-logs

A small checker for the [People Open Standard](../../README.md) —
**Article 6 — Zero Activity Logs**.

It scans a codebase for crash/error telemetry (Sentry, Crashlytics, Bugsnag, Rollbar, LogRocket, Datadog, New Relic), telemetry endpoints, usage stats, activity/audit logs and IP-address logging (WARN); keyloggers and session-recording SDKs (FullStory, Hotjar — FAIL).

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
People Open Standard — pos-check-logs
Scanned 3 files in /tmp/bad-app

Article 6 — Zero Activity Logs
  [FAIL] Example finding — /tmp/bad-app/app.js:4
         evidence line from the scanned code

1 fail signal(s), 0 warning(s).
Manual review still decides. This tool only helps people look faster.
```

## Limits

Local-only logs that never leave the device can be compliant and will still warn; a human must check where log data goes. SDK names in blocklists or docs will trigger findings. Manual review decides.

Written in Rust, no dependencies. License: AGPL-3.0.
