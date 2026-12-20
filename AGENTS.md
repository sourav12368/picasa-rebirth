# Contributor and agent guide

Picasa Rebirth is a Rust + GPUI photo viewer and editor for Windows, macOS and Linux.
Design and architecture notes live in [`docs/development/`](docs/development/): start with
[`BRIEF.md`](docs/development/BRIEF.md) and [`ARCHITECTURE.md`](docs/development/ARCHITECTURE.md).

## Build

- **Windows**: install the MSVC build tools and the Windows SDK, then build from PowerShell with the MSVC
  environment loaded (`cargo build --release`). Do not run cargo from Git Bash: Git's `link.exe` shadows the
  MSVC linker and linking fails.
- **macOS**: Xcode command line tools, then `cargo build --release`.
- **Linux**: install the apt packages listed in `.github/workflows/build-all.yml`, then `cargo build --release`.
- Run the tests with `cargo test`.
- A clean release build takes about 10 minutes (LTO).

## Rules

- Never copy Google's Picasa logo or any other Google artwork. The logo is original.
- Keep `--reset-config` and `--screenshot <file>` working.
- Do not commit build output (`target/`, `dist/`) or local test evidence (`checks/`).
- Keep changes small and focused; prefer deleting code over adding it.
