use super::types::{CorrectnessMetrics, ResultClassification, TestResult};

pub fn calculate_metrics(results: &[TestResult]) -> CorrectnessMetrics {
    let total_tested = results.len();
    let true_positives = count_classification(results, ResultClassification::TruePositive);
    let true_negatives = count_classification(results, ResultClassification::TrueNegative);
    let false_positives = count_classification(results, ResultClassification::FalsePositive);
    let false_negatives = count_classification(results, ResultClassification::FalseNegative);

    let accuracy = calculate_accuracy(true_positives, true_negatives, total_tested);
    let precision = calculate_precision(true_positives, false_positives);
    let recall = calculate_recall(true_positives, false_negatives);
    let f1_score = calculate_f1_score(precision, recall);
    let false_positive_rate = calculate_false_positive_rate(false_positives, true_negatives);
    let false_negative_rate = calculate_false_negative_rate(false_negatives, true_positives);

    CorrectnessMetrics {
        total_tested,
        true_positives,
        true_negatives,
        false_positives,
        false_negatives,
        accuracy,
        precision,
        recall,
        f1_score,
        false_positive_rate,
        false_negative_rate,
    }
}

fn count_classification(results: &[TestResult], classification: ResultClassification) -> usize {
    results
        .iter()
        .filter(|r| r.classification == classification)
        .count()
}

fn calculate_accuracy(true_positives: usize, true_negatives: usize, total: usize) -> f64 {
    (true_positives + true_negatives) as f64 / total as f64
}

fn calculate_precision(true_positives: usize, false_positives: usize) -> f64 {
    if true_positives + false_positives > 0 {
        true_positives as f64 / (true_positives + false_positives) as f64
    } else {
        0.0
    }
}

fn calculate_recall(true_positives: usize, false_negatives: usize) -> f64 {
    if true_positives + false_negatives > 0 {
        true_positives as f64 / (true_positives + false_negatives) as f64
    } else {
        0.0
    }
}

fn calculate_f1_score(precision: f64, recall: f64) -> f64 {
    if precision + recall > 0.0 {
        2.0 * (precision * recall) / (precision + recall)
    } else {
        0.0
    }
}

fn calculate_false_positive_rate(false_positives: usize, true_negatives: usize) -> f64 {
    if false_positives + true_negatives > 0 {
        false_positives as f64 / (false_positives + true_negatives) as f64
    } else {
        0.0
    }
}

fn calculate_false_negative_rate(false_negatives: usize, true_positives: usize) -> f64 {
    if false_negatives + true_positives > 0 {
        false_negatives as f64 / (false_negatives + true_positives) as f64
    } else {
        0.0
    }
}
