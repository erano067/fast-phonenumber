#![allow(clippy::panic)]

mod correctness;

use correctness::{
    GenerationRules, PhoneNumberGenerator, assert_metrics_acceptable, calculate_metrics,
    print_summary, save_results, validate_all,
};
use phone_validator::validate_any;

const SAMPLE_COUNT: usize = 1_000;
const SEED: u64 = 42;

#[test]
fn test_random_correctness() {
    print_test_header();

    let samples = generate_samples();
    let results = validate_all(samples);
    let metrics = calculate_metrics(&results);

    save_results(&results, &metrics);
    print_summary(&metrics);
    assert_metrics_acceptable(&metrics);
}

fn print_test_header() {
    println!("\n{}", "=".repeat(60));
    println!("RANDOM PHONE NUMBER CORRECTNESS TEST");
    println!("{}", "=".repeat(60));
    println!("\nGenerating {SAMPLE_COUNT} random phone numbers...");
}

fn generate_samples() -> Vec<String> {
    let rules = GenerationRules::diverse();
    let mut generator = PhoneNumberGenerator::new(SEED, rules);
    let samples = generator.generate_batch(SAMPLE_COUNT);
    println!("Generated {SAMPLE_COUNT} phone numbers");
    println!("\nTesting against both validators...");
    samples
}

#[test]
fn test_edge_cases() {
    let edge_cases = build_edge_cases();

    print_edge_cases_header();

    let mut passed = 0;
    let mut failed = 0;

    for (input, expected_valid) in edge_cases {
        let result = validate_any(input);
        let is_valid = result.is_ok();

        if is_valid == expected_valid {
            passed += 1;
            print_edge_case_pass(input, is_valid);
        } else {
            failed += 1;
            print_edge_case_fail(input, expected_valid, is_valid);
        }
    }

    print_edge_cases_summary(passed, failed);
    assert_eq!(failed, 0, "Some edge cases failed");
}

fn build_edge_cases() -> Vec<(&'static str, bool)> {
    vec![
        ("", false),
        ("   ", false),
        ("\t\n", false),
        ("1", false),
        ("12", false),
        ("123", false),
        ("1234567890123456789012345", false),
        ("0000000000", false),
        ("+0000000000", false),
        ("abc-def-ghij", false),
        ("+1-abc-def-ghij", false),
        ("123#456#7890", false),
        ("+999 123 4567", false),
        ("+0 123 4567", false),
        ("+1 212 555 1234", true),
        ("+44 20 7123 4567", true),
        ("+972 50 234 5678", true),
        ("+1234567890", false),
        ("+12345678901", true),
    ]
}

fn print_edge_cases_header() {
    println!("\n{}", "=".repeat(60));
    println!("EDGE CASES TEST");
    println!("{}", "=".repeat(60));
}

fn print_edge_case_pass(input: &str, is_valid: bool) {
    println!(
        "✓ '{input}' -> {}",
        if is_valid { "valid" } else { "invalid" }
    );
}

fn print_edge_case_fail(input: &str, expected_valid: bool, is_valid: bool) {
    println!(
        "✗ '{input}' -> expected {}, got {}",
        if expected_valid { "valid" } else { "invalid" },
        if is_valid { "valid" } else { "invalid" }
    );
}

fn print_edge_cases_summary(passed: usize, failed: usize) {
    println!("\nResults: {passed} passed, {failed} failed");
}

#[test]
fn test_format_variations() {
    let base_numbers = build_base_numbers();

    print_format_variations_header();

    for (base, description) in base_numbers {
        println!("\nTesting {description}: {base}");

        let variations = build_format_variations(base);
        let base_result = validate_any(base);
        let base_valid = base_result.is_ok();

        for variation in variations {
            let result = validate_any(&variation);
            let is_valid = result.is_ok();

            if is_valid == base_valid {
                print_format_variation_pass(&variation, is_valid);
            } else {
                print_format_variation_fail(&variation, base_valid, is_valid);
            }
        }
    }
}

fn build_base_numbers() -> Vec<(&'static str, &'static str)> {
    vec![
        ("+12125551234", "US number"),
        ("+442071234567", "UK number"),
        ("+972502345678", "Israel number"),
    ]
}

fn print_format_variations_header() {
    println!("\n{}", "=".repeat(60));
    println!("FORMAT VARIATIONS TEST");
    println!("{}", "=".repeat(60));
}

fn build_format_variations(base: &str) -> Vec<String> {
    vec![
        base.to_string(),
        base.replace('+', ""),
        add_space_separators(base),
        add_hyphen_separators(base),
    ]
}

fn add_space_separators(base: &str) -> String {
    base.chars()
        .enumerate()
        .map(|(i, c)| {
            if i > 0 && i % 3 == 0 && c.is_ascii_digit() {
                format!(" {c}")
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn add_hyphen_separators(base: &str) -> String {
    base.chars()
        .enumerate()
        .map(|(i, c)| {
            if i > 0 && i % 3 == 0 && c.is_ascii_digit() {
                format!("-{c}")
            } else {
                c.to_string()
            }
        })
        .collect()
}

fn print_format_variation_pass(variation: &str, is_valid: bool) {
    println!(
        "  ✓ '{variation}' -> {}",
        if is_valid { "valid" } else { "invalid" }
    );
}

fn print_format_variation_fail(variation: &str, base_valid: bool, is_valid: bool) {
    println!(
        "  ✗ '{variation}' -> inconsistent (base: {}, variation: {})",
        if base_valid { "valid" } else { "invalid" },
        if is_valid { "valid" } else { "invalid" }
    );
}

#[test]
fn test_country_specific_patterns() {
    let country_tests = build_country_tests();

    print_country_patterns_header();

    let mut passed = 0;
    let mut failed = 0;

    for (number, country, expected_valid) in country_tests {
        let result = validate_any(number);
        let is_valid = result.is_ok();

        if is_valid == expected_valid {
            passed += 1;
            print_country_test_pass(country, number, is_valid);
        } else {
            failed += 1;
            print_country_test_fail(country, number, expected_valid, is_valid);
        }
    }

    print_country_tests_summary(passed, failed);
    assert_eq!(failed, 0, "Some country-specific tests failed");
}

fn build_country_tests() -> Vec<(&'static str, &'static str, bool)> {
    vec![
        ("+1 212 555 1234", "US", true),
        ("+1 416 555 1234", "US", true),
        ("+44 20 7123 4567", "GB", true),
        ("+44 7911 123456", "GB", true),
        ("+49 30 12345678", "DE", true),
        ("+49 151 12345678", "DE", true),
        ("+33 1 23 45 67 89", "FR", true),
        ("+972 2 123 4567", "IL", true),
        ("+972 50 234 5678", "IL", true),
        ("+81 3 1234 5678", "JP", true),
        ("+86 10 1234 5678", "CN", true),
        ("+61 2 1234 5678", "AU", true),
        ("+1 123", "US", false),
        ("+44 123", "GB", false),
        ("+972 123", "IL", false),
    ]
}

fn print_country_patterns_header() {
    println!("\n{}", "=".repeat(60));
    println!("COUNTRY-SPECIFIC PATTERNS TEST");
    println!("{}", "=".repeat(60));
}

fn print_country_test_pass(country: &str, number: &str, is_valid: bool) {
    println!(
        "✓ {country}: '{number}' -> {}",
        if is_valid { "valid" } else { "invalid" }
    );
}

fn print_country_test_fail(country: &str, number: &str, expected_valid: bool, is_valid: bool) {
    println!(
        "✗ {country}: '{number}' -> expected {}, got {}",
        if expected_valid { "valid" } else { "invalid" },
        if is_valid { "valid" } else { "invalid" }
    );
}

fn print_country_tests_summary(passed: usize, failed: usize) {
    println!("\nResults: {passed} passed, {failed} failed");
}
