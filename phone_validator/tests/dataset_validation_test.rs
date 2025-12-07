#![allow(clippy::panic)]

use phone_validator::{ValidationFailureReason, validate_any, validate_any_with_reason};
use phonenumber::PhoneNumber;
use phonenumber::country::Id as CountryId;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

#[test]
fn test_dataset_validation() {
    print_test_header();

    let dataset_path = get_dataset_path();
    let phone_numbers = read_dataset(&dataset_path);

    println!(
        "Loaded {} phone numbers from dataset\n",
        phone_numbers.len()
    );

    let results = validate_dataset(&phone_numbers);
    print_statistics(&results, phone_numbers.len());

    // Deep dive analysis on rejected numbers
    analyze_rejections(&results);

    println!("\n{}", "=".repeat(70));
}

fn print_test_header() {
    println!("\n{}", "=".repeat(70));
    println!("DATASET VALIDATION TEST - DEEP DIVE ANALYSIS");
    println!("{}", "=".repeat(70));
    println!();
}

fn get_dataset_path() -> PathBuf {
    let home = std::env::var("HOME").expect("HOME environment variable not set");
    PathBuf::from(home).join("Documents/unstructured_valid_phone_numbers.txt")
}

fn read_dataset(path: &PathBuf) -> Vec<String> {
    let content = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read dataset file at {path:?}: {e}"));

    content
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
struct ValidationResult {
    phone_number: String,
    is_valid: bool,
    region: Option<String>,
    failure_reason: Option<ValidationFailureReason>,
    phonenumbers_lib_result: Option<PhoneNumbersLibResult>,
}

#[derive(Debug, Clone, PartialEq)]
struct PhoneNumbersLibResult {
    is_valid: bool,
    region: Option<String>,
    error: Option<String>,
}

fn validate_dataset(phone_numbers: &[String]) -> Vec<ValidationResult> {
    phone_numbers
        .iter()
        .map(|number| {
            let result = validate_any(number);
            let failure_reason = if result.is_err() {
                validate_any_with_reason(number).err()
            } else {
                None
            };

            let phonenumbers_lib_result = validate_with_phonenumbers_lib(number);

            ValidationResult {
                phone_number: number.clone(),
                is_valid: result.is_ok(),
                region: result.ok().map(|v| v.region.to_string()),
                failure_reason,
                phonenumbers_lib_result: Some(phonenumbers_lib_result),
            }
        })
        .collect()
}

fn validate_with_phonenumbers_lib(number: &str) -> PhoneNumbersLibResult {
    // List of regions to check, matching GLOBAL_PHONE_NUMBER_COUNTRIES from is_valid_phone_number_global.rs
    const GLOBAL_PHONE_NUMBER_COUNTRIES: &[&str] = &[
        "IN", "CN", "US", "ID", "PK", "NG", "BR", "BD", "RU", "MX", "JP", "PH", "EG", "VN", "IR",
        "TR", "DE", "TH", "GB", "ZA", "IT", "CO", "KR", "ES", "DZ", "AR", "IQ", "UA", "CA", "PL",
        "MA", "AO", "SA", "UZ", "PE", "MY", "AU", "TW", "LK", "KZ", "RO", "CL", "EC", "NL", "SE",
        "AZ", "CZ", "GR", "PT", "HU", "IL", "BY", "CH", "HK", "RS", "BG", "DK", "SG", "SK", "FI",
        "NO", "IE", "OM", "KW", "HR", "QA", "LT", "SI", "LV", "BH", "EE", "CY", "LU",
    ];

    // First, try PhoneNumber::from_str() and check is_valid() - matching is_valid_phone_number_global logic
    if let Ok(number_parsed) = PhoneNumber::from_str(number) {
        if number_parsed.is_valid() {
            let region = if let Some(country_id) = number_parsed.country().id() {
                Some(format!("{:?}", country_id))
            } else {
                None
            };
            return PhoneNumbersLibResult {
                is_valid: true,
                region,
                error: None,
            };
        }
    }

    // Fall back to region-specific validation - matching is_valid_phone_number_global logic
    for region in GLOBAL_PHONE_NUMBER_COUNTRIES {
        if let Ok(country_id) = CountryId::from_str(region) {
            if is_valid_number_for_region(country_id, number) {
                return PhoneNumbersLibResult {
                    is_valid: true,
                    region: Some(format!("{:?}", country_id)),
                    error: None,
                };
            }
        }
    }

    // If all validation attempts fail, return invalid
    PhoneNumbersLibResult {
        is_valid: false,
        region: None,
        error: None,
    }
}

// Helper function matching the logic from is_valid_phone_number_specific_region.rs
fn is_valid_number_for_region(country_id: CountryId, number: &str) -> bool {
    phonenumber::parse(Some(country_id), number).is_ok_and(|parsed_phone_number| {
        let parsed_country_id = parsed_phone_number.country().id();
        parsed_phone_number.is_valid() && parsed_country_id == Some(country_id)
    })
}

fn print_statistics(results: &[ValidationResult], total: usize) {
    let accepted = results.iter().filter(|r| r.is_valid).count();
    let rejected = total - accepted;
    let success_rate = (accepted as f64 / total as f64) * 100.0;

    println!("VALIDATION STATISTICS");
    println!("{}", "-".repeat(70));
    println!("Total phone numbers:     {total:>8}");
    println!("Accepted (valid):        {accepted:>8}");
    println!("Rejected (invalid):      {rejected:>8}");
    println!("Success rate:            {success_rate:>7.2}%");
    println!();

    print_region_breakdown(results);

    // Calculate and print comprehensive parity metrics
    print_parity_metrics(results);
}

fn print_region_breakdown(results: &[ValidationResult]) {
    let mut region_counts: HashMap<String, usize> = HashMap::new();

    for result in results.iter().filter(|r| r.is_valid) {
        if let Some(region) = &result.region {
            *region_counts.entry(region.clone()).or_insert(0) += 1;
        }
    }

    if !region_counts.is_empty() {
        println!("REGION BREAKDOWN (Valid Numbers)");
        println!("{}", "-".repeat(70));

        let mut sorted_regions: Vec<_> = region_counts.iter().collect();
        sorted_regions.sort_by(|a, b| b.1.cmp(a.1));

        for (region, count) in sorted_regions.iter().take(10) {
            println!("  {region:>4}: {count:>6} numbers");
        }

        if sorted_regions.len() > 10 {
            println!("  ... and {} more regions", sorted_regions.len() - 10);
        }
        println!();
    }
}

fn print_parity_metrics(results: &[ValidationResult]) {
    println!("\n{}", "=".repeat(70));
    println!("PARITY ANALYSIS: Our Validator vs phonenumbers Library");
    println!("{}", "=".repeat(70));
    println!();

    let total = results.len();

    // Categorize all results
    let mut both_accept = 0;
    let mut both_reject = 0;
    let mut we_accept_lib_rejects = 0;
    let mut we_reject_lib_accepts = 0;
    let mut lib_parse_errors = 0;

    for result in results {
        let we_accept = result.is_valid;

        if let Some(pn_result) = &result.phonenumbers_lib_result {
            if pn_result.error.is_some() {
                // phonenumbers library couldn't parse
                lib_parse_errors += 1;
            } else {
                let lib_accepts = pn_result.is_valid;

                match (we_accept, lib_accepts) {
                    (true, true) => both_accept += 1,
                    (false, false) => both_reject += 1,
                    (true, false) => we_accept_lib_rejects += 1,
                    (false, true) => we_reject_lib_accepts += 1,
                }
            }
        }
    }

    let agreement = both_accept + both_reject;
    let disagreement = we_accept_lib_rejects + we_reject_lib_accepts;
    let parseable_by_lib = total - lib_parse_errors;

    // Calculate percentages
    let agreement_rate = (agreement as f64 / parseable_by_lib as f64) * 100.0;
    let disagreement_rate = (disagreement as f64 / parseable_by_lib as f64) * 100.0;

    println!("OVERALL METRICS");
    println!("{}", "-".repeat(70));
    println!("Total numbers validated:              {total:>10}");
    println!("Numbers parseable by phonenumbers:    {parseable_by_lib:>10}");
    println!("Numbers with parse errors:            {lib_parse_errors:>10}");
    println!();

    println!("AGREEMENT METRICS (on parseable numbers)");
    println!("{}", "-".repeat(70));
    println!("Both validators agree:                {agreement:>10} ({agreement_rate:>6.2}%)");
    println!("  ├─ Both accept (valid):             {both_accept:>10}");
    println!("  └─ Both reject (invalid):           {both_reject:>10}");
    println!();
    println!(
        "Validators disagree:                  {disagreement:>10} ({disagreement_rate:>6.2}%)"
    );
    println!(
        "  ├─ We accept, lib rejects:          {we_accept_lib_rejects:>10} (our false positives)"
    );
    println!(
        "  └─ We reject, lib accepts:          {we_reject_lib_accepts:>10} (our false negatives)"
    );
    println!();

    println!("PARITY BREAKDOWN");
    println!("{}", "-".repeat(70));
    println!(
        "✓ Both accept as valid:               {both_accept:>10} ({:>6.2}%)",
        (both_accept as f64 / total as f64) * 100.0
    );
    println!(
        "✓ Both reject as invalid:             {both_reject:>10} ({:>6.2}%)",
        (both_reject as f64 / total as f64) * 100.0
    );
    println!(
        "⚠ We accept, phonenumbers rejects:    {we_accept_lib_rejects:>10} ({:>6.2}%)",
        (we_accept_lib_rejects as f64 / total as f64) * 100.0
    );
    println!(
        "⚠ We reject, phonenumbers accepts:    {we_reject_lib_accepts:>10} ({:>6.2}%)",
        (we_reject_lib_accepts as f64 / total as f64) * 100.0
    );
    println!(
        "⚠ Phonenumbers parse errors:          {lib_parse_errors:>10} ({:>6.2}%)",
        (lib_parse_errors as f64 / total as f64) * 100.0
    );
    println!();

    println!("OVERALL PARITY PERCENTAGE");
    println!("{}", "-".repeat(70));
    println!("Agreement on parseable numbers:       {agreement_rate:>6.2}%");
    println!(
        "Agreement on all numbers:             {:>6.2}%",
        (agreement as f64 / total as f64) * 100.0
    );
    println!();

    // Summary assessment
    if agreement_rate >= 99.0 {
        println!("✓ EXCELLENT: Very high parity with phonenumbers library");
    } else if agreement_rate >= 95.0 {
        println!("✓ GOOD: High parity with phonenumbers library");
    } else if agreement_rate >= 90.0 {
        println!("⚠ MODERATE: Acceptable parity but room for improvement");
    } else {
        println!("⚠ LOW: Significant differences from phonenumbers library");
    }

    if we_reject_lib_accepts > 0 {
        println!(
            "⚠ WARNING: {} false negatives detected (we reject valid numbers)",
            we_reject_lib_accepts
        );
    }

    if we_accept_lib_rejects > 0 {
        println!(
            "⚠ WARNING: {} false positives detected (we accept invalid numbers)",
            we_accept_lib_rejects
        );
    }

    println!();
}

fn analyze_rejections(results: &[ValidationResult]) {
    let rejected: Vec<_> = results.iter().filter(|r| !r.is_valid).collect();

    if rejected.is_empty() {
        println!("✓ All phone numbers were accepted!");
        return;
    }

    println!("\n{}", "=".repeat(70));
    println!("DEEP DIVE REJECTION ANALYSIS");
    println!("{}", "=".repeat(70));
    println!();

    // Categorize rejections by failure reason
    categorize_rejections(&rejected);

    // Sample detailed analysis
    print_detailed_sample_analysis(&rejected);

    // Compare with phonenumbers library
    compare_with_phonenumbers_lib(&rejected);
}

fn categorize_rejections(rejected: &[&ValidationResult]) {
    let mut categories: HashMap<String, Vec<&ValidationResult>> = HashMap::new();

    for result in rejected {
        let category = match &result.failure_reason {
            Some(ValidationFailureReason::NormalizationFailed { .. }) => "Normalization Failed",
            Some(ValidationFailureReason::InvalidPrefix { .. }) => "Invalid Prefix",
            Some(ValidationFailureReason::InvalidLength { .. }) => "Invalid Length",
            Some(ValidationFailureReason::InvalidLengthForPrefix { .. }) => {
                "Invalid Length for Prefix"
            }
            Some(ValidationFailureReason::CountryCodeExtractionFailed { .. }) => {
                "Country Code Extraction Failed"
            }
            Some(ValidationFailureReason::InvalidCountryCode { .. }) => "Invalid Country Code",
            Some(ValidationFailureReason::CountryCodeMismatch { .. }) => "Country Code Mismatch",
            Some(ValidationFailureReason::NoValidCountryMatch { .. }) => "No Valid Country Match",
            None => "Unknown (no detailed reason)",
        };

        categories
            .entry(category.to_string())
            .or_default()
            .push(result);
    }

    println!("REJECTION CATEGORIES");
    println!("{}", "-".repeat(70));

    let mut sorted_categories: Vec<_> = categories.iter().collect();
    sorted_categories.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

    for (category, results) in sorted_categories {
        println!(
            "  {}: {} numbers ({:.1}%)",
            category,
            results.len(),
            (results.len() as f64 / rejected.len() as f64) * 100.0
        );
    }
    println!();
}

fn print_detailed_sample_analysis(rejected: &[&ValidationResult]) {
    println!("DETAILED SAMPLE ANALYSIS (30 examples)");
    println!("{}", "-".repeat(70));

    let sample_size = rejected.len().min(30);

    // Try to get diverse samples from different failure categories
    let mut samples = Vec::new();
    let mut seen_categories = HashMap::new();

    for result in rejected {
        let category = get_failure_category(&result.failure_reason);
        let count = seen_categories.entry(category.clone()).or_insert(0);

        if *count < 5 && samples.len() < sample_size {
            samples.push(*result);
            *count += 1;
        }

        if samples.len() >= sample_size {
            break;
        }
    }

    // Fill remaining slots if needed
    for result in rejected {
        if samples.len() >= sample_size {
            break;
        }
        if !samples.contains(result) {
            samples.push(*result);
        }
    }

    for (i, result) in samples.iter().enumerate() {
        println!("\n[{}] Input: {}", i + 1, result.phone_number);

        if let Some(reason) = &result.failure_reason {
            match reason {
                ValidationFailureReason::NormalizationFailed { error } => {
                    println!("    ✗ Normalization Failed");
                    println!("      Error: {}", error);
                }
                ValidationFailureReason::InvalidPrefix {
                    region,
                    country_code,
                    national_number,
                    prefix_checked,
                } => {
                    println!("    ✗ Invalid Prefix");
                    println!("      Region: {}", region);
                    println!("      Country Code: {}", country_code);
                    println!("      National Number: {}", national_number);
                    println!("      Prefix Checked: {}", prefix_checked);
                }
                ValidationFailureReason::InvalidLength {
                    region,
                    country_code,
                    national_number,
                    actual_length,
                    valid_lengths,
                } => {
                    println!("    ✗ Invalid Length");
                    println!("      Region: {}", region);
                    println!("      Country Code: {}", country_code);
                    println!("      National Number: {}", national_number);
                    println!("      Actual Length: {}", actual_length);
                    println!("      Valid Lengths: {:?}", valid_lengths);
                }
                ValidationFailureReason::InvalidLengthForPrefix {
                    region,
                    country_code,
                    national_number,
                    prefix,
                    actual_length,
                    valid_lengths_for_prefix,
                } => {
                    println!("    ✗ Invalid Length for Prefix");
                    println!("      Region: {}", region);
                    println!("      Country Code: {}", country_code);
                    println!("      National Number: {}", national_number);
                    println!("      Prefix: {}", prefix);
                    println!("      Actual Length: {}", actual_length);
                    println!(
                        "      Valid Lengths for Prefix: {:?}",
                        valid_lengths_for_prefix
                    );
                }
                ValidationFailureReason::CountryCodeExtractionFailed { digits } => {
                    println!("    ✗ Country Code Extraction Failed");
                    println!("      Digits: {}", digits);
                }
                ValidationFailureReason::InvalidCountryCode { country_code } => {
                    println!("    ✗ Invalid Country Code");
                    println!("      Country Code: {}", country_code);
                }
                ValidationFailureReason::CountryCodeMismatch {
                    expected_region,
                    found_country_code,
                } => {
                    println!("    ✗ Country Code Mismatch");
                    println!("      Expected Region: {}", expected_region);
                    println!("      Found Country Code: {}", found_country_code);
                }
                ValidationFailureReason::NoValidCountryMatch { attempted_regions } => {
                    println!("    ✗ No Valid Country Match");
                    println!("      Attempted Regions: {:?}", attempted_regions);
                }
            }
        } else {
            println!("    ✗ No detailed failure reason available");
        }

        // Show phonenumbers library result
        if let Some(pn_result) = &result.phonenumbers_lib_result {
            println!("    📚 phonenumbers library:");
            println!("       Valid: {}", pn_result.is_valid);
            if let Some(region) = &pn_result.region {
                println!("       Region: {}", region);
            }
            if let Some(error) = &pn_result.error {
                println!("       Error: {}", error);
            }
        }
    }
    println!();
}

fn get_failure_category(reason: &Option<ValidationFailureReason>) -> String {
    match reason {
        Some(ValidationFailureReason::NormalizationFailed { .. }) => "Normalization".to_string(),
        Some(ValidationFailureReason::InvalidPrefix { .. }) => "Prefix".to_string(),
        Some(ValidationFailureReason::InvalidLength { .. }) => "Length".to_string(),
        Some(ValidationFailureReason::InvalidLengthForPrefix { .. }) => {
            "LengthForPrefix".to_string()
        }
        Some(ValidationFailureReason::CountryCodeExtractionFailed { .. }) => {
            "CountryCode".to_string()
        }
        Some(ValidationFailureReason::InvalidCountryCode { .. }) => "InvalidCC".to_string(),
        Some(ValidationFailureReason::CountryCodeMismatch { .. }) => "CCMismatch".to_string(),
        Some(ValidationFailureReason::NoValidCountryMatch { .. }) => "NoMatch".to_string(),
        None => "Unknown".to_string(),
    }
}

fn compare_with_phonenumbers_lib(rejected: &[&ValidationResult]) {
    println!("COMPARISON WITH phonenumbers LIBRARY");
    println!("{}", "-".repeat(70));

    let mut our_reject_lib_accept = Vec::new();
    let mut our_reject_lib_reject = 0;
    let mut our_reject_lib_error = 0;

    for result in rejected {
        if let Some(pn_result) = &result.phonenumbers_lib_result {
            if pn_result.is_valid {
                our_reject_lib_accept.push(*result);
            } else if pn_result.error.is_some() {
                our_reject_lib_error += 1;
            } else {
                our_reject_lib_reject += 1;
            }
        }
    }

    println!("Numbers we reject that phonenumbers library:");
    println!(
        "  ✓ Accepts as valid:     {} ({:.1}%)",
        our_reject_lib_accept.len(),
        (our_reject_lib_accept.len() as f64 / rejected.len() as f64) * 100.0
    );
    println!(
        "  ✗ Also rejects:         {} ({:.1}%)",
        our_reject_lib_reject,
        (our_reject_lib_reject as f64 / rejected.len() as f64) * 100.0
    );
    println!(
        "  ⚠ Parse error:          {} ({:.1}%)",
        our_reject_lib_error,
        (our_reject_lib_error as f64 / rejected.len() as f64) * 100.0
    );
    println!();

    if !our_reject_lib_accept.is_empty() {
        println!(
            "⚠️  WARNING: We are rejecting {} numbers that phonenumbers library accepts!",
            our_reject_lib_accept.len()
        );
        println!("   This suggests potential validator bugs or missing metadata.");
        println!();

        println!("EXAMPLES OF FALSE NEGATIVES (we reject, phonenumbers accepts):");
        println!("{}", "-".repeat(70));

        let sample_size = our_reject_lib_accept.len().min(50);
        for (i, result) in our_reject_lib_accept.iter().take(sample_size).enumerate() {
            println!("\n[{}] Input: {}", i + 1, result.phone_number);

            if let Some(pn_result) = &result.phonenumbers_lib_result {
                if let Some(region) = &pn_result.region {
                    println!("    📚 phonenumbers: Valid in region {}", region);
                }
            }

            if let Some(reason) = &result.failure_reason {
                match reason {
                    ValidationFailureReason::InvalidPrefix {
                        region,
                        country_code,
                        national_number,
                        prefix_checked,
                    } => {
                        println!("    ✗ Our validator: Invalid Prefix");
                        println!("      Region: {}", region);
                        println!("      Country Code: {}", country_code);
                        println!("      National Number: {}", national_number);
                        println!("      Prefix Checked: {}", prefix_checked);
                    }
                    ValidationFailureReason::InvalidLengthForPrefix {
                        region,
                        country_code,
                        national_number,
                        prefix,
                        actual_length,
                        valid_lengths_for_prefix,
                    } => {
                        println!("    ✗ Our validator: Invalid Length for Prefix");
                        println!("      Region: {}", region);
                        println!("      Country Code: {}", country_code);
                        println!("      National Number: {}", national_number);
                        println!("      Prefix: {}", prefix);
                        println!("      Actual Length: {}", actual_length);
                        println!("      Valid Lengths: {:?}", valid_lengths_for_prefix);
                    }
                    _ => {
                        println!("    ✗ Our validator: {:?}", reason);
                    }
                }
            }
        }

        if our_reject_lib_accept.len() > sample_size {
            println!(
                "\n  ... and {} more false negatives",
                our_reject_lib_accept.len() - sample_size
            );
        }
    }
}
