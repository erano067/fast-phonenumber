use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufWriter;

// Import your modules here.
// Assuming your library is named 'regex_extractor' and exposes these modules:
use phone_prefix_extractor::extract_prefixes;
use phone_prefix_extractor::xml_parser::{Country, download_xml, parse_xml};

// -----------------------------------
// JSON Output Structures
// -----------------------------------

#[derive(Serialize)]
struct RootOutput {
    metadata_version: String,
    countries: Vec<CountryData>,
}

#[derive(Serialize)]
struct CountryData {
    region_code: String, // e.g., "US", "GB"
    country_code: u16,   // e.g., 1, 44

    // Key: Number Type (Mobile, FixedLine, etc.)
    // Value: Map of Length -> List of Prefixes
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    types: BTreeMap<String, BTreeMap<usize, Vec<String>>>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Step 1: Downloading XML Metadata...");
    let xml_content = download_xml()?;

    println!("Step 2: Parsing XML...");
    let raw_countries = parse_xml(&xml_content)?;
    println!("Parsed {} territories.", raw_countries.len());

    let mut output_list = Vec::new();

    println!("Step 3: Extracting prefixes via Regex...");

    for country in raw_countries {
        let processed = process_country(country);
        output_list.push(processed);
    }

    println!("Step 4: Writing to JSON...");
    let file = File::create("prefixes.json")?;
    let writer = BufWriter::new(file);

    let root = RootOutput {
        metadata_version: "From Google Libphonenumber".to_string(),
        countries: output_list,
    };

    serde_json::to_writer_pretty(writer, &root)?;

    println!("Done! Output saved to 'prefixes.json'.");
    Ok(())
}

fn process_country(country: Country) -> CountryData {
    // We use BTreeMap to ensure the JSON keys are sorted alphabetically/numerically
    // which makes the output file deterministic and easier to diff.
    let mut type_map: BTreeMap<String, BTreeMap<usize, Vec<String>>> = BTreeMap::new();

    for pattern_info in country.patterns {
        let number_type = pattern_info.number_type;
        let regex = pattern_info.pattern;

        // This is the call to your Regex Logic
        let extracted_prefixes = extract_prefixes(&regex);

        // Merge into our structure
        for (length, prefixes) in extracted_prefixes {
            // OPTIONAL: Filter based on XML 'possibleLengths'.
            // The Regex might allow lengths that the XML says are impossible.
            // Uncomment the lines below to enforce XML length validation:
            /*
            if !pattern_info.lengths.contains(&(length as u8)) {
                continue;
            }
            */

            let entry = type_map
                .entry(number_type.clone())
                .or_default()
                .entry(length)
                .or_default();

            entry.extend(prefixes);
        }
    }

    // Clean up: Deduplicate and Sort prefixes within the vectors
    for length_map in type_map.values_mut() {
        for prefixes in length_map.values_mut() {
            prefixes.sort_unstable();
            prefixes.dedup();
        }
    }

    CountryData {
        region_code: country.region,
        country_code: country.country_code,
        types: type_map,
    }
}
