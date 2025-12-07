use phone_prefix_extractor::{CountryPrefixData, download_xml, extract_all_prefixes, parse_xml};
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::Write;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support/");

    let xml = download_xml()?;

    let countries = parse_xml(&xml)?;

    if countries.is_empty() {
        return Err("No countries found in metadata".into());
    }

    let all_countries_data = extract_all_prefixes(&countries);

    let code = generate_code(&all_countries_data);

    let out_dir = env::var("OUT_DIR")?;
    let dest_path = Path::new(&out_dir).join("generated.rs");
    let mut file = File::create(dest_path)?;
    file.write_all(code.as_bytes())?;

    Ok(())
}

pub fn generate_code(countries_data: &[CountryPrefixData]) -> String {
    use std::collections::HashSet;

    let mut code = String::new();

    code.push_str("#[derive(Clone, Copy, Debug)]\n");
    code.push_str("pub struct PrefixMetadata {\n");
    code.push_str("    pub region: &'static str,\n");
    code.push_str("    pub country_code: u16,\n");
    code.push_str("    pub length: u8,\n");
    code.push_str("    pub number_type: &'static str,\n");
    code.push_str("}\n\n");

    #[derive(Clone, Debug, Hash, Eq, PartialEq, Ord, PartialOrd)]
    struct TempMetadata {
        region: String,
        country_code: u16,
        length: u8,
        number_type: String,
    }

    let mut national_map: HashMap<String, Vec<TempMetadata>> = HashMap::new();
    let mut unique_metadata: HashSet<TempMetadata> = HashSet::new();

    for country_data in countries_data {
        for (length, prefixes) in &country_data.prefixes {
            for extracted in prefixes {
                let meta_nat = TempMetadata {
                    region: country_data.region.clone(),
                    country_code: country_data.country_code,
                    length: *length,
                    number_type: extracted.number_type.clone(),
                };
                national_map
                    .entry(extracted.prefix.clone())
                    .or_default()
                    .push(meta_nat.clone());
                unique_metadata.insert(meta_nat);
            }
        }
    }

    let mut sorted_metadata: Vec<_> = unique_metadata.into_iter().collect();
    sorted_metadata.sort();

    let mut meta_to_var_name: HashMap<TempMetadata, String> = HashMap::new();

    for (i, meta) in sorted_metadata.iter().enumerate() {
        let safe_region = meta.region.replace(|c: char| !c.is_alphanumeric(), "_");
        let var_name = format!(
            "P_{}_{}_{}_{}",
            safe_region, meta.country_code, meta.length, i
        );
        code.push_str(&format!(
            "pub static {var_name}: PrefixMetadata = PrefixMetadata {{ region: \"{region}\", country_code: {code}, length: {len}, number_type: \"{ntype}\" }};\n",
            var_name = var_name,
            region = meta.region,
            code = meta.country_code,
            len = meta.length,
            ntype = meta.number_type
        ));
        meta_to_var_name.insert(meta.clone(), var_name);
    }
    code.push('\n');

    let mut sorted_keys: Vec<_> = national_map.keys().collect();
    sorted_keys.sort();

    code.push_str("pub static NATIONAL_PREFIXES: &[&str] = &[\n");
    for key in &sorted_keys {
        code.push_str(&format!("    \"{key}\",\n"));
    }
    code.push_str("];\n\n");

    code.push_str("pub static NATIONAL_METADATA: &[&[&PrefixMetadata]] = &[\n");
    for key in &sorted_keys {
        code.push_str("    &[\n");
        let metadata_list = &national_map[*key];
        for meta in metadata_list {
            if let Some(var_name) = meta_to_var_name.get(meta) {
                code.push_str(&format!("        &{var_name},\n"));
            }
        }
        code.push_str("    ],\n");
    }
    code.push_str("];\n\n");

    let mut trunk_prefix_countries: HashSet<u16> = HashSet::new();
    for country_data in countries_data {
        if country_data.national_prefix.is_some() {
            trunk_prefix_countries.insert(country_data.country_code);
        }
    }

    let mut sorted_trunk_ccs: Vec<_> = trunk_prefix_countries.into_iter().collect();
    sorted_trunk_ccs.sort();

    code.push_str("pub static TRUNK_PREFIX_COUNTRIES: &[&str] = &[\n");
    for cc in sorted_trunk_ccs {
        code.push_str(&format!("    \"{cc}\",\n"));
    }
    code.push_str("];\n\n");

    code
}
