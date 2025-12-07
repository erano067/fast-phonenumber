mod prefix_extractor;
pub mod xml_parser;

pub use prefix_extractor::{condense_prefixes, extract_prefixes};
pub use xml_parser::{Country, PatternInfo, download_xml, parse_xml};

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExtractedPrefix {
    pub prefix: String,
    pub number_type: String,
}

#[derive(Clone, Debug)]
pub struct CountryPrefixData {
    pub region: String,
    pub country_code: u16,
    pub national_prefix: Option<String>,
    pub prefixes: HashMap<u8, Vec<ExtractedPrefix>>,
}

pub fn extract_all_prefixes(countries: &[Country]) -> Vec<CountryPrefixData> {
    let mut all_countries_data = Vec::new();

    for country in countries {
        let mut country_prefixes: HashMap<u8, Vec<ExtractedPrefix>> = HashMap::new();

        for pattern_info in &country.patterns {
            let prefixes_by_length = extract_prefixes(&pattern_info.pattern);
            let condensed_prefixes = condense_prefixes(prefixes_by_length);

            for (total_length, prefixes) in condensed_prefixes {
                if pattern_info.lengths.contains(&(total_length as u8)) {
                    let entry = country_prefixes.entry(total_length as u8).or_default();
                    for prefix in prefixes {
                        entry.push(ExtractedPrefix {
                            prefix,
                            number_type: pattern_info.number_type.clone(),
                        });
                    }
                }
            }
        }

        for prefixes in country_prefixes.values_mut() {
            prefixes.sort_unstable();
            prefixes.dedup();
        }

        if !country_prefixes.is_empty() {
            all_countries_data.push(CountryPrefixData {
                region: country.region.clone(),
                country_code: country.country_code,
                national_prefix: country.national_prefix.clone(),
                prefixes: country_prefixes,
            });
        }
    }

    all_countries_data
}
