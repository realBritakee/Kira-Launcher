# Contributing

Thank you for helping. Kira is a launcher only: bugs inside a runtime go to that runtime's author (see
[CREDITS.md](CREDITS.md)).

- **Bugs and ideas**: open an issue and pick the **Bug report** or **Idea** form; the forms ask for what is
  needed (Kira version, runtime, steps, your PC from the Stats page's "Copy as text").
- **Questions**: ask in [Discussions](https://github.com/realBritakee/Kira-Launcher/discussions) or read the
  [FAQ](https://realbritakee.github.io/Kira-Launcher/#faq).
- **Security problems**: never in a public issue; see [SECURITY.md](SECURITY.md).
- **Code**: open a pull request with one change and fill in its checklist. GitHub builds and tests every pull
  request on Windows. Before you send it, run:

  ```powershell
  cargo test --release
  cargo clippy --all-targets -- -D warnings
  ```

- Keep the launcher's look: dark, one orange accent, plain sentence-case texts.
- Never add game files, other people's pictures, music or fonts without a licence that allows it.
- By sending code you agree that it is published under GPL-3.0-or-later.
