# People Open Standard — Compliant Software

This is the **official list** of software that complies with the
[People Open Standard](../README.md) and respects all of its principles.

Only software listed here may present itself as
**People Open Standard Compliant**.
If a project is not on this list, it has not been verified against the
standard, no matter what badge or claim it displays.

Every entry states clearly **why** the software complies, article by article,
so anyone can audit the claim against the open source code.

---

## Privon Vault

- **Repository:** https://github.com/PrivonFoundation/PrivonVault
- **By:** Privon Foundation
- **License:** AGPL-3.0
- **Platforms:** Linux, Windows, macOS, Android

Privon Vault is an all-in-one, 100% client-side encrypted vault for files,
gallery, music and documents. It complies with the People Open Standard
because:

- **Article 0 — Ethical Monetization:** free and open source, no ads, no
  tracking, no data collection. The person is never the product.
- **Article 1 — Privacy by Design:** encryption happens entirely on the
  device. File names, tags and metadata are encrypted too, not just file
  contents.
- **Article 2 — Security by Default:** four encryption layers, a master
  password of at least 30 characters, recovery codes and progressive
  lockout are built in, not optional extras.
- **Article 3 — Zero Trust:** no server is trusted with the data, because
  there is no server in the design at all.
- **Article 4 — Zero Knowledge:** the keys never leave the device. Nobody
  else can decrypt the vault, not even the foundation.
- **Article 5 — Zero Personal Data Collection:** no accounts, no personal
  data collected.
- **Article 6 — Zero Activity Logs:** no telemetry, no activity logs sent
  anywhere.
- **Article 7 — Open Source:** the full source code is public under
  AGPL-3.0 and anyone can audit it.
- **Article 8 — Least Privilege:** the app works independently of the
  operating system, fully sandboxed, asking only for what it needs.

> Honest note: Privon Vault has not yet had a professional third-party
> security audit. Compliance is self-declared and auditable through the
> open source code, exactly as the standard requires.

---

## How to be listed

1. Build software that respects every article of the
   [People Open Standard](../README.md).
2. Keep the source code open, so the claim can be audited.
3. Open a pull request adding your project to this file, explaining clearly,
   article by article, why it complies.

Software that stops respecting the standard is removed from this list.
