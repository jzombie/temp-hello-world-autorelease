# Changelog

## [Unreleased]

- Binary output now includes a table displaying `CARGO_ENCODED_RUSTFLAGS` — the compiler flags used at compile time — so release builds can be checked for the flags they were actually built with. The value is captured by the build script and shows `(none)` when built without extra flags.
- CI now runs the test suite on every release target, each on a native-arch runner, with a smoke run of the built binary.

## [0.1.7] - 2026-12-20

- Release targets widened to the full generic-installer range: Intel Mac,
  ARM Linux, and ARM Windows legs added to the existing Mac, Linux, and
  Windows x86_64 legs.
- Test hardended OxDock installer recipes ([409-installer-download-hardening-remaining-outer-fetch-engine-and-stall-timeouts](https://github.com/jzombie/rust-oxdock/pull/413))

## [0.1.6] - 2026-12-19

- Test OxDock release pipeline at v0.55.0-alpha

## [0.1.5] - 2026-12-18

- Installer test release: no binary changes. This version exists only to exercise the installer scripts as they are currently generated and staged by the shared release pipeline.

## [0.1.4] - 2026-12-18

- Release workflow simplified to a single `generic-release.yml` reusable-workflow call: this repo only declares dispatch inputs and forwards them, with prepare and both finalize shapes owned by the shared pipeline.

## [0.1.3] - 2026-12-18

- Unix installer off-PATH guidance is now copy-pastable: separate commands for this shell and for future shells (macOS `~/.zprofile`, Linux `~/.bashrc`).
- Fixed the Unix installer aborting after a successful install when `HOME` is unset and the destination is off PATH.

## [0.1.2] - 2026-12-18

- PowerShell installer no longer hangs silently on Windows PowerShell 5.1: it now forces TLS 1.2 and times out stalled downloads after 60 seconds instead of waiting indefinitely.

## [0.1.1] - 2026-12-18

- Linux x86_64 and Windows x86_64 release targets in addition to macOS.

## [0.1.0] - 2026-12-18

- First temp release: hello-world binary plus generated installers.
