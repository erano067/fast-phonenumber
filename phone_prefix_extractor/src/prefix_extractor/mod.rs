mod condenser;
mod extractor;
mod tokenizer;

pub use condenser::condense_prefixes;
pub use extractor::extract_prefixes_from_tokens;
pub use tokenizer::tokenize;

use std::collections::HashMap;

pub fn extract_prefixes(pattern: &str) -> HashMap<usize, Vec<String>> {
    let tokens = tokenize(pattern);
    extract_prefixes_from_tokens(&tokens)
}

#[cfg(test)]
mod tests {
    use super::extract_prefixes;
    use rstest::rstest;

    fn check(pattern: &str, length: usize, expected_prefixes: &[&str]) {
        let result = extract_prefixes(pattern);

        if expected_prefixes.is_empty() {
            assert!(
                !result.contains_key(&length),
                "Expected no prefixes for len {}, but found some.",
                length
            );
            return;
        }

        let mut actual = result.get(&length).cloned().unwrap_or_else(|| {
            panic!(
                "No prefixes found for length {} in pattern '{}'",
                length, pattern
            )
        });

        actual.sort();

        let mut expected = expected_prefixes
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        expected.sort();

        assert_eq!(
            actual, expected,
            "Mismatch for pattern '{}' at length {}",
            pattern, length
        );
    }

    #[rstest]
    #[case("262", 3, vec!["262"])]
    #[case("262\\d\\d", 5, vec!["262"])]
    #[case("9\\d{9}", 10, vec!["9"])]
    #[case("\\d{11}", 11, vec![""])]
    #[case("4\\d{4}", 5, vec!["4"])]
    #[case("990\\d{6}", 9, vec!["990"])]
    fn test_basic_structures(
        #[case] pattern: &str,
        #[case] len: usize,
        #[case] expected: Vec<&str>,
    ) {
        check(pattern, len, &expected);
    }

    #[rstest]
    #[case("80\\d{5,7}", 7, vec!["80"])]
    #[case("80\\d{5,7}", 8, vec!["80"])]
    #[case("80\\d{5,7}", 9, vec!["80"])]
    #[case("21\\d{2,3}", 4, vec!["21"])]
    #[case("21\\d{2,3}", 5, vec!["21"])]
    fn test_range_quantifiers(
        #[case] pattern: &str,
        #[case] len: usize,
        #[case] expected: Vec<&str>,
    ) {
        check(pattern, len, &expected);
    }

    #[rstest]
    #[case("[67]\\d{7}", 8, vec!["6", "7"])]
    #[case("[1-3]\\d{5}", 6, vec!["1", "2", "3"])]
    #[case("[13-5]\\d{2}", 3, vec!["1", "3", "4", "5"])]
    #[case("700[0-9]{2}", 5, vec!["700"])]
    #[case("81[18]\\d\\d", 5, vec!["811", "818"])]
    fn test_character_classes(
        #[case] pattern: &str,
        #[case] len: usize,
        #[case] expected: Vec<&str>,
    ) {
        check(pattern, len, &expected);
    }

    #[rstest]
    #[case("800\\d2", 5, vec!["80002", "80012", "80022", "80032", "80042", "80052", "80062", "80072", "80082", "80092"])]
    #[case("900[1-2]\\d\\d", 6, vec!["9001", "9002"])]
    fn test_impure_tails(#[case] pattern: &str, #[case] len: usize, #[case] expected: Vec<&str>) {
        check(pattern, len, &expected);
    }

    #[rstest]
    #[case("62\\d{6,7}|72\\d{6}", 8, vec!["62", "72"])]
    #[case("62\\d{6,7}|72\\d{6}", 9, vec!["62"])]
    #[case("(?:22|31)\\d{6}", 8, vec!["22", "31"])]
    #[case("8(?:00|88)\\d{7}", 10, vec!["800", "888"])]
    #[case("400\\d{6}|800\\d{2,9}", 9, vec!["400", "800"])]
    #[case("400\\d{6}|800\\d{2,9}", 5, vec!["800"])]
    fn test_alternation(#[case] pattern: &str, #[case] len: usize, #[case] expected: Vec<&str>) {
        check(pattern, len, &expected);
    }

    #[rstest]
    #[case("800\\d{5}(?:\\d{3})?", 8, vec!["800"])]
    #[case("800\\d{5}(?:\\d{3})?", 11, vec!["800"])]
    #[case("900\\d{4}(?:\\d{4})?", 7, vec!["900"])]
    #[case("900\\d{4}(?:\\d{4})?", 11, vec!["900"])]
    fn test_optionality(#[case] pattern: &str, #[case] len: usize, #[case] expected: Vec<&str>) {
        check(pattern, len, &expected);
    }

    #[rstest]
    #[case("[2-4][0-46-9]\\d{6}", 8, vec!["20", "24", "26", "29", "30", "49"])]
    #[case("8(?:00\\d{7}(?:\\d{2,3})?|11\\d{7})", 10, vec!["800", "811"])]
    #[case("8(?:00\\d{7}(?:\\d{2,3})?|11\\d{7})", 12, vec!["800"])]
    fn test_complex_combos(#[case] pattern: &str, #[case] len: usize, #[case] expected: Vec<&str>) {
        let result = extract_prefixes(pattern);
        let actual = result.get(&len).unwrap();
        for e in expected {
            assert!(
                actual.contains(&e.to_string()),
                "Pattern {} missing prefix {} at len {}",
                pattern,
                e,
                len
            );
        }
    }
}
