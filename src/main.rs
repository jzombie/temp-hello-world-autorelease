fn main() {
    println!(
        "hello from {} v{}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
    println!();
    // Set for this crate by `build.rs` (see there for why the build script
    // bridge is needed); empty when compiled without extra compiler flags.
    let encoded_rustflags = option_env!("CARGO_ENCODED_RUSTFLAGS").unwrap_or("");
    let rustflags = decode_rustflags(encoded_rustflags);
    print!(
        "{}",
        render_table(&[("CARGO_ENCODED_RUSTFLAGS", rustflags.as_str())])
    );
}

/// Decode a `CARGO_ENCODED_RUSTFLAGS` value into a display string.
///
/// Cargo encodes the flags passed to rustc as a single string with the
/// flags joined by U+001F (unit separator), e.g. `-C<US>debuginfo=2`.
/// Joining the decoded flags with spaces reproduces the equivalent
/// `RUSTFLAGS` value. An empty encoding (no flags) displays as `(none)`.
fn decode_rustflags(encoded: &str) -> String {
    let flags: Vec<&str> = encoded
        .split('\u{1f}')
        .filter(|flag| !flag.is_empty())
        .collect();
    if flags.is_empty() {
        "(none)".to_string()
    } else {
        flags.join(" ")
    }
}

/// Render `(key, value)` rows as a two-column ASCII table with `Variable` /
/// `Value` headers, sizing each column to its widest cell.
fn render_table(rows: &[(&str, &str)]) -> String {
    fn pad_to_width(cell: &str, width: usize) -> String {
        let mut padded = cell.to_string();
        padded.push_str(&" ".repeat(width - cell.chars().count()));
        padded
    }

    let header = ("Variable", "Value");
    let key_width = rows
        .iter()
        .map(|(key, _)| key.chars().count())
        .max()
        .unwrap_or(0)
        .max(header.0.chars().count());
    let value_width = rows
        .iter()
        .map(|(_, value)| value.chars().count())
        .max()
        .unwrap_or(0)
        .max(header.1.chars().count());
    let border = format!(
        "+{}+{}+\n",
        "-".repeat(key_width + 2),
        "-".repeat(value_width + 2)
    );

    let mut table = String::new();
    table.push_str(&border);
    table.push_str(&format!(
        "| {} | {} |\n",
        pad_to_width(header.0, key_width),
        pad_to_width(header.1, value_width)
    ));
    table.push_str(&border);
    for (key, value) in rows {
        table.push_str(&format!(
            "| {} | {} |\n",
            pad_to_width(key, key_width),
            pad_to_width(value, value_width)
        ));
    }
    table.push_str(&border);
    table
}

#[cfg(test)]
mod tests {
    use super::{decode_rustflags, render_table};

    #[test]
    fn decode_empty_encoding_is_none() {
        assert_eq!(decode_rustflags(""), "(none)");
        assert_eq!(decode_rustflags("\u{1f}"), "(none)");
    }

    #[test]
    fn decode_joins_flags_with_spaces() {
        assert_eq!(
            decode_rustflags("-C\u{1f}debuginfo=2\u{1f}-C\u{1f}target-feature=+crt-static"),
            "-C debuginfo=2 -C target-feature=+crt-static"
        );
    }

    #[test]
    fn table_has_aligned_columns() {
        let table = render_table(&[("CARGO_ENCODED_RUSTFLAGS", "-C debuginfo=2")]);
        assert!(table.contains("| Variable"));
        assert!(table.contains("| CARGO_ENCODED_RUSTFLAGS"));
        assert!(table.contains("-C debuginfo=2"));
        let widths: Vec<usize> = table.lines().map(|line| line.chars().count()).collect();
        assert!(widths.iter().all(|width| *width == widths[0]));
    }
}
