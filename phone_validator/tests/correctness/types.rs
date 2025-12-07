use phone_validator::ValidationFailureReason;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct GenerationRules {
    pub has_plus: Option<bool>,
    pub has_country_code: Option<bool>,
    pub country_code_digits: (u8, u8),
    pub has_trunk_prefix: Option<bool>,
    pub area_code_digits: (u8, u8),
    pub total_length: (u8, u8),
    pub formatting_styles: Vec<FormatStyle>,
    pub invalid_probability: f64,
}

impl GenerationRules {
    pub fn diverse() -> Self {
        Self {
            has_plus: None,
            has_country_code: None,
            country_code_digits: (1, 3),
            has_trunk_prefix: None,
            area_code_digits: (2, 4),
            total_length: (6, 15),
            formatting_styles: vec![
                FormatStyle::None,
                FormatStyle::Spaces,
                FormatStyle::Hyphens,
                FormatStyle::Parentheses,
                FormatStyle::Dots,
                FormatStyle::Mixed,
            ],
            invalid_probability: 0.3,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum FormatStyle {
    None,
    Spaces,
    Hyphens,
    Parentheses,
    Dots,
    Mixed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestResult {
    pub phone_number: String,
    pub our_result: bool,
    pub phonenumber_result: bool,
    pub classification: ResultClassification,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<ValidationFailureReason>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ResultClassification {
    TruePositive,
    TrueNegative,
    FalsePositive,
    FalseNegative,
}

#[derive(Debug, Serialize)]
pub struct CorrectnessMetrics {
    pub total_tested: usize,
    pub true_positives: usize,
    pub true_negatives: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
    pub accuracy: f64,
    pub precision: f64,
    pub recall: f64,
    pub f1_score: f64,
    pub false_positive_rate: f64,
    pub false_negative_rate: f64,
}
