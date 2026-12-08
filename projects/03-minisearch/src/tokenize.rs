//! Splitting text into searchable terms.
//!
//! A term is a run of ASCII letters, digits or underscores, lowercased.
//! Keeping underscores means code identifiers like `read_to_string` stay whole.
//! Non-ASCII text is treated as a separator; making this Unicode-aware is a
//! good exercise (and the Python twin would need the exact same rules).

const STOP_WORDS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "by", "for", "from", "if", "in", "is", "it", "of", "on", "or",
    "that", "the", "this", "to", "was", "with",
];

const MAX_TERM_LEN: usize = 40;

fn is_term_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Yields the terms in `text`, in order, as lowercase owned strings.
pub fn terms(text: &str) -> impl Iterator<Item = String> + '_ {
    text.as_bytes()
        .split(|&b| !is_term_byte(b))
        .filter(|w| (2..=MAX_TERM_LEN).contains(&w.len()))
        .map(|w| {
            // Safe to build a String byte by byte: every byte here is ASCII.
            w.iter().map(|b| char::from(b.to_ascii_lowercase())).collect::<String>()
        })
        .filter(|w| !STOP_WORDS.contains(&w.as_str()))
}

/// Query terms with duplicates removed, first occurrence wins.
pub fn query_terms(query: &str) -> Vec<String> {
    let mut seen = Vec::new();
    for t in terms(query) {
        if !seen.contains(&t) {
            seen.push(t);
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_lowercases_and_drops_stop_words() {
        let got: Vec<String> = terms("The Borrow-Checker is FRIENDLY, honestly!").collect();
        assert_eq!(got, ["borrow", "checker", "friendly", "honestly"]);
    }

    #[test]
    fn keeps_identifiers_whole_and_drops_single_chars() {
        let got: Vec<String> = terms("fn read_to_string(x: &str) -> io::Result<String>").collect();
        assert_eq!(got, ["fn", "read_to_string", "str", "io", "result", "string"]);
    }

    #[test]
    fn non_ascii_is_a_separator() {
        let got: Vec<String> = terms("café naïve résumé").collect();
        assert_eq!(got, ["caf", "na", "ve", "sum"]);
    }

    #[test]
    fn query_terms_are_deduplicated() {
        assert_eq!(query_terms("rust Rust RUST safety"), ["rust", "safety"]);
    }
}
