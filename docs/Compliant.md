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

Listing a new application is done with **one new `.md` file**, sent through a
**pull request**. Here is the whole process, step by step:

1. **Build your software** so it respects every article of the
   [People Open Standard](../README.md), from Article 0 to Article 8.
2. **Keep the source code open.** Compliance must be auditable by anyone.
   Closed-source software cannot be listed, because nobody can verify it.
3. **Fork this repository** on GitHub (the *Fork* button, top right).
4. **Create a new file** in the `docs/compliant/` folder, named after your
   application, with the `.md` extension. Example:
   `docs/compliant/my-application.md`
5. **Write your file** using the template below. Explain clearly, article by
   article, *why* your software complies. Be honest: if something is not
   finished yet, say so in the file.
6. **Open a pull request** from your fork to this repository.
7. **Review.** We read your file, check the claims against your open source
   code, and ask questions in the pull request if something is unclear.
8. **Listed.** When everything checks out, the pull request is merged and
   your application appears in this official list. From that moment, you may
   display the **People Open Standard Compliant** badge.

Software that stops respecting the standard is removed from this list.

### Template

Copy this into your new `.md` file and fill in every section:

```markdown
# Application Name

- **Repository:** https://github.com/you/your-application
- **By:** Your name or organization
- **License:** e.g. AGPL-3.0
- **Platforms:** e.g. Linux, Windows, macOS, Android

One short paragraph: what your application does, in plain words.

It complies with the People Open Standard because:

- **Article 0 — Ethical Monetization:** how you make money (or don't),
  without ads, tracking or selling people.
- **Article 1 — Privacy by Design:** how privacy is built into the
  architecture, not added later.
- **Article 2 — Security by Default:** what is secure out of the box,
  without the person configuring anything.
- **Article 3 — Zero Trust:** what you refuse to trust, and why.
- **Article 4 — Zero Knowledge:** who holds the keys, and who can never
  read the data.
- **Article 5 — Zero Personal Data Collection:** what personal data you
  collect. The correct answer is: none.
- **Article 6 — Zero Activity Logs:** what logs exist. The correct
  answer is: none leave the device.
- **Article 7 — Open Source:** where the full source code lives and
  under which license.
- **Article 8 — Least Privilege:** which permissions the application
  asks for, and why each one is needed.

> Honest notes: anything not finished yet, known limits, audits done
> or not done. Honesty is part of compliance.
```
