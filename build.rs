fn main() {
    // Cargo synthesizes `CARGO_ENCODED_RUSTFLAGS` (flags joined by U+001F)
    // for build scripts, reflecting `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`,
    // and config-file rustflags alike, but does not set it when invoking
    // rustc. Re-export it via `rustc-env` so the binary embeds the flags
    // it was actually compiled with, readable via
    // `option_env!("CARGO_ENCODED_RUSTFLAGS")` in `src/main.rs`.
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    println!("cargo:rerun-if-env-changed=RUSTFLAGS");
    let encoded = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    // `rustc-env` output is line-based, so keep any newline that happens
    // to be inside a flag from corrupting the build script protocol.
    let encoded: String = encoded
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    println!("cargo:rustc-env=CARGO_ENCODED_RUSTFLAGS={encoded}");
}
