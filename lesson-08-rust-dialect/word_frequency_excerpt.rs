// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Excerpt from rattle/tests/first_programs/word_frequency/src/main.rt

#![dialect(Rust)]

#[derive(Debug)]
struct WordCount {
    word: String,
    count: usize,
}

fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}

fn count_words(words: &[String]) -> Vec<WordCount> {
    let mut counts: Vec<WordCount> = Vec::new();
    for word in words {
        match counts.iter_mut().find(|entry| entry.word == *word) {
            Some(entry) => entry.count += 1,
            None => counts.push(WordCount {
                word: word.clone(),
                count: 1,
            }),
        }
    }
    counts
}
