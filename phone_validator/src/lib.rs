mod normalization;
mod validation;

use thiserror::Error;
pub use validation::{
    validate_any, validate_any_with_reason, validate_in_countries, validate_in_country,
};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PhoneValidationError {
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("No matching prefix found")]
    NoMatchingPrefix,
    #[error("No valid country match found")]
    NoValidCountryMatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedPhone {
    pub region: &'static str,
    pub country_code: u16,
    pub number_type: &'static str,
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationFailureReason {
    InvalidPrefix {
        region: String,
        country_code: u16,
        national_number: String,
        prefix_checked: String,
    },
    NormalizationFailed {
        error: String,
    },
    InvalidLength {
        region: String,
        country_code: u16,
        national_number: String,
        actual_length: usize,
        valid_lengths: Vec<u8>,
    },
    InvalidLengthForPrefix {
        region: String,
        country_code: u16,
        national_number: String,
        prefix: String,
        actual_length: usize,
        valid_lengths_for_prefix: Vec<u8>,
    },
    CountryCodeExtractionFailed {
        digits: String,
    },
    InvalidCountryCode {
        country_code: u16,
    },
    CountryCodeMismatch {
        expected_region: String,
        found_country_code: u16,
    },
    NoValidCountryMatch {
        attempted_regions: Vec<String>,
    },
}
