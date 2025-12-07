#![allow(clippy::unwrap_used)]

use super::types::{CorrectnessMetrics, ResultClassification, TestResult};
use std::fs;

const OUTPUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts");
const RESULTS_FILENAME: &str = "random_correctness_results.json";
const SAMPLE_SIZE: usize = 100;
const FULL_RESULTS_FILENAME: &str = "random_correctness_full_results.json";

pub fn save_results(results: &[TestResult], metrics: &CorrectnessMetrics) {
    create_output_directory();

    let results_path = build_results_path();
    let json_content = build_json_content(results, metrics);
    write_json_file(&results_path, &json_content);
    print_saved_location(&results_path);

    let full_results_path = build_full_results_path();
    let full_json_content = build_full_json_content(results, metrics);
    write_json_file(&full_results_path, &full_json_content);
    print_saved_location(&full_results_path);
}

pub fn print_summary(metrics: &CorrectnessMetrics) {
    print_header();
    print_test_coverage(metrics);
    print_classification_results(metrics);
    print_performance_metrics(metrics);
    print_error_rates(metrics);
    print_footer();
}

pub fn assert_metrics_acceptable(metrics: &CorrectnessMetrics) {
    assert_accuracy_threshold(metrics);
    assert_false_positive_rate_threshold(metrics);
    assert_false_negative_rate_threshold(metrics);
}

fn create_output_directory() {
    fs::create_dir_all(OUTPUT_DIR).unwrap();
}

fn build_results_path() -> String {
    format!("{OUTPUT_DIR}/{RESULTS_FILENAME}")
}

fn build_full_results_path() -> String {
    format!("{OUTPUT_DIR}/{FULL_RESULTS_FILENAME}")
}

fn build_json_content(results: &[TestResult], metrics: &CorrectnessMetrics) -> String {
    let mut sample_results = serde_json::Map::new();

    let false_positives = collect_samples(results, ResultClassification::FalsePositive);
    let false_negatives = collect_samples(results, ResultClassification::FalseNegative);

    sample_results.insert(
        "metrics".to_string(),
        serde_json::to_value(metrics).unwrap(),
    );
    sample_results.insert(
        "false_positives_sample".to_string(),
        serde_json::to_value(&false_positives).unwrap(),
    );
    sample_results.insert(
        "false_negatives_sample".to_string(),
        serde_json::to_value(&false_negatives).unwrap(),
    );

    serde_json::to_string_pretty(&sample_results).unwrap()
}

fn collect_samples(
    results: &[TestResult],
    classification: ResultClassification,
) -> Vec<&TestResult> {
    results
        .iter()
        .filter(|r| r.classification == classification)
        .take(SAMPLE_SIZE)
        .collect()
}

fn build_full_json_content(results: &[TestResult], metrics: &CorrectnessMetrics) -> String {
    let mut full_results = serde_json::Map::new();

    let false_positives = collect_all_samples(results, ResultClassification::FalsePositive);
    let false_negatives = collect_all_samples(results, ResultClassification::FalseNegative);

    full_results.insert(
        "metrics".to_string(),
        serde_json::to_value(metrics).unwrap(),
    );
    full_results.insert(
        "false_positives".to_string(),
        serde_json::to_value(&false_positives).unwrap(),
    );
    full_results.insert(
        "false_negatives".to_string(),
        serde_json::to_value(&false_negatives).unwrap(),
    );

    serde_json::to_string_pretty(&full_results).unwrap()
}

fn collect_all_samples(
    results: &[TestResult],
    classification: ResultClassification,
) -> Vec<&TestResult> {
    results
        .iter()
        .filter(|r| r.classification == classification)
        .collect()
}

fn write_json_file(path: &str, content: &str) {
    fs::write(path, content).unwrap();
}

fn print_saved_location(path: &str) {
    println!("\nDetailed results saved to: {path}");
}

fn print_header() {
    println!("\n{}", "=".repeat(60));
    println!("RANDOM CORRECTNESS TEST SUMMARY");
    println!("{}", "=".repeat(60));
}

fn print_test_coverage(metrics: &CorrectnessMetrics) {
    println!("\nTest Coverage:");
    println!("  Total numbers tested: {}", metrics.total_tested);
}

fn print_classification_results(metrics: &CorrectnessMetrics) {
    println!("\nClassification Results:");
    println!(
        "  True Positives:  {} (both validators agree: valid)",
        metrics.true_positives
    );
    println!(
        "  True Negatives:  {} (both validators agree: invalid)",
        metrics.true_negatives
    );
    println!(
        "  False Positives: {} (we accept, phonenumber rejects)",
        metrics.false_positives
    );
    println!(
        "  False Negatives: {} (we reject, phonenumber accepts)",
        metrics.false_negatives
    );
}

fn print_performance_metrics(metrics: &CorrectnessMetrics) {
    println!("\nPerformance Metrics:");
    println!("  Accuracy:  {:.2}%", metrics.accuracy * 100.0);
    println!("  Precision: {:.2}%", metrics.precision * 100.0);
    println!("  Recall:    {:.2}%", metrics.recall * 100.0);
    println!("  F1 Score:  {:.4}", metrics.f1_score);
}

fn print_error_rates(metrics: &CorrectnessMetrics) {
    println!("\nError Rates:");
    println!(
        "  False Positive Rate: {:.2}%",
        metrics.false_positive_rate * 100.0
    );
    println!(
        "  False Negative Rate: {:.2}%",
        metrics.false_negative_rate * 100.0
    );
}

fn print_footer() {
    println!("\n{}", "=".repeat(60));
}

fn assert_accuracy_threshold(metrics: &CorrectnessMetrics) {
    const MIN_ACCURACY: f64 = 0.70;
    assert!(
        metrics.accuracy >= MIN_ACCURACY,
        "Accuracy too low: {:.2}% (expected >= 70%)",
        metrics.accuracy * 100.0
    );
}

fn assert_false_positive_rate_threshold(metrics: &CorrectnessMetrics) {
    const MAX_FALSE_POSITIVE_RATE: f64 = 0.10;
    assert!(
        metrics.false_positive_rate <= MAX_FALSE_POSITIVE_RATE,
        "False positive rate too high: {:.2}% (expected <= 10%)",
        metrics.false_positive_rate * 100.0
    );
}

fn assert_false_negative_rate_threshold(metrics: &CorrectnessMetrics) {
    const MAX_FALSE_NEGATIVE_RATE: f64 = 0.90;
    assert!(
        metrics.false_negative_rate <= MAX_FALSE_NEGATIVE_RATE,
        "False negative rate too high: {:.2}% (expected <= 90%)",
        metrics.false_negative_rate * 100.0
    );
}
