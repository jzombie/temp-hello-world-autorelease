# temp-hello-world-autorelease

Temp hello-world binary configured to release through the shared
OxDock pipeline (`generic-prepare-release` + finalize) on the
rust-oxdock branch
`383-feat-pipeline-templated-installer-scripts-installshinstallps1-generated-per-product-from-manifest-config`.

## Configuration

All of it is the `[package.metadata.release]` table in
`Cargo.toml`: `release_bins = ["hello-world"]`,
`release_installer_variant = "generic"`, and
`release_targets` listing the full generic-installer range:
`aarch64-apple-darwin` first (the
host leg, also the first leg that generates installers),
then `x86_64-apple-darwin@macos-latest` (named inline: Intel
Mac is outside the resolver's default-five runner table),
`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
`x86_64-pc-windows-msvc`, and `aarch64-pc-windows-msvc`
for the GitHub-hosted Mac, Linux, and Windows legs. The resolver derives
the installer product (`hello-world`, first bin) and both
installer bases from the single `repository` field above it:
`https://github.com/jzombie/temp-hello-world-autorelease/releases/latest/download`
and `.../releases/download`. No crates.io publishing
(`publish = false`, and `release_publish_crates_io` unset).

`.github/workflows/release.yml` is the caller workflow. It pins
the reusable prepare workflow and the finalize action to the
branch above. `release_oxfile` is omitted everywhere, so the
pipeline default Rust release file applies.

## Local proof (run by the generator of this scaffold)

The same pipeline entries were executed locally against this
directory with `PIPELINE_DIR` pointing at the local rust-oxdock
checkout (working tree, including unpushed fixes):

1. `DO_RESOLVE` produced a three-leg plan (macOS, Linux
   x86_64, Windows x86_64) plus
   `installer_variant=generic`, `installer_product=hello-world`,
   and the derived bases above. The internal contract gate
   echoed all five declared extras to `GITHUB_OUTPUT`.
2. `DO_BUILD` for the `aarch64-apple-darwin` leg built the
   binary, packed `hello-world-aarch64-apple-darwin.tar.gz`,
   and generated `install.sh`/`install.ps1` on that first leg,
   with the derived bases baked in as `LATEST_BASE`/`TAG_BASE`.
3. With `SHA256SUMS` written beside them (the sweep step's job
   in CI), the generated `install.sh` installed the binary from
   a `file://` base into `local-install-test/`, and the
   installed binary prints its hello line.

Local quirk: both checkouts live under a path containing
spaces, and the generator invocation is a shell-joined argv, so
cargo received a split `--manifest-path`. The local runs above
went through space-free symlinks under the system temp dir
(`links/oxdock-rs`, `links/temp-hello-world-autorelease`).
GitHub runner paths contain no spaces and are unaffected.

Outputs to inspect: `local-release-out/` (leg artifacts) and
`local-install-test/` (installed binary). Both are gitignored.

## Seeing a real GitHub release

Not done here, by instruction (never push). When you want it:
push the rust-oxdock branch yourself so the pin resolves, create
`jzombie/temp-hello-world-autorelease`, push this directory to
it (branches `main` and `pre-release`), create the `release`
environment, set workflow permissions to read-and-write, then
dispatch the `release` workflow from `pre-release` with
`confirm_version=0.1.0`, first with `dry_run` on.
