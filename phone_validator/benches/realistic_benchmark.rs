//! Realistic benchmark comparing phone_validator to phonenumber crate
//! with 10,000 randomized phone numbers matching actual usage patterns.

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use phone_validator::{validate_any, validate_in_countries, validate_in_country};
use phonenumber::PhoneNumber;
use phonenumber::country::Id as CountryId;
use std::hint::black_box;
use std::str::FromStr;

// Countries list matching is_valid_phone_number_global.rs
const GLOBAL_PHONE_NUMBER_COUNTRIES: &[&str] = &[
    "IN", "CN", "US", "ID", "PK", "NG", "BR", "BD", "RU", "MX", "JP", "PH", "EG", "VN", "IR", "TR",
    "DE", "TH", "GB", "ZA", "IT", "CO", "KR", "ES", "DZ", "AR", "IQ", "UA", "CA", "PL", "MA", "AO",
    "SA", "UZ", "PE", "MY", "AU", "TW", "LK", "KZ", "RO", "CL", "EC", "NL", "SE", "AZ", "CZ", "GR",
    "PT", "HU", "IL", "BY", "CH", "HK", "RS", "BG", "DK", "SG", "SK", "FI", "NO", "IE", "OM", "KW",
    "HR", "QA", "LT", "SI", "LV", "BH", "EE", "CY", "LU",
];

// Phone number templates for different countries
const PHONE_TEMPLATES: &[(&str, &str, &str)] = &[
    // (country, template, description)
    ("US", "+1{area}{exchange}{line}", "US number"),
    ("IL", "+972{prefix}{number}", "Israel mobile"),
    ("GB", "+44{area}{number}", "UK number"),
    ("DE", "+49{area}{number}", "Germany number"),
    ("FR", "+33{prefix}{number}", "France number"),
    ("JP", "+81{area}{number}", "Japan number"),
    ("CN", "+86{area}{number}", "China number"),
    ("IN", "+91{area}{number}", "India number"),
    ("BR", "+55{area}{number}", "Brazil number"),
    ("AU", "+61{area}{number}", "Australia number"),
    ("CA", "+1{area}{exchange}{line}", "Canada number"),
    ("IT", "+39{area}{number}", "Italy number"),
    ("ES", "+34{prefix}{number}", "Spain number"),
    ("NL", "+31{area}{number}", "Netherlands number"),
    ("RU", "+7{area}{number}", "Russia number"),
];

/// Generate a random digit string of given length
fn random_digits(len: usize, seed: usize) -> String {
    (0..len)
        .map(|i| {
            let digit = ((seed + i * 7) % 10) as u8;
            (b'0' + digit) as char
        })
        .collect()
}

/// Generate realistic phone numbers with various formats
fn generate_phone_numbers(count: usize) -> Vec<String> {
    let mut numbers = Vec::with_capacity(count);

    for i in 0..count {
        let template_idx = i % PHONE_TEMPLATES.len();
        let (country, template, _) = PHONE_TEMPLATES[template_idx];

        // Generate number based on template
        let number = match country {
            "US" | "CA" => {
                let area = random_digits(3, i);
                let exchange = random_digits(3, i + 1000);
                let line = random_digits(4, i + 2000);
                template
                    .replace("{area}", &area)
                    .replace("{exchange}", &exchange)
                    .replace("{line}", &line)
            }
            "IL" => {
                let prefix = if i % 2 == 0 { "50" } else { "52" };
                let number = random_digits(7, i);
                template
                    .replace("{prefix}", prefix)
                    .replace("{number}", &number)
            }
            _ => {
                let area = random_digits(2, i);
                let number = random_digits(7, i + 1000);
                template
                    .replace("{area}", &area)
                    .replace("{number}", &number)
            }
        };

        // Add format variations
        let formatted = match i % 5 {
            0 => number, // Clean format
            1 => number
                .chars()
                .enumerate()
                .map(|(idx, c)| {
                    if idx > 0 && idx % 3 == 0 {
                        format!("-{c}")
                    } else {
                        c.to_string()
                    }
                })
                .collect(), // With hyphens
            2 => number
                .chars()
                .enumerate()
                .map(|(idx, c)| {
                    if idx > 0 && idx % 3 == 0 {
                        format!(" {c}")
                    } else {
                        c.to_string()
                    }
                })
                .collect(), // With spaces
            3 => number
                .chars()
                .enumerate()
                .map(|(idx, c)| {
                    if idx > 0 && idx % 3 == 0 {
                        format!(".{c}")
                    } else {
                        c.to_string()
                    }
                })
                .collect(), // With dots
            _ => {
                // With parentheses for area code
                if number.starts_with("+1") && number.len() > 5 {
                    format!("+1 ({})", &number[2..])
                } else {
                    number
                }
            }
        };

        numbers.push(formatted);
    }

    numbers
}

/// Helper function matching validate_with_phonenumber from correctness tests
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

/// Benchmark matching is_valid_phone_number_global behavior
fn bench_global_validation_phone_validator(c: &mut Criterion) {
    let numbers = generate_phone_numbers(10_000);

    c.bench_function("phone_validator/global_10k", |b| {
        b.iter(|| {
            let mut valid_count = 0;
            for number in &numbers {
                // Try global validation first
                if validate_any(black_box(number)).is_ok() {
                    valid_count += 1;
                    continue;
                }

                // Fallback to region-specific validation
                if validate_in_countries(
                    black_box(number),
                    black_box(GLOBAL_PHONE_NUMBER_COUNTRIES),
                )
                .is_ok()
                {
                    valid_count += 1;
                }
            }
            black_box(valid_count)
        });
    });
}

fn bench_global_validation_phonenumber(c: &mut Criterion) {
    let numbers = generate_phone_numbers(10_000);

    let mut group = c.benchmark_group("phonenumber_global");
    group.sample_size(10);

    group.bench_function("global_10k", |b| {
        b.iter(|| {
            let mut valid_count = 0;
            for number in &numbers {
                if validate_with_phonenumber(black_box(number)) {
                    valid_count += 1;
                }
            }
            black_box(valid_count)
        });
    });

    group.finish();
}

/// Benchmark matching is_valid_phone_number_specific_region behavior
fn bench_region_specific_phone_validator(c: &mut Criterion) {
    let numbers = generate_phone_numbers(10_000);

    let mut group = c.benchmark_group("region_specific");

    for region in &["US", "IL", "GB", "DE"] {
        group.bench_with_input(
            BenchmarkId::new("phone_validator", region),
            region,
            |b, &region| {
                b.iter(|| {
                    let mut valid_count = 0;
                    for number in &numbers {
                        if validate_in_country(black_box(number), black_box(region)).is_ok() {
                            valid_count += 1;
                        }
                    }
                    black_box(valid_count)
                });
            },
        );
    }

    group.finish();
}

fn bench_region_specific_phonenumber(c: &mut Criterion) {
    let numbers = generate_phone_numbers(10_000);

    let mut group = c.benchmark_group("region_specific");
    group.sample_size(10);

    for region in &["US", "IL", "GB", "DE"] {
        group.bench_with_input(
            BenchmarkId::new("phonenumber", region),
            region,
            |b, &region| {
                let country_id = CountryId::from_str(region).ok();
                b.iter(|| {
                    let mut valid_count = 0;
                    for number in &numbers {
                        if let Some(cc) = country_id {
                            if is_valid_number_for_region(cc, black_box(number)) {
                                valid_count += 1;
                            }
                        }
                    }
                    black_box(valid_count)
                });
            },
        );
    }

    group.finish();
}

/// Benchmark single number validation (common case)
fn bench_single_validation(c: &mut Criterion) {
    let mut group = c.benchmark_group("single_validation");

    let test_numbers = vec![
        "+1 212 555 1234",
        "+972-50-123-4567",
        "+44 7123 456789",
        "+49 151 2345678",
    ];

    for number in &test_numbers {
        group.bench_with_input(
            BenchmarkId::new("phone_validator", number),
            number,
            |b, &num| {
                b.iter(|| black_box(validate_any(black_box(num))));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("phonenumber", number),
            number,
            |b, &num| {
                b.iter(|| {
                    black_box(validate_with_phonenumber(black_box(num)));
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_global_validation_phone_validator,
    bench_global_validation_phonenumber,
    bench_region_specific_phone_validator,
    bench_region_specific_phonenumber,
    bench_single_validation,
);

criterion_main!(benches);
