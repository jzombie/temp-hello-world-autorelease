# temp-hello-world-autorelease

Throwaway test fixture for the shared [OxDock](https://github.com/jzombie/rust-oxdock)
release pipeline, as applied to a generic [Rust](https://www.rust-lang.org/) project. The binary itself does
nothing beyond printing its package name and version and a table of the
compiler flags it was compiled with; the point of this repo is
exercising the pipeline end to end (resolve, build matrix, generated
installers, checksums, and release publication), so pipeline changes can be
validated against a minimal consumer before they are trusted downstream.

This is not a product or a library. There is no application logic to maintain
here, and nothing is published to crates.io.

## Caller workflow

`.github/workflows/release.yml` contains no release logic. It declares the
dispatch inputs, grants `contents: write`, and forwards everything to the
pipeline's reusable workflow at the ref pinned in its `uses:` line. Updating
the pipeline means updating that pin (and this file's inputs if the pipeline's
interface changes). Nothing here needs to change. See the workflow file itself
for the current inputs.

Add `secrets: inherit` to the job only when publishing somewhere that needs
credentials. It is not needed here.

## How a release flows

1. **Resolve**: the pipeline reads the project manifest, derives the
   installer product and download bases, and turns the declared targets into
   a leg plan (target + runner per leg).
2. **Build**: each leg builds the declared binaries for its target and packs
   a per-bin, per-target archive.
3. **Installers and checksums**: the first leg generates `install.sh` and
   `install.ps1` from the generic templates with the derived bases baked in;
   a sweep writes `SHA256SUMS` beside the artifacts.
4. **Finalize**: the pipeline creates the tag and GitHub release and uploads
   the archives, installers, and checksums. A dry run performs steps 1 to 3 but
   stops before any of this.

## Cutting a release

Prerequisites, generally: the pinned pipeline ref must be reachable from this
repo's host, workflow permissions must allow `contents: write`, and any
release environment the repo or pipeline requires must exist.

1. Bump the version and add a `CHANGELOG.md` entry. This repo is a fixture,
   so the changes being tested are usually the workflow pin and target list
   rather than the binary.
2. Dispatch the release workflow with the version to release set to exactly
   the bumped version, and dry run on. Inspect the resolved leg plan, the
   derived installer product/bases, and the built artifacts.
3. Re-dispatch with dry run off to publish. Download the generated
   `install.sh` / `install.ps1` from the release and smoke-test them against
   the artifacts before trusting the installer changes.

## Local development

```sh
cargo run --release   # prints: hello from <package-name> v<version>, then a
                      # table whose CARGO_ENCODED_RUSTFLAGS row shows the
                      # compiler flags used at compile time (`(none)` if none)
cargo build --release
```

Tests run in GitHub Actions (`.github/workflows/test.yml`) on a
native runner for every release target, so each platform executes
them natively rather than cross-compiling them unchecked.

Working on the pipeline itself is out of scope for this repo. Take changes
there and validate them here by moving the pin in the caller workflow and
running the dry-run flow above.
