include!(concat!(env!("OUT_DIR"), "/generated.rs"));

use aho_corasick::AhoCorasick;
use once_cell::sync::Lazy;
use std::collections::HashMap;

pub static NATIONAL_AUTOMATON: Lazy<AhoCorasick> = Lazy::new(|| {
    AhoCorasick::new(NATIONAL_PREFIXES).expect("Failed to build national automaton")
});

pub struct InternationalAutomaton {
    pub ac: AhoCorasick,
    pub metadata_map: Vec<Vec<&'static PrefixMetadata>>,
}

pub static INTERNATIONAL_AUTOMATON: Lazy<InternationalAutomaton> = Lazy::new(|| {
    let mut temp_map: HashMap<String, Vec<&'static PrefixMetadata>> = HashMap::new();

    for (i, &prefix) in NATIONAL_PREFIXES.iter().enumerate() {
        for &meta in NATIONAL_METADATA[i] {
            let int_prefix = format!("{}{}", meta.country_code, prefix);
            temp_map.entry(int_prefix).or_default().push(meta);
        }
    }

    let mut sorted_patterns: Vec<_> = temp_map.keys().cloned().collect();
    sorted_patterns.sort();

    let mut metadata_map = Vec::with_capacity(sorted_patterns.len());
    for pattern in &sorted_patterns {
        metadata_map.push(temp_map[pattern].clone());
    }

    let ac = AhoCorasick::new(&sorted_patterns).expect("Failed to build international automaton");

    InternationalAutomaton { ac, metadata_map }
});

pub fn get_international_candidates(input: &str) -> Vec<(usize, &'static PrefixMetadata)> {
    let automaton = &INTERNATIONAL_AUTOMATON;
    let mut candidates = Vec::new();

    for mat in automaton.ac.find_overlapping_iter(input) {
        if mat.start() == 0 {
            let match_len = mat.end();
            for meta in &automaton.metadata_map[mat.pattern().as_usize()] {
                candidates.push((match_len, *meta));
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates
}

pub fn get_national_candidates(input: &str) -> Vec<(usize, &'static PrefixMetadata)> {
    let mut candidates = Vec::new();

    for mat in NATIONAL_AUTOMATON.find_overlapping_iter(input) {
        if mat.start() == 0 {
            let match_len = mat.end();
            for meta in NATIONAL_METADATA[mat.pattern().as_usize()] {
                candidates.push((match_len, *meta));
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates
}
