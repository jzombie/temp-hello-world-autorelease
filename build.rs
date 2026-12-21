fn main() {
    // Cargo sets CARGO_ENCODED_RUSTFLAGS in this process's environment:
    // the effective rustflags (from RUSTFLAGS and/or config), joined
    // by U+001F; empty if none.
    let encoded = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();

    // Newlines would break Cargo's one-directive-per-line protocol.
    let encoded: String = encoded
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();

    // Cargo does not set CARGO_ENCODED_RUSTFLAGS for rustc, so relay
    // the value to the compiler as EMBEDDED_RUSTFLAGS.
    println!("cargo:rustc-env=EMBEDDED_RUSTFLAGS={encoded}");

    // Re-run this script if the flags Cargo computed change between
    // builds. Watching this one variable covers every input
    // (RUSTFLAGS, shell-set CARGO_ENCODED_RUSTFLAGS, config), because
    // Cargo folds all of them into the value read above.
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
}
