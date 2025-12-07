# Phone Validator

This crate provides phone number validation logic using Aho-Corasick automata built from `libphonenumber` metadata.

## Overview

The validator works by matching phone number prefixes against a pre-compiled set of valid patterns. It supports both national and international formats.

### Key Components

1.  **`phone_prefix_extractor`**: A helper crate (build dependency) that:
    *   Downloads the latest `PhoneNumberMetadata.xml` from Google's `libphonenumber` repository.
    *   Parses the XML to extract country codes, national prefixes, and validation regex patterns.
    *   Expands these regex patterns into a list of literal prefixes.

2.  **`build.rs`**: The build script for `phone_validator` that:
    *   Uses `phone_prefix_extractor` to get the prefix data.
    *   Generates a Rust source file (`generated.rs`) containing:
        *   `NATIONAL_PREFIXES`: A list of all unique national prefixes.
        *   `NATIONAL_METADATA`: Metadata (region, country code, length) associated with each prefix.
        *   `TRUNK_PREFIX_COUNTRIES`: A list of country codes that use trunk prefixes.

3.  **`prefix_automaton.rs`**:
    *   Builds two Aho-Corasick automata at runtime (lazily):
        *   `NATIONAL_AUTOMATON`: Matches prefixes directly (for national format numbers).
        *   `INTERNATIONAL_AUTOMATON`: Matches prefixes prepended with their country code (for international format numbers).
    *   Provides functions to find matching candidates for a given input string.

4.  **`validators.rs`**:
    *   Implements the high-level validation logic.
    *   `validate_any`: Validates a number against any country.
    *   `validate_in_countries`: Validates a number against a specific set of countries.

5.  **`normalization`**:
    *   `input_normalizer.rs`: Cleans the input string (removes non-digits, handles `+` and `00`).
    *   `trunk_prefix.rs`: Handles stripping of trunk prefixes (e.g., the leading '0' in UK numbers) based on the country.

## Validation Logic

1.  **Normalization**: The input string is normalized to digits. If it starts with `+` or `00`, it's treated as international.
2.  **International Match**: The normalized string is checked against the `INTERNATIONAL_AUTOMATON`.
    *   If a match is found, the total length of the input is checked against the expected length (prefix length + remaining digits).
3.  **National Match**: If no international match is found (and the input didn't explicitly start with `+`), it's checked against the `NATIONAL_AUTOMATON`.
    *   Similar length check applies.
4.  **Result**: Returns a `ValidatedPhone` struct with the region, country code, and number type (e.g., "mobile", "fixedLine") if valid, or a `PhoneValidationError` otherwise.

## Usage

```rust
use phone_validator::validate_any;

fn main() {
    let valid_us = "+1 202 555 0123";
    match validate_any(valid_us) {
        Ok(phone) => println!("Valid: {:?} ({}) - Type: {}", phone.region, phone.country_code, phone.number_type),
        Err(e) => println!("Invalid: {:?}", e),
    }
}
```

## Updating Metadata

To update the phone number metadata, simply run `cargo clean` and rebuild. The `build.rs` script will download the latest XML file.