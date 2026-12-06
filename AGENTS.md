# Agent instructions

- Keep spreadsheet transformations independent of MySQL where practical and
  cover them with unit tests.
- Quote all dynamically supplied MySQL identifiers; use query parameters for
  values.
- Never log or commit credentials. `.env` is local-only; keep `.env.example`
  limited to placeholders.
- Run `cargo fmt --check`, `cargo test`, and `cargo clippy --all-targets -- -D
  warnings` for Rust changes.
