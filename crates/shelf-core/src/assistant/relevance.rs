//! Relevance — whether a note seems to be about a question, judged by the words
//! they share. It only decides what's left out first when not everything fits.

use std::collections::{HashMap, HashSet};

/// For each text, whether it shares a telling word with the question.
pub fn related_to(question: &str, texts: &[String]) -> Vec<bool> {
    let text_words: Vec<HashSet<String>> = texts.iter().map(|text| words(text)).collect();
    let mut texts_using: HashMap<&str, usize> = HashMap::new();
    for word in text_words.iter().flatten() {
        *texts_using.entry(word).or_default() += 1;
    }
    // A word in over half the texts, such as "the", doesn't tell them apart. This
    // works in any language, unlike a list of words to ignore.
    let most_uses = (texts.len() / 2).max(1);
    let telling_words: HashSet<String> = words(question)
        .into_iter()
        .filter(|word| {
            texts_using
                .get(word.as_str())
                .is_some_and(|&uses| uses <= most_uses)
        })
        .collect();
    text_words
        .iter()
        .map(|words| !words.is_disjoint(&telling_words))
        .collect()
}

fn words(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::related_to;

    fn related(question: &str, texts: &[&str]) -> Vec<bool> {
        let texts: Vec<String> = texts.iter().map(|&text| text.to_owned()).collect();
        related_to(question, &texts)
    }

    #[test]
    fn a_shared_word_makes_a_text_related() {
        let texts = [
            "Mira runs the ferry.",
            "The vault is locked.",
            "Rain again.",
        ];
        assert_eq!(related("MIRA?", &texts), [true, false, false]);
        assert_eq!(related("ferry, or vault", &texts), [true, true, false]);
    }

    #[test]
    fn part_of_a_word_does_not_count() {
        assert_eq!(
            related("miracle", &["Mira", "a", "b"]),
            [false, false, false]
        );
    }

    #[test]
    fn a_word_most_texts_use_says_nothing() {
        let texts = ["the ferry", "the vault", "the rain", "snow"];
        assert_eq!(related("the vault", &texts), [false, true, false, false]);
    }

    #[test]
    fn names_work_in_any_script() {
        let texts = ["Łucja śpi", "ศิลา", "J"];
        assert_eq!(related("gdzie jest łucja", &texts), [true, false, false]);
        assert_eq!(related("j", &texts), [false, false, true]);
    }
}
