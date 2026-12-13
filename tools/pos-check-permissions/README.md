# pos-check-permissions

Article 8 checker for the [People Open Standard](../../README.md):
**Least Privilege**.

It scans manifests and config files — `AndroidManifest.xml`, `*.plist`,
`*.entitlements`, Tauri config, `package.json` and other XML/JSON/TOML
config — for sensitive permissions:

microphone, fine/coarse location, contacts, camera, SMS, phone calls,
call log, body sensors, activity recognition, external storage,
all-files storage access, draw-over-other-apps, see-all-installed-apps,
accessibility service, photo library, Bluetooth, notifications.

Every sensitive permission found is a **WARN**: it is not automatically
wrong, but a human must justify why the application needs it. A flashlight
does not need your contacts.

**The review stays manual.** This tool only helps people find faster
whether the article is respected or not. The decision is always human.

## Usage

```sh
cargo run --release -- path/to/codebase
```

Example output:

```
People Open Standard — pos-check-permissions
Scanned 1 manifest/config files in /tmp/bad-app

Article 8 — Least Privilege
  [WARN] Microphone — /tmp/bad-app/AndroidManifest.xml:3
         <uses-permission android:name="android.permission.RECORD_AUDIO"/>
  [WARN] Fine location — /tmp/bad-app/AndroidManifest.xml:4
         <uses-permission android:name="android.permission.ACCESS_FINE_LOCATION"/>
  [WARN] Contacts — /tmp/bad-app/AndroidManifest.xml:5
         <uses-permission android:name="android.permission.READ_CONTACTS"/>

3 sensitive permission(s) need human justification.
0 fail signal(s), 3 warning(s).
Manual review still decides. This tool only helps people look faster.
```

Exit code `0` for warnings only (a human decides), `2` on a bad path
or an incomplete scan.

Written in Rust, no dependencies. License: AGPL-3.0.
