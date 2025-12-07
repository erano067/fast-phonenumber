use crate::validation::prefix_automaton::TRUNK_PREFIX_COUNTRIES;

pub fn strip_trunk_prefix_if_applicable(digits: &str) -> String {
    for &cc in TRUNK_PREFIX_COUNTRIES.iter() {
        if digits.starts_with(cc) {
            let national_part = &digits[cc.len()..];
            if national_part.starts_with('0') {
                return format!("{}{}", cc, &national_part[1..]);
            }
            return digits.to_string();
        }
    }
    digits.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::belgium("32 0492 07 74", "324920774")]
    #[case::portugal("351 079615553", "351079615553")]
    #[case::estonia("372 05551234", "37205551234")]
    #[case::uk("44 07123456789", "447123456789")]
    #[case::ireland("353 0851234567", "353851234567")]
    fn test_trunk_prefix_stripping(#[case] input: &str, #[case] expected: &str) {
        let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
        let result = strip_trunk_prefix_if_applicable(&digits);
        assert_eq!(result, expected);
    }
}
