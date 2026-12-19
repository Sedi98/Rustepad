# Contributing to Rustepad

Thanks for your interest! Bug reports, ideas and pull requests are all welcome.

## Before you start

- Check the [existing issues](https://github.com/Sedi98/Rustepad/issues) to avoid duplicates.
- For anything bigger than a small fix, open an issue first so we can agree on the approach.
- By contributing you agree that your work is released under the [MIT License](LICENSE).
- Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Setup

Rustepad needs the **nightly** Rust toolchain (pinned in `rust-toolchain.toml`; `rustup` installs it
automatically). The first build takes a few minutes.

```sh
git clone https://github.com/Sedi98/Rustepad.git
cd Rustepad
cargo run --release [-- path/to/file.txt]
```

## Checks every PR must pass

```sh
cargo fmt --check
cargo clippy --all-targets
cargo test            # headless, uses gpui-kit's `test-support`
```

## Guidelines

- **Cross-platform always.** Ctrl on Windows/Linux, Cmd on macOS. Use portable crates only; no
  registry or Win32-only APIs.
- **Keep logic testable.** Non-visual logic (`encoding`, `line_ending`, `document`, `goto`, ...) must
  not depend on GPUI types, and should come with unit tests.
- **Big files:** never set large text in one go; go through `chunked_load` / `RustepadView::reflow`.
- **Dirtiness** is a revision counter; anything that changes it must call `sync_title`.
- Read [`tasks/lessons.md`](tasks/lessons.md) before touching the editor, dialogs or loading code.
- Add a line to [`CHANGELOG.md`](CHANGELOG.md) under `Unreleased` for user-visible changes.

## Pull requests

1. Fork and create a topic branch from `main`.
2. Keep the change focused; one concern per PR.
3. Add or update tests; update `README.md` if behaviour changes.
4. Make sure the three checks above pass, then open the PR and fill in the template.

## Reporting bugs

Use the bug report form. Include your OS, the Rustepad version, and steps to reproduce. For security
problems, see [SECURITY.md](SECURITY.md) instead.
