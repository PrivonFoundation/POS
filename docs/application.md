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
- **Article 6 — Zero Activity Logs:** confirm that no activity logs,
  IP address logs or session-time logs are retained, on the device or
  anywhere else. Keeping them locally is not acceptable: the correct
  answer is that such logs do not exist.
- **Article 7 — Open Source:** where the full source code lives and
  under which license.
- **Article 8 — Least Privilege:** which permissions the application
  asks for, and why each one is needed.

> Honest notes: anything not finished yet, known limits, audits done
> or not done. Honesty is part of compliance.

---

## How to apply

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
5. **Write your file** by copying this application template. Explain
   clearly, article by article, *why* your software complies. Be honest:
   if something is not finished yet, say so in the file.
6. **Open a pull request** from your fork to this repository. In the same
   pull request, add your one-line entry to the official list in
   `docs/Compliant.md`, linking to your new file.
7. **Review.** We read your file, check the claims against your open source
   code, and ask questions in the pull request if something is unclear.
   The review is manual, by people. Artificial intelligence may be used to
   help find faster whether the articles are respected or not, but the
   decision is always human.
8. **Listed.** When everything checks out, the pull request is merged,
   including your entry in `docs/Compliant.md`, which the reviewers check
   before merging. Only once that entry is merged into the official list
   may you display the **People Open Standard Compliant** badge. No entry
   in the list, no badge.
