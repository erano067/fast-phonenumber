use super::trunk_prefix::strip_trunk_prefix_if_applicable;
use crate::PhoneValidationError;

pub fn normalize(raw: &str) -> Result<String, PhoneValidationError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(PhoneValidationError::InvalidInput(
            "Empty input".to_string(),
        ));
    }

    let raw = raw.replace("(0)", "");
    let raw = if raw.starts_with("(+") {
        if let Some(close_idx) = raw.find(')') {
            format!("{}{}", &raw[1..close_idx], &raw[close_idx + 1..])
        } else {
            raw
        }
    } else {
        raw
    };

    let mut digits = String::with_capacity(raw.len());
    let mut has_plus = false;

    for (i, ch) in raw.chars().enumerate() {
        if ch == '+' {
            if i == 0 {
                has_plus = true;
            } else {
                return Err(PhoneValidationError::InvalidInput(
                    "'+' can only appear at start".to_string(),
                ));
            }
        } else if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !is_separator(ch) {
            return Err(PhoneValidationError::InvalidInput(format!(
                "Invalid character: '{ch}'"
            )));
        }
    }

    if digits.is_empty() {
        return Err(PhoneValidationError::InvalidInput(
            "No digits found".to_string(),
        ));
    }

    if !has_plus && digits.starts_with("00") {
        has_plus = true;
        digits = digits[2..].to_string();
    }

    if has_plus {
        Ok(strip_trunk_prefix_if_applicable(&digits))
    } else if digits.starts_with('0') && digits.len() > 1 {
        Ok(digits[1..].to_string())
    } else {
        Ok(digits)
    }
}

fn is_separator(ch: char) -> bool {
    matches!(ch, ' ' | '-' | '(' | ')' | '.' | '/' | '\t' | '\n' | '\r')
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::with_plus("+1234567890", "1234567890")]
    #[case::without_plus("1234567890", "1234567890")]
    #[case::with_spaces("+1 234 567 890", "1234567890")]
    #[case::with_hyphens("+1-234-567-890", "1234567890")]
    #[case::with_parens("+1 (234) 567-890", "1234567890")]
    #[case::double_zero("001234567890", "1234567890")]
    #[case::mixed_format("00 1 (234) 567-890", "1234567890")]
    #[case::no_prefix("234-567-890", "234567890")]
    #[case::leading_zero_national("0541234567", "541234567")]
    fn test_normalize_valid(#[case] input: &str, #[case] expected_digits: &str) {
        let result = normalize(input).expect("Should normalize successfully");
        assert_eq!(result, expected_digits);
    }

    #[rstest]
    #[case::empty("")]
    #[case::only_spaces("   ")]
    #[case::only_hyphens("---")]
    #[case::plus_in_middle("123+456")]
    #[case::invalid_char("123abc456")]
    #[case::special_char("123#456")]
    fn test_normalize_invalid(#[case] input: &str) {
        assert!(normalize(input).is_err());
    }
}
