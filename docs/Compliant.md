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

## Compliant software

- **[Privon Vault](compliant/privon-vault.md)** — all-in-one, 100%
  client-side encrypted vault for files, gallery, music and documents.
  By Privon Foundation.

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
