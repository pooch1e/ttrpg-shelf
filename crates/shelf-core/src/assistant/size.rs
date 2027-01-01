//! Size — guesses how many tokens a provider will count in some text. Only the
//! provider knows for sure, so this is meant to guess high.

/// English averages four characters to a token, and other scripts fewer.
pub fn estimate_tokens(text: &str) -> usize {
    let plain_characters = text.bytes().filter(u8::is_ascii).count();
    let other_bytes = text.len() - plain_characters;
    plain_characters.div_ceil(3) + other_bytes.div_ceil(2)
}

#[cfg(test)]
mod tests {
    use super::estimate_tokens;

    #[test]
    fn plain_text_counts_three_characters_to_a_token() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abc"), 1);
        assert_eq!(estimate_tokens("abcd"), 2);
    }

    #[test]
    fn other_scripts_count_for_more() {
        // Two bytes, three bytes and four bytes a character.
        assert_eq!(estimate_tokens("łąść"), 4);
        assert_eq!(estimate_tokens("ตลาด"), 6);
        assert_eq!(estimate_tokens("🐉"), 2);
        assert_eq!(estimate_tokens("abcł"), 2);
    }
}
