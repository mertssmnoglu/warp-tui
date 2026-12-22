# Changelog

All notable changes to warp-tui are documented here.

## [1.1.1] - 2026-12-23

### Added

- Release builds show their version next to the repository address.

## [1.1.0] - 2026-12-22

### Added

- The crate is published on [crates.io](https://crates.io/crates/warp-tui). It can be installed with `cargo install warp-tui`.
- Help screen, opened and closed with `H` (or `Esc`). It describes the `P` (pause) and `D` (force disconnect) keys and shows the installed `warp-cli` version.

### Changed

- `D` disconnects WARP and disconnects it again whenever it reconnects, until `C` (connect) or `P` (pause) is pressed. Pressing `D` a second time has no extra effect. The "Force disconnect" message and the "Force disconnect" line in the Connection panel were removed. The behavior is described in the help screen.
- Status is polled separately from the other details. The status updates every 1 second (every 250 ms while `D` is active), and the other details (mode, organization, network) update every 3 seconds.
- After `C`, `P`, `D` or `R` is pressed, the screen is redrawn before the status is refreshed.
- Updated ratatui to 0.30 and other dependencies.
- Updated the key list and the technical stack in the README.

### Fixed

- CPU architecture detection in the install script.

## [1.0.0] - 2026-09-17

### Added

- Windows support and setup.
- Zero Trust authentication.
- Dashboard view.
- Install scripts for Linux, macOS and Windows.
- Release binaries for Linux, macOS and Windows (x86_64 and arm64).

### Changed

- License changed to AGPL-3.0-only.
- Updated dependencies: `serde_json`, `tokio`, `bytes`, `slab` and `tracing-subscriber`.

[1.1.1]: https://github.com/mertssmnoglu/warp-tui/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/mertssmnoglu/warp-tui/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/mertssmnoglu/warp-tui/releases/tag/v1.0.0
