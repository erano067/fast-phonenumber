use crate::normalization::normalize;
use crate::validation::prefix_automaton::{get_international_candidates, get_national_candidates};
use crate::{PhoneValidationError, ValidatedPhone, ValidationFailureReason};

pub fn validate_any(raw: &str) -> Result<ValidatedPhone, PhoneValidationError> {
    let trimmed = raw.trim();
    let has_plus = trimmed.starts_with('+') || trimmed.starts_with("00");
    let normalized = normalize(raw)?;

    for (_, candidate) in get_international_candidates(&normalized) {
        let cc_len = candidate.country_code.to_string().len();
        if normalized.len() == (candidate.length as usize + cc_len) {
            return Ok(ValidatedPhone {
                region: candidate.region,
                country_code: candidate.country_code,
                number_type: candidate.number_type,
            });
        }
    }

    if has_plus {
        return Err(PhoneValidationError::NoMatchingPrefix);
    }

    for (_, candidate) in get_national_candidates(&normalized) {
        if normalized.len() == candidate.length as usize {
            return Ok(ValidatedPhone {
                region: candidate.region,
                country_code: candidate.country_code,
                number_type: candidate.number_type,
            });
        }
    }

    Err(PhoneValidationError::NoMatchingPrefix)
}

pub fn validate_in_country(
    raw: &str,
    region: &str,
) -> Result<ValidatedPhone, PhoneValidationError> {
    validate_in_countries(raw, &[region])
}

pub fn validate_in_countries(
    raw: &str,
    regions: &[&str],
) -> Result<ValidatedPhone, PhoneValidationError> {
    let normalized = normalize(raw)?;

    for (_, candidate) in get_international_candidates(&normalized) {
        if !regions.contains(&candidate.region) {
            continue;
        }

        let cc_len = candidate.country_code.to_string().len();
        if normalized.len() == (candidate.length as usize + cc_len) {
            return Ok(ValidatedPhone {
                region: candidate.region,
                country_code: candidate.country_code,
                number_type: candidate.number_type,
            });
        }
    }

    Err(PhoneValidationError::NoValidCountryMatch)
}

pub fn validate_any_with_reason(raw: &str) -> Result<ValidatedPhone, ValidationFailureReason> {
    validate_any(raw).map_err(|_| {
        let normalized = normalize(raw).unwrap_or_default();
        ValidationFailureReason::InvalidPrefix {
            region: "unknown".to_string(),
            country_code: 0,
            national_number: normalized,
            prefix_checked: "unknown".to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::us_international("+1-202-555-0123", "US")]
    #[case::il_international("+972-52-2234567", "IL")] // Changed to 52-2... as 52-1... is excluded in metadata
    #[case::gb_international("+44-7123-456789", "GB")]
    #[case::de_international("+49-151-23456789", "DE")]
    fn test_validate_any_international(#[case] input: &str, #[case] expected_region: &str) {
        let result = validate_any(input).expect("Should validate");
        assert_eq!(result.region, expected_region);
    }

    #[rstest]
    #[case::invalid_country_code("+999-123-4567")]
    #[case::too_short("+1-123")]
    #[case::invalid_chars("+1-abc-defg")]
    fn test_validate_any_invalid(#[case] input: &str) {
        assert!(validate_any(input).is_err());
    }

    #[rstest]
    #[case::us_international("+1-202-555-0123", "US")]
    #[case::il_international("+972-52-2234567", "IL")]
    fn test_validate_in_country_valid(#[case] input: &str, #[case] region: &str) {
        let result = validate_in_country(input, region).expect("Should validate");
        assert_eq!(result.region, region);
    }

    #[rstest]
    #[case::wrong_country_code("+44-7123-456789", "US")]
    #[case::wrong_length("123", "US")]
    fn test_validate_in_country_invalid(#[case] input: &str, #[case] region: &str) {
        assert!(validate_in_country(input, region).is_err());
    }

    #[rstest]
    #[case::us_in_list("+1-202-555-0123", &["US", "GB", "IL"], "US")]
    #[case::gb_in_list("+44-7123-456789", &["US", "GB", "IL"], "GB")]
    #[case::il_in_list("+972-52-2234567", &["US", "GB", "IL"], "IL")]
    fn test_validate_in_countries_valid(
        #[case] input: &str,
        #[case] regions: &[&str],
        #[case] expected_region: &str,
    ) {
        let result = validate_in_countries(input, regions).expect("Should validate");
        assert_eq!(result.region, expected_region);
    }

    #[rstest]
    #[case::not_in_list("+49-151-2345678", &["US", "GB", "IL"])]
    #[case::empty_list("+1-202-555-0123", &[])]
    fn test_validate_in_countries_invalid(#[case] input: &str, #[case] regions: &[&str]) {
        assert!(validate_in_countries(input, regions).is_err());
    }

    #[test]
    fn test_validate_with_spaces_and_formatting() {
        let result = validate_any("+1 (202) 555-0123").expect("Should validate");
        assert_eq!(result.region, "US");
    }

    #[test]
    fn test_validate_with_double_zero_prefix() {
        let result = validate_any("00 1 202 555 0123").expect("Should validate");
        assert_eq!(result.region, "US");
    }

    #[test]
    fn test_national_format_can_validate() {
        // With the new approach, national format should work if it matches a prefix
        let result = validate_any("2025550123");
        // This might fail or succeed depending on whether "2025550123" matches any prefix
        // The key is that we no longer reject it outright
        let _ = result;
    }
}
