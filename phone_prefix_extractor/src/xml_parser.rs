use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

const METADATA_URL: &str = "https://raw.githubusercontent.com/google/libphonenumber/master/resources/PhoneNumberMetadata.xml";

#[derive(Debug, Clone)]
pub struct Country {
    pub region: String,
    pub country_code: u16,
    pub national_prefix: Option<String>,
    pub patterns: Vec<PatternInfo>,
}

#[derive(Debug, Clone)]
pub struct PatternInfo {
    pub number_type: String, // Added this to know if it's mobile/fixed/etc
    pub pattern: String,
    pub lengths: Vec<u8>,
}

#[derive(Default)]
struct Context {
    current_country: Option<Country>,
    current_type: Option<String>,
    current_lengths: Vec<u8>,
    territory_lengths: Vec<u8>,
    in_pattern: bool,
    pattern_text: String,
}

pub fn download_xml() -> Result<String, Box<dyn std::error::Error>> {
    let response = reqwest::blocking::get(METADATA_URL)?;
    if !response.status().is_success() {
        return Err(format!("Failed to download metadata: {}", response.status()).into());
    }
    Ok(response.text()?)
}

pub fn parse_xml(xml: &str) -> Result<Vec<Country>, Box<dyn std::error::Error>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut countries = Vec::new();
    let mut ctx = Context::default();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => handle_start(&e, &mut ctx),
            Ok(Event::Text(e)) if ctx.in_pattern => {
                ctx.pattern_text.push_str(&String::from_utf8_lossy(&e));
            }
            Ok(Event::End(e)) => handle_end(&e, &mut ctx, &mut countries),
            Ok(Event::Eof) => break,
            Err(e) => return Err(Box::new(e)),
            _ => {}
        }
        buf.clear();
    }

    Ok(countries)
}

fn handle_start(element: &BytesStart, ctx: &mut Context) {
    match element.name().as_ref() {
        b"territory" => {
            let mut country = Country {
                region: String::new(),
                country_code: 0,
                national_prefix: None,
                patterns: Vec::new(),
            };

            for attr in element.attributes().flatten() {
                match attr.key.as_ref() {
                    b"id" => country.region = String::from_utf8_lossy(&attr.value).to_string(),
                    b"countryCode" => {
                        if let Ok(val) = String::from_utf8_lossy(&attr.value).parse() {
                            country.country_code = val;
                        }
                    }
                    b"nationalPrefix" => {
                        country.national_prefix =
                            Some(String::from_utf8_lossy(&attr.value).to_string());
                    }
                    _ => {}
                }
            }
            ctx.current_country = Some(country);
            ctx.territory_lengths.clear();
        }
        b"mobile" | b"fixedLine" | b"tollFree" | b"voip" | b"pager" | b"uan" | b"voicemail" => {
            ctx.current_type = Some(String::from_utf8_lossy(element.name().as_ref()).to_string());
            ctx.current_lengths.clear();
            ctx.pattern_text.clear();
        }
        b"possibleLengths" => {
            let target = if ctx.current_type.is_some() {
                &mut ctx.current_lengths
            } else {
                &mut ctx.territory_lengths
            };

            for attr in element.attributes().flatten() {
                if attr.key.as_ref() == b"national" {
                    parse_lengths(&String::from_utf8_lossy(&attr.value), target);
                }
            }
        }
        b"nationalNumberPattern" if ctx.current_type.is_some() => {
            ctx.in_pattern = true;
            ctx.pattern_text.clear();
        }
        _ => {}
    }
}

fn handle_end(
    element: &quick_xml::events::BytesEnd,
    ctx: &mut Context,
    countries: &mut Vec<Country>,
) {
    match element.name().as_ref() {
        b"territory" => {
            if let Some(mut country) = ctx.current_country.take() {
                for pattern in &mut country.patterns {
                    if pattern.lengths.is_empty() {
                        pattern.lengths = ctx.territory_lengths.clone();
                    }
                }
                if !country.patterns.is_empty() {
                    countries.push(country);
                }
            }
        }
        b"nationalNumberPattern" => ctx.in_pattern = false,
        b"mobile" | b"fixedLine" | b"tollFree" | b"voip" | b"pager" | b"uan" | b"voicemail" => {
            if let (Some(country), Some(n_type)) = (&mut ctx.current_country, &ctx.current_type) {
                let pattern: String = ctx
                    .pattern_text
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();

                let lengths = if !ctx.current_lengths.is_empty() {
                    ctx.current_lengths.clone()
                } else {
                    ctx.territory_lengths.clone()
                };

                if !pattern.is_empty() {
                    country.patterns.push(PatternInfo {
                        number_type: n_type.clone(),
                        pattern,
                        lengths,
                    });
                }
            }
            ctx.current_type = None;
            ctx.current_lengths.clear();
            ctx.pattern_text.clear();
        }
        _ => {}
    }
}

fn parse_lengths(text: &str, out: &mut Vec<u8>) {
    for part in text.split(',') {
        let clean = part.trim().trim_matches(|c| c == '[' || c == ']');
        if let Ok(n) = clean.parse::<u8>() {
            if !out.contains(&n) {
                out.push(n);
            }
        } else if let Some((start, end)) = clean.split_once('-')
            && let (Ok(s), Ok(e)) = (start.parse::<u8>(), end.parse::<u8>()) {
                for i in s..=e {
                    if !out.contains(&i) {
                        out.push(i);
                    }
                }
            }
    }
}
