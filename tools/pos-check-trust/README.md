# pos-check-trust

A small checker for the [People Open Standard](../../README.md) —
**Article 3 — Zero Trust**.

It scans a codebase for third-party account/identity SDKs and social login (Firebase Auth, Auth0, Okta, Cognito, Supabase, Clerk, Sign in with Google/Apple, Facebook Login, OAuth providers — WARN, a human judges the trust placed in them); and trust-all patterns (trust all, accept all certificates, InsecureSkipVerify, verify=False — FAIL).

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
People Open Standard — pos-check-trust
Scanned 3 files in /tmp/bad-app

Article 3 — Zero Trust
  [FAIL] Example finding — /tmp/bad-app/app.js:4
         evidence line from the scanned code

1 fail signal(s), 0 warning(s).
Manual review still decides. This tool only helps people look faster.
```

## Limits

Using an identity provider is a design choice a reviewer must weigh, not an automatic violation. OAuth may appear in legitimate, user-chosen flows. Trust-all strings can appear in tests. Manual review decides.

Written in Rust, no dependencies. License: AGPL-3.0.
