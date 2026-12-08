# Contributing

Thank you for helping. Kira is a launcher only: bugs inside a runtime go to that runtime's author (see
[CREDITS.md](CREDITS.md)).

- **Bugs and ideas**: open an issue with the matching form. For a bug, say which runtime, what you did and what
  you saw; a screenshot helps.
- **Code**: open a pull request with one change. Before you send it, run:

  ```powershell
  cargo test --release
  cargo clippy --all-targets -- -D warnings
  ```

- Keep the launcher's look: dark, one orange accent, plain sentence-case texts.
- Never add game files, other people's pictures, music or fonts without a licence that allows it.
- By sending code you agree that it is published under GPL-3.0-or-later.
