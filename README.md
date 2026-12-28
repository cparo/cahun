# Cahun

An old-school photo editor.

## Important Documentation

* [Instructions for Agents](CLAUDE.md)
* [Product Brief](docs/product/README.md)
* [Architectural Overview](docs/architecture/README.md)
* [Architectural Decision Records](docs/adrs/README.md)
* [Safety and Quality Checks](docs/architecture/checks.md)
* [Release Notes](docs/releases/)
* [User Guide](docs/user/README.md)
* [Glossary](GLOSSARY.md)

## Contributing

Cahun is worked on by a developer and Claude Code together. Before your first change:

1. Do the one-time setup below.
2. Read the [Product Brief](docs/product/README.md) for what Cahun is and is not, and the
   [Glossary](GLOSSARY.md) for the words the project uses.
3. Read [CLAUDE.md](CLAUDE.md). Its rules on code, dependencies and documentation apply to people too.

Changes reach `main` through a pull request that passes every check. Report a security hole privately,
from the repository's **Security** tab on GitHub, not in a public issue.

## Building and Running

One-time setup per clone:

1. Install Rust with [rustup](https://rustup.rs). The pinned toolchain in `rust-toolchain.toml`
   installs itself on first build. If `cargo` is not found, run `. ~/.cargo/env`.
2. Install the git hooks: `cargo xtask install-hooks`. Every commit then runs
   `cargo xtask precommit`.
3. Make sure `python3` is available. It runs the Claude Code commit guard in `.claude/hooks/`.
4. Optional, matching CI: `cargo install cargo-deny --locked`, then `cargo deny check`.

Then `cargo build` and `cargo test`. CLAUDE.md lists the other commands.

Run Cahun from source with `cargo run -p cahun`. `cargo xtask dist --zip` makes a release build for this
system, as a folder and a zip under `target/dist/`. Releases are for macOS on Apple silicon.
