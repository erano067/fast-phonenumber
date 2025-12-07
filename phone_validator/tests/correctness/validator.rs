use super::types::{ResultClassification, TestResult};
use phone_validator::{validate_any, validate_any_with_reason};
use phonenumber::PhoneNumber;
use phonenumber::country::Id as CountryId;
use std::str::FromStr;

pub fn validate_all(samples: Vec<String>) -> Vec<TestResult> {
    let total = samples.len();
    let progress_interval = total / 20; // Report every 5%

    samples
        .iter()
        .enumerate()
        .map(|(idx, phone)| {
            if idx > 0 && idx % progress_interval == 0 {
                let percent = (idx * 100) / total;
                println!("  Progress: {idx}/{total} ({percent}%)");
            }
            validate_single(phone)
        })
        .collect()
}

fn validate_single(phone: &str) -> TestResult {
    let our_result = validate_any(phone).is_ok();
    let phonenumber_result = validate_with_phonenumber(phone);
    let classification = classify_result(our_result, phonenumber_result);

    // Capture failure reason for false negatives
    let failure_reason = if classification == ResultClassification::FalseNegative {
        validate_any_with_reason(phone).err()
    } else {
        None
    };

    TestResult {
        phone_number: phone.to_string(),
        our_result,
        phonenumber_result,
        classification,
        failure_reason,
    }
}

fn validate_with_phonenumber(phone: &str) -> bool {
    // List of regions to check, matching GLOBAL_PHONE_NUMBER_COUNTRIES from is_valid_phone_number_global.rs
    const GLOBAL_PHONE_NUMBER_COUNTRIES: &[&str] = &[
        "IN", "CN", "US", "ID", "PK", "NG", "BR", "BD", "RU", "MX", "JP", "PH", "EG", "VN", "IR",
        "TR", "DE", "TH", "GB", "ZA", "IT", "CO", "KR", "ES", "DZ", "AR", "IQ", "UA", "CA", "PL",
        "MA", "AO", "SA", "UZ", "PE", "MY", "AU", "TW", "LK", "KZ", "RO", "CL", "EC", "NL", "SE",
        "AZ", "CZ", "GR", "PT", "HU", "IL", "BY", "CH", "HK", "RS", "BG", "DK", "SG", "SK", "FI",
        "NO", "IE", "OM", "KW", "HR", "QA", "LT", "SI", "LV", "BH", "EE", "CY", "LU",
    ];

    // First, try PhoneNumber::from_str() and check is_valid() - matching is_valid_phone_number_global logic
    if let Ok(number_parsed) = PhoneNumber::from_str(phone) {
        if number_parsed.is_valid() {
            return true;
        }
    }

    // Fall back to region-specific validation - matching is_valid_phone_number_global logic
    for region in GLOBAL_PHONE_NUMBER_COUNTRIES {
        if let Ok(country_id) = CountryId::from_str(region) {
            if is_valid_number_for_region(country_id, phone) {
                return true;
            }
        }
    }

    false
}

// Helper function matching the logic from is_valid_phone_number_specific_region.rs
fn is_valid_number_for_region(country_id: CountryId, number: &str) -> bool {
    phonenumber::parse(Some(country_id), number).is_ok_and(|parsed_phone_number| {
        let parsed_country_id = parsed_phone_number.country().id();
        parsed_phone_number.is_valid() && parsed_country_id == Some(country_id)
    })
}

fn classify_result(our_result: bool, phonenumber_result: bool) -> ResultClassification {
    match (our_result, phonenumber_result) {
        (true, true) => ResultClassification::TruePositive,
        (false, false) => ResultClassification::TrueNegative,
        (true, false) => ResultClassification::FalsePositive,
        (false, true) => ResultClassification::FalseNegative,
    }
}
