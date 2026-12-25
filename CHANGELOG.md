# Changelog

## [0.1.13] - 2026-12-24

- Test usage example

## [0.1.12] - 2026-12-24

- Test reverted install retry loop

## [0.1.11] - 2026-12-24

- Test OxDock pipeline [pre-release](https://github.com/jzombie/rust-oxdock/tree/pre-release)

## [0.1.10] - 2026-12-23

- Test shell script installer paths in release notes ([433-add-shell-script-installer-paths-to-release-notes](https://github.com/jzombie/rust-oxdock/pull/434))

## [0.1.9] - 2026-12-21

- Test OxDock release pipeline at v0.55.1-alpha

## [0.1.8] - 2026-12-21

- The program now prints a one-row table named `CARGO_ENCODED_RUSTFLAGS` showing the extra build flags used, or `(none)` if there were none.
- CI now runs the tests on every platform.
- Test Windows static-CRT build pipeline ([412-release-pipeline-env-rustflags-inside-if-in-cargo_build-is-block-scoped-away-windows-binaries-ship-dynamic-msvc-crt]https://github.com/jzombie/rust-oxdock/pull/416)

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
